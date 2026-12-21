//! Recover parser-owned argument identities without copying rejected values.
use biomcp_types::{UsageArguments, UsageError};
use clap::{
    Command,
    error::{ContextKind, ContextValue, ErrorKind},
};

fn invalid_argument<'a>(
    command: &'a Command,
    path: &[&str],
    error: &clap::Error,
) -> Option<&'a clap::Arg> {
    let spellings: Vec<_> = match error.get(ContextKind::InvalidArg)? {
        ContextValue::String(value) => vec![value.as_str()],
        ContextValue::Strings(values) => values.iter().map(String::as_str).collect(),
        _ => return None,
    };
    spellings
        .iter()
        .find_map(|spelling| {
            command
                .get_arguments()
                .find(|argument| argument.to_string() == *spelling)
        })
        .or_else(|| excess_positional(command, path, error))
}

fn excess_positional<'a>(
    command: &'a Command,
    path: &[&str],
    error: &clap::Error,
) -> Option<&'a clap::Arg> {
    if error.kind() != ErrorKind::UnknownArgument {
        return None;
    }
    let ContextValue::String(spelling) = error.get(ContextKind::InvalidArg)? else {
        return None;
    };
    let [verb, entity] = path else { return None };
    let schema = super::validation::schema(verb, entity)?;
    let argument = command
        .get_positionals()
        .max_by_key(|arg| arg.get_index())?;
    let property = schema.get("properties")?.get(argument.get_id().as_str())?;
    super::validation::resolve(&schema, property)
        .get("enum")?
        .as_array()?
        .iter()
        .any(|value| value.as_str() == Some(spelling))
        .then_some(argument)
}

fn parser_usage(
    command: &Command,
    path: &[&str],
    error: &clap::Error,
    args: &[std::ffi::OsString],
) -> Option<UsageArguments> {
    use biomcp_types::ErrorMessage;
    let (argument, valid_values, message) =
        if let Some(argument) = invalid_argument(command, path, error) {
            let message = match error.kind() {
                _ if super::context::valueless(error) => ErrorMessage::ArgumentNoValue,
                ErrorKind::MissingRequiredArgument => ErrorMessage::ArgumentMissing,
                ErrorKind::ArgumentConflict if super::repeated::is(error) => {
                    ErrorMessage::ArgumentRepeated
                }
                ErrorKind::ArgumentConflict => ErrorMessage::ArgumentCombination,
                _ => ErrorMessage::ArgumentValue,
            };
            let identity = argument
                .get_long()
                .map_or_else(|| argument.get_id().to_string(), |name| format!("--{name}"));
            let schema = path
                .first()
                .zip(path.get(1))
                .and_then(|(verb, entity)| super::validation::schema(verb, entity));
            let values = scoped_values(path, argument, args)
                .or_else(|| {
                    schema.as_ref().and_then(|schema| {
                        super::validation::accepted(
                            schema,
                            schema.get("properties")?.get(argument.get_id().as_str())?,
                        )
                    })
                })
                .or_else(|| {
                    let values: Vec<_> = argument
                        .get_value_parser()
                        .possible_values()?
                        .map(|value| biodata::Text::new(value.get_name()).ok())
                        .collect::<Option<_>>()?;
                    (!values.is_empty()).then(|| values.into())
                })
                .or_else(|| {
                    let form = if argument.get_action().takes_values() {
                        "one value"
                    } else {
                        "a flag without a value"
                    };
                    Some(vec![biodata::Text::new(form).ok()?].into())
                });
            let values = match message {
                ErrorMessage::ArgumentCombination => super::repeated::together(error).or(values),
                _ => values,
            };
            (identity, values, message)
        } else if error.kind() == ErrorKind::UnknownArgument {
            let ContextValue::String(spelling) = error.get(ContextKind::InvalidArg)? else {
                return None;
            };
            // Only retain an option name supplied by the parser. Never echo values,
            // including an inline value or an unexpected positional operand.
            let spelling = spelling.split('=').next()?;
            if !spelling.starts_with('-')
                || !spelling
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                return None;
            }
            let values = command
                .get_arguments()
                .filter(|argument| !argument.is_hide_set())
                .filter_map(|argument| argument.get_long())
                .filter_map(|name| super::paging::listed(command, spelling, name))
                .map(|name| biodata::Text::new(&format!("--{name}")).ok())
                .collect::<Option<Vec<_>>>()?;
            let message = super::validation::unknown_option_message(path, spelling);
            (spelling.to_owned(), Some(values.into()), message)
        } else {
            return None;
        };
    Some(UsageArguments {
        argument: Some(argument.into()),
        message: Some(message),
        valid_values,
        next: vec![super::validation::help(path.iter().copied())],
    })
}

fn parser_correction(
    root: &Command,
    path: &[&str],
    error: &clap::Error,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::Step> {
    // A stopped value parse can omit later filters; never turn that partial input into a new query.
    if !matches!(
        error.kind(),
        ErrorKind::MissingRequiredArgument | ErrorKind::UnknownArgument
    ) {
        return None;
    }
    let [verb, entity] = path else { return None };
    let command = root.find_subcommand(verb)?.find_subcommand(entity)?;
    let argument = invalid_argument(command, path, error)?;
    let mut args = args.to_vec();
    if error.kind() == ErrorKind::UnknownArgument
        && let Some(ContextValue::String(spelling)) = error.get(ContextKind::InvalidArg)
        && !spelling.starts_with('-')
        && let Some(index) = args
            .iter()
            .rposition(|word| word.to_str() == Some(spelling))
    {
        args.remove(index);
    }
    // An unknown word is corrected only from a strict parse, except a section word typed
    // after a record word, which is read leniently because the record option is missing.
    let missing = error.kind() == ErrorKind::MissingRequiredArgument;
    let spelling = match error.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(spelling)) => Some(spelling.as_str()),
        _ => None,
    };
    let schema = super::validation::schema(verb, entity)?;
    let read = |strict: bool| {
        let matches = lenient(root, path, strict)
            .try_get_matches_from(
                std::iter::once(std::ffi::OsString::from("biomcp")).chain(args.iter().cloned()),
            )
            .ok()?;
        let matches = matches
            .subcommand_matches(verb)?
            .subcommand_matches(entity)?;
        super::request_arguments(verb, entity, matches).ok()
    };
    let value = read(!missing);
    let misplaced = |value: &serde_json::Value| {
        super::sections::misplaced((verb, entity), &schema, value, spelling?)
    };
    if let Some(step) = value.as_ref().and_then(misplaced) {
        return Some(step);
    }
    let Some(value) = value else {
        return read(false).as_ref().and_then(misplaced);
    };
    let declaration = biomcp_types::COMMANDS
        .iter()
        .find(|command| (command.verb, command.entity) == (*verb, *entity))?;
    super::recovery::corrected(
        declaration.via,
        (verb, entity),
        &schema,
        &value,
        &[argument.get_id().as_str()],
        false,
    )
    .map(|(step, _)| step)
}

/// Preserve parser-owned identities and command guidance from the first parse.
pub(super) fn parse_invalid(
    root: &Command,
    error: &clap::Error,
    args: &[std::ffi::OsString],
) -> super::ParseInvalid {
    let (command, path) = super::context::command(root, error, args);
    if let Some(refusal) = super::route_scope::parser(&path, error) {
        return refusal;
    }
    let spelling = match error.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(spelling)) if error.kind() == ErrorKind::UnknownArgument => {
            Some(spelling.as_str())
        }
        _ => None,
    };
    if let Some(arguments) = spelling.and_then(|spelling| {
        super::renamed_process_options::usage(root, command, &path, spelling, args)
    }) {
        return super::ParseInvalid {
            usage: Some(UsageError::Arguments(arguments)),
            prefer_argument_error: true,
            ..Default::default()
        };
    }
    if spelling.is_some()
        && path == ["get", "pathway"]
        && let Some(refusal) = super::sections::pathway_multiple(root, command, args)
    {
        return refusal;
    }
    if let Some(refusal) = reader_refusal(root, &path, spelling, args) {
        return refusal;
    }
    if let Some(refusal) = super::source_refusal::for_command(root, &path, spelling, args) {
        return refusal;
    }
    if let Some(refusal) = parser_argument_refusal(root, command, &path, error, args, spelling) {
        return refusal;
    }
    if let Some(spelling) = spelling
        && let Some(arguments) = super::positional::fix(root, &path, args)
            .or_else(|| super::words::excess(root, &path, args))
            .or_else(|| super::positional::unplaced(command, &path, Some(spelling)))
    {
        let mut arguments = arguments;
        if spelling.starts_with('-')
            && let Some(step) = flag_fix(root, &path, spelling, args)
        {
            arguments.argument = Some(spelling.into());
            super::recovery::next(&mut arguments, Some(step));
        }
        return super::ParseInvalid {
            argument: None,
            usage: Some(UsageError::Arguments(arguments)),
            prefer_argument_error: false,
            dropped: false,
        };
    }
    let message = match path.as_slice() {
        ["search", "gwas"] => Some(biomcp_types::ErrorMessage::GwasSearchArguments),
        ["get", "gwas"] => Some(biomcp_types::ErrorMessage::GwasGetArguments),
        _ => None,
    };
    super::ParseInvalid {
        argument: None,
        // A command group answers a word it does not name with its commands.
        usage: message.map(UsageError::message).or_else(|| {
            (command.has_subcommands() && !path.is_empty())
                .then(|| super::positional::unplaced(command, &path, None))
                .flatten()
                .map(UsageError::Arguments)
        }),
        prefer_argument_error: false,
        dropped: false,
    }
}

/// A body part is not a search offset, and a fulltext outline is not a file.
fn reader_refusal(
    root: &Command,
    path: &[&str],
    spelling: Option<&str>,
    args: &[std::ffi::OsString],
) -> Option<super::ParseInvalid> {
    use biomcp_types::ErrorMessage;
    let option = spelling?.split('=').next()?;
    let mut usage = UsageArguments {
        argument: Some(option.into()),
        next: vec![super::validation::help(path.iter().copied())],
        ..Default::default()
    };
    match (path, option) {
        (["get", "article"], "--save" | "--find") => {
            let reader = super::sections::reader_args(root, args, "fulltext")?;
            usage.message = Some(ErrorMessage::ArticleOutline);
            usage.next = vec![
                super::parse(root, &reader)
                    .ok()
                    .and_then(|parsed| {
                        crate::spell::step(biomcp_types::StepKind::Configure, &parsed.action?).ok()
                    })
                    .unwrap_or_else(|| super::validation::help(["article", "text"])),
            ];
        }
        (["article", "text"], "--limit") => {
            usage.message = Some(ErrorMessage::ArticleTextPaging);
            usage.valid_values = Some(
                [
                    biodata::Text::new("--part").ok()?,
                    biodata::Text::new("--offset").ok()?,
                ]
                .into(),
            );
        }
        (["get", "cell-line"], word) if !word.starts_with('-') => {
            let schema = super::validation::schema("get", "cell-line")?;
            usage.argument = Some("section".into());
            usage.message = Some(ErrorMessage::CellLineMultipleSections);
            usage.valid_values =
                super::validation::accepted(&schema, schema.pointer("/properties/section")?);
        }
        _ => return None,
    }
    Some(super::ParseInvalid {
        usage: Some(UsageError::Arguments(usage)),
        prefer_argument_error: true,
        ..Default::default()
    })
}

fn parser_argument_refusal(
    root: &Command,
    command: &Command,
    path: &[&str],
    error: &clap::Error,
    args: &[std::ffi::OsString],
    spelling: Option<&str>,
) -> Option<super::ParseInvalid> {
    let mut arguments = parser_usage(command, path, error, args)?;
    let registered_argument = invalid_argument(command, path, error).is_some();
    let mut only_dropped = false;
    let corrected = if registered_argument {
        parser_correction(root, path, error, args)
            .or_else(|| super::repeated::joined(root, path, error, args))
            .or_else(|| over_limit_correction(root, command, path, error, args))
            .or_else(|| {
                let step = super::context::without(root, path, error, args);
                only_dropped = step.is_some();
                step
            })
    } else {
        spelling.and_then(|spelling| {
            flag_fix(root, path, spelling, args).or_else(|| {
                let step = super::recovery::dropped(root, spelling, args);
                only_dropped = step.is_some();
                step
            })
        })
    };
    let fixed = corrected.is_some();
    super::recovery::next(&mut arguments, corrected);
    if fixed && !registered_argument && !only_dropped {
        shorten(&mut arguments);
    }
    Some(super::ParseInvalid {
        argument: None,
        usage: Some(UsageError::Arguments(arguments)),
        prefer_argument_error: registered_argument,
        dropped: only_dropped,
    })
}

/// When a limit argument exceeds its schema maximum, offer the same command clamped to the maximum.
fn over_limit_correction(
    root: &Command,
    command: &Command,
    path: &[&str],
    error: &clap::Error,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::Step> {
    if error.kind() != ErrorKind::ValueValidation || super::context::valueless(error) {
        return None;
    }
    let [verb, entity] = path else { return None };
    let argument = invalid_argument(command, path, error)?;
    let schema_field = match argument.get_id().as_str() {
        "limit" | "candidate_limit" => "limit",
        "section_limit" => "section_limit",
        _ => return None,
    };
    let schema = super::validation::schema(verb, entity)?;
    let max = schema
        .get("properties")?
        .get(schema_field)?
        .get("maximum")
        .and_then(serde_json::Value::as_u64)?;
    let mut flags = Vec::new();
    super::context::spellings(command, &argument.to_string(), &mut flags);
    let clamped = clamp_limit_arg(args, &flags, max)?;
    match super::parse(root, &clamped) {
        Ok(parsed) => {
            crate::fields::check(&parsed).ok()?;
            let biomcp_query::Action::Run { request, .. } = parsed.action? else {
                return None;
            };
            let action = biomcp_query::Action::Run {
                request: request.clone(),
                fresh: false,
            };
            let mut step = match action.prepare() {
                Ok(_) => super::recovery::run(&request)?,
                Err(err) => match super::recovery::prepared(&request, err) {
                    UsageError::Arguments(arguments) => arguments
                        .next
                        .into_iter()
                        .next()
                        .filter(|step| !super::recovery::is_help(step))?,
                    _ => return None,
                },
            };
            crate::fields::carry_to_correction(&request, &parsed.globals.fields, &mut step);
            Some(step)
        }
        Err(invalid) => {
            // A tighter section-specific limit (such as label-history's 50 under drug-get's 200)
            // already produces the clamped runnable step on the second parse.
            if let Some(UsageError::Arguments(arguments)) = invalid.usage
                && arguments.message == Some(biomcp_types::ErrorMessage::DrugSectionLimitFifty)
            {
                arguments
                    .next
                    .into_iter()
                    .next()
                    .filter(|step| !super::recovery::is_help(step))
            } else {
                None
            }
        }
    }
}

/// Replace the first over-maximum limit spelling in `args` with `max`.
fn clamp_limit_arg(
    args: &[std::ffi::OsString],
    flags: &[String],
    max: u64,
) -> Option<Vec<std::ffi::OsString>> {
    if flags.is_empty() {
        return None;
    }
    let mut clamped = args.to_vec();
    let mut index = 0;
    while let Some(word) = clamped.get(index) {
        let Some(text) = word.to_str() else {
            index += 1;
            continue;
        };
        if text == "--" {
            break;
        }
        if let Some((flag, value)) = flags.iter().find_map(|flag| {
            text.strip_prefix(flag.as_str())
                .and_then(|rest| rest.strip_prefix('='))
                .map(|value| (flag.as_str(), value))
        }) {
            if value
                .parse::<u128>()
                .is_ok_and(|asked| asked > u128::from(max))
            {
                if let Some(slot) = clamped.get_mut(index) {
                    *slot = format!("{flag}={max}").into();
                }
                return Some(clamped);
            }
            index += 1;
            continue;
        }
        if flags.iter().any(|flag| flag == text) {
            if let Some(value) = clamped.get(index + 1).and_then(|next| next.to_str())
                && value
                    .parse::<u128>()
                    .is_ok_and(|asked| asked > u128::from(max))
            {
                if let Some(slot) = clamped.get_mut(index + 1) {
                    *slot = max.to_string().into();
                }
                return Some(clamped);
            }
            index += 2;
            continue;
        }
        index += 1;
    }
    None
}

fn scoped_values(
    path: &[&str],
    argument: &clap::Arg,
    args: &[std::ffi::OsString],
) -> Option<Box<[biodata::Text]>> {
    if let [verb, entity] = path
        && let Some(values) = super::validation::diagnostic_supplement_values(
            verb,
            entity,
            argument.get_id().as_str(),
        )
    {
        return Some(values);
    }
    (path == ["get", "drug"] && argument.get_id().as_str() == "section")
        .then(|| source_flag_value(args))
        .flatten()
        .and_then(super::validation::drug_source_sections_for)
}

fn source_flag_value(args: &[std::ffi::OsString]) -> Option<&str> {
    let mut iter = args.iter().take_while(|word| *word != "--");
    while let Some(word) = iter.next() {
        let Some(text) = word.to_str() else {
            continue;
        };
        if text == "--source" {
            return iter.next().and_then(|next| next.to_str());
        }
        if let Some(value) = text.strip_prefix("--source=") {
            return Some(value);
        }
    }
    None
}

/// Derive source/filter compatibility from the same checked constructors as execution.
pub(super) fn source_filter(
    via: biomcp_types::Rewrite,
    verb: &str,
    entity: &str,
    value: &serde_json::Value,
    cause: &biomcp_types::QueryInvalid,
    fields: &[String],
) -> Option<super::ParseInvalid> {
    if !cause
        .arguments()
        .iter()
        .any(|name| name.as_ref() == "source")
    {
        return None;
    }
    let schema = super::validation::schema(verb, entity)?;
    let properties = schema.get("properties")?;
    let selected = selected_sources(value, &schema)?;
    for name in cause
        .arguments()
        .iter()
        .map(AsRef::as_ref)
        .filter(|name| *name != "source")
    {
        if properties.get(name).is_none_or(|property| {
            property.get("x-positional").is_some() && property.get("x-section-rule").is_none()
        }) {
            continue;
        }
        let Some(filter_value) = value.get(name) else {
            continue;
        };
        let valid = accepting_sources(via, (verb, entity), value, &schema, name)?;
        if valid.is_empty()
            || selected
                .iter()
                .all(|source| valid.iter().any(|candidate| candidate.as_str() == *source))
        {
            continue;
        }
        let equivalent = super::metadata::FILTER_EQUIVALENTS
            .iter()
            .find(|(v, e, s, from, _)| {
                (*v, *e, *from) == (verb, entity, name) && selected.as_slice() == [*s]
            });
        let next = if let Some((_, _, _, _, replacement)) = equivalent {
            let mut corrected = value.clone();
            corrected.as_object_mut()?.remove(name);
            corrected
                .as_object_mut()?
                .insert((*replacement).into(), filter_value.clone());
            vec![
                replacement_step(via, verb, entity, &schema, &corrected)
                    .unwrap_or_else(|| super::validation::help([verb, entity])),
            ]
        } else {
            let sources: Vec<&str> = valid.iter().map(|source| source.as_str()).collect();
            let swapped =
                super::recovery::source_swap(via, (verb, entity), &schema, value, &sources, fields);
            match swapped.or_else(|| {
                super::recovery::corrected(via, (verb, entity), &schema, value, &[name], true)
            }) {
                Some((step, true)) => vec![step],
                Some((step, false)) => vec![step, super::validation::help([verb, entity])],
                None => vec![super::validation::help([verb, entity])],
            }
        };
        return Some(super::ParseInvalid {
            argument: None,
            usage: Some(UsageError::Arguments(UsageArguments {
                argument: Some(format!("--{}", name.replace('_', "-")).into()),
                message: cause
                    .message()
                    .or(Some(biomcp_types::ErrorMessage::UnsupportedFilter)),
                valid_values: Some(valid.into()),
                next,
            })),
            prefer_argument_error: true,
            dropped: false,
        });
    }
    None
}

fn selected_sources<'a>(
    value: &'a serde_json::Value,
    schema: &'a serde_json::Value,
) -> Option<Vec<&'a str>> {
    let source = value
        .get("source")
        .or_else(|| schema.get("properties")?.get("source")?.get("default"))?;
    let values = source
        .as_array()
        .map_or_else(|| std::slice::from_ref(source), Vec::as_slice);
    values.iter().map(serde_json::Value::as_str).collect()
}

fn accepting_sources(
    via: biomcp_types::Rewrite,
    path: (&str, &str),
    value: &serde_json::Value,
    schema: &serde_json::Value,
    name: &str,
) -> Option<Vec<biodata::Text>> {
    let sources = super::validation::accepted(schema, schema.get("properties")?.get("source")?)?;
    Some(
        sources
            .iter()
            .filter(|source| {
                accepts_filter(via, path, value, schema, name, source.as_str()).unwrap_or(false)
            })
            .cloned()
            .collect(),
    )
}

// Remove only other filters a candidate source rejects. Keep positional operands
// and dependent filters, so the owning constructor remains the compatibility rule.
fn accepts_filter(
    via: biomcp_types::Rewrite,
    path: (&str, &str),
    value: &serde_json::Value,
    schema: &serde_json::Value,
    name: &str,
    source: &str,
) -> Option<bool> {
    let mut isolated = value.as_object()?.clone();
    let source = if value.get("source").is_some_and(serde_json::Value::is_array)
        || super::property_type(schema.get("properties")?.get("source")?) == Some("array")
    {
        serde_json::Value::Array(vec![source.into()])
    } else {
        source.into()
    };
    isolated.insert("source".into(), source);
    loop {
        let Err(cause) = super::rewrite::request(
            via,
            path.0,
            path.1,
            serde_json::Value::Object(isolated.clone()),
        ) else {
            return Some(true);
        };
        if !cause
            .arguments()
            .iter()
            .any(|name| name.as_ref() == "source")
        {
            return Some(false);
        }
        let mut removed = false;
        for other in cause.arguments().iter().map(AsRef::as_ref) {
            if other == name
                || other == "source"
                || schema
                    .get("properties")?
                    .get(other)
                    .is_none_or(|property| property.get("x-positional").is_some())
                || schema
                    .get("required")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|required| {
                        required.iter().any(|value| value.as_str() == Some(other))
                    })
            {
                continue;
            }
            removed |= isolated.remove(other).is_some();
        }
        if !removed {
            return Some(false);
        }
    }
}

fn replacement_step(
    via: biomcp_types::Rewrite,
    verb: &str,
    entity: &str,
    schema: &serde_json::Value,
    value: &serde_json::Value,
) -> Option<biomcp_types::Step> {
    let request = super::rewrite::request(via, verb, entity, value.clone()).ok()?;
    let mut args: Vec<Box<str>> = vec![verb.into(), entity.into()];
    let properties = schema.get("properties")?.as_object()?;
    for (name, property) in properties {
        if property.get("x-positional").is_some()
            && let Some(value) = value.get(name).and_then(serde_json::Value::as_str)
        {
            args.push(value.into());
        }
    }
    for (name, value) in crate::key_order::sorted(value).as_object()? {
        if properties.get(name)?.get("x-positional").is_some() {
            continue;
        }
        let values = value
            .as_array()
            .map_or_else(|| vec![value], |values| values.iter().collect());
        for value in values {
            args.push(format!("--{}", name.replace('_', "-")).into());
            args.push(
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
                    .into(),
            );
        }
    }
    Some(biomcp_types::Step {
        kind: biomcp_types::StepKind::Configure,
        args: args.into(),
        options: super::options(&request),
    })
}

/// An option spelling this command lacks: the call with it spelled as this command takes it.
fn flag_fix(
    root: &Command,
    path: &[&str],
    spelling: &str,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::Step> {
    super::positional::text_flag(root, path, spelling, args)
        .or_else(|| super::positional::source_flag(root, path, spelling, args))
        .or_else(|| super::positional::respelled(root, path, spelling, args))
        .or_else(|| super::positional::hgvs_flag(root, path, spelling, args))
}

/// The root parser, with errors ignored along the command path unless `strict`.
fn lenient(root: &Command, path: &[&str], strict: bool) -> Command {
    let &[verb, entity] = path else {
        return root.clone();
    };
    if strict {
        return root.clone();
    }
    root.clone()
        .ignore_errors(true)
        .mut_subcommand(verb, |command| {
            command
                .ignore_errors(true)
                .mut_subcommand(entity, |command| command.ignore_errors(true))
        })
}

/// An unknown option whose next step respells it as the command takes it lists only the options that call
/// uses, since the whole option list would only repeat help; a call that uses none, such
/// as one with the text as its positional query, needs no list.
fn shorten(arguments: &mut UsageArguments) {
    let (Some(values), Some(step)) = (&arguments.valid_values, arguments.next.first()) else {
        return;
    };
    let used: Vec<_> = values
        .iter()
        .filter(|value| {
            step.args
                .iter()
                .any(|word| word.split('=').next() == Some(value.as_str()))
        })
        .cloned()
        .collect();
    arguments.valid_values = (!used.is_empty()).then(|| used.into());
}
