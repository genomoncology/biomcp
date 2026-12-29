//! Typed tools derive their contracts and CLI spelling from the command registry.
mod arguments;
pub(crate) mod catalog;
pub(super) use catalog::instructions;
mod description;
mod examples;
pub(crate) use examples::calls as example_calls;
pub(in crate::mcp) mod followups;
mod forms;
mod grouping;
#[path = "../../typed_guidance.rs"]
mod guidance;
mod reading;
pub(super) mod recovery;
pub(super) use grouping::Catalog;
mod help;
mod refusal;
mod saved;
mod summary;
mod validation;

pub(super) fn prepare(
    outcome: &mut crate::command::Outcome,
    context: crate::command::Context<'_>,
    args: &[std::ffi::OsString],
    read_only: bool,
) -> io::Result<()> {
    if crate::config::mcp_tool_mode(context.globals, context.settings)
        != crate::config::ToolMode::Typed
    {
        return Ok(());
    }
    let advertised = catalog(context, read_only)?;
    prepare_with_catalog(outcome, context, args, &advertised)
}

/// Spell the reply's next steps as tool calls; a refused option with none gets its correction.
pub(super) fn prepare_with_catalog(
    outcome: &mut crate::command::Outcome,
    context: crate::command::Context<'_>,
    args: &[std::ffi::OsString],
    advertised: &Catalog,
) -> io::Result<()> {
    if crate::config::mcp_tool_mode(context.globals, context.settings)
        != crate::config::ToolMode::Typed
    {
        return Ok(());
    }
    let value = outcome.value_mut()?;
    followups::project(context.root, value, advertised)?;
    recovery::project(context.root, value, args, advertised);
    if value
        .get("next")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
        && value.get("status") == Some(&json!("usage"))
        && let Some(mut call) = summary::correction(context.root, value, args, advertised)
        && let Some(fields) = value.as_object_mut()
    {
        if let Some(call) = call.as_object_mut() {
            call.insert("kind".into(), json!("configure"));
        }
        fields.insert("next".into(), json!([call]));
    }
    if super::discovery::configured(context)
        && value.get("status") == Some(&json!("usage"))
        && matches!(
            value.pointer("/error/code").and_then(Value::as_str),
            Some(
                "usage.arguments"
                    | "usage.unsupported_filter"
                    | "usage.schema"
                    | "usage.unknown_command"
            )
        )
        && let Some(tool) = advertised.current.as_deref()
        && let Some(fields) = value.as_object_mut()
    {
        let lookup = json!({
            "kind": "configure",
            "name": "search_tools",
            "arguments": {"name": tool}
        });
        let mut steps = fields
            .remove("next")
            .and_then(|next| match next {
                Value::Array(steps) => Some(steps),
                _ => None,
            })
            .unwrap_or_default();
        steps.retain(|step| {
            step != &lookup
                && !(step.get("name") == Some(&json!("help"))
                    && step.pointer("/arguments/command") == Some(&json!("")))
        });
        steps.insert(0, lookup);
        fields.insert("next".into(), Value::Array(steps));
    }
    Ok(())
}

pub(super) fn tool_result(
    id: Value,
    completed: &super::research::Completed,
    version: super::protocol::ReplyVersion,
    context: crate::command::Context<'_>,
) -> Value {
    super::protocol::tool_result(id, &completed.outcome, version, context)
}

use biomcp_types::ErrorMessage;
use serde_json::{Value, json};
use std::io;

fn name(verb: &str, entity: &str) -> String {
    catalog::front_map::command_name(verb, entity)
}
/// Catalog tools that are not entity tools. A test walks the real catalog against this list.
const FIXED_TOOLS: [&str; 5] = ["biomcp", "help", "search", "fetch", saved::NAME];
/// Whether a caller-supplied tool name is one this build can serve, so it is safe to log.
pub(in crate::mcp) fn served(tool: &str) -> bool {
    FIXED_TOOLS.contains(&tool) || entity_tool(tool)
}

pub(super) fn entity_tool(tool: &str) -> bool {
    catalog::front_map::ENTITY_TOOLS
        .iter()
        .any(|(name, ..)| *name == tool)
}
pub(in crate::mcp) fn schema(id: &str) -> io::Result<Value> {
    serde_json::from_str(
        crate::schema::find(id).ok_or_else(|| io::Error::other("missing query schema"))?,
    )
    .map_err(Into::into)
}
pub(super) fn tools(
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<Vec<Value>> {
    let mut tools = discovery_tools(context, read_only, &[])?;
    for tool in &mut tools {
        if let Some(description) = tool["description"].as_str() {
            tool["description"] = json!(format!(
                "{description} Reply schema: biomcp schema <id>, id from the reply's schema field."
            ));
        }
    }
    grouping::check_budget(context.settings, &tools)?;
    Ok(tools)
}

pub(super) fn discovery_tools(
    context: crate::command::Context<'_>,
    read_only: bool,
    outputs: &[&str],
) -> io::Result<Vec<Value>> {
    Ok(build_catalog(context, read_only, outputs)?.tools)
}
pub(in crate::mcp) fn catalog(
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<grouping::Catalog> {
    build_catalog(context, read_only, &[])
}

fn build_catalog(
    context: crate::command::Context<'_>,
    read_only: bool,
    outputs: &[&str],
) -> io::Result<grouping::Catalog> {
    let enum_limit = crate::config::mcp_typed_schema_options(context.settings).1;
    let excluded = catalog::excluded(context)?;
    let commands = crate::grammar::command_paths()
        .into_iter()
        .map(|(verb, entity, id)| {
            let schema = schema(id)?;
            if !catalog::available(verb, entity, &schema, &excluded, context.globals.hosted) {
                return Ok(None);
            }
            let read_only = read_only || !crate::command::mcp_policy::can_save(&schema);
            let relevant = catalog::relevant(verb, entity, &schema, &excluded);
            let mut schema = catalog::schema(schema, &relevant);
            if context.globals.hosted {
                schema = catalog::hosted_schema(schema, verb, entity, &excluded);
            }
            let sources = crate::help::coverage::command_sources(verb, entity, &schema)
                .into_iter()
                .filter(|word| {
                    word.parse::<biomcp_types::Source>()
                        .is_ok_and(|source| !excluded.contains(&source))
                })
                .collect();
            let description = description::render(verb, entity, &schema, &sources, &excluded);
            let mut input = arguments::input_with_limit(&schema, enum_limit);
            forms::advertise(&mut input, &forms::forms(verb, &schema), false);
            forms::unadvertise(&mut input, &schema);
            let caller_schema = catalog::caller_schema(schema, verb, entity, &excluded);
            let canonical = json!({"name":name(verb, entity),
                "inputSchema":arguments::input_with_limit(&caller_schema, usize::MAX)});
            Ok(Some(grouping::Command {
                path: (verb, entity, id),
                description,
                input,
                read_only,
                sources,
                canonical,
            }))
        })
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    grouping::catalog(context, read_only, outputs, commands, excluded)
}
pub(super) fn parse(
    context: crate::command::Context<'_>,
    params: &Value,
    mode: crate::config::ToolMode,
    fresh: bool,
    read_only: bool,
) -> Option<Result<super::research::Call, Rejected>> {
    if mode == crate::config::ToolMode::Single {
        return super::research::parse(params).map(Ok);
    }
    let mut catalog = catalog(context, read_only).ok()?;
    let called = params.get("name")?.as_str()?;
    catalog.current = Some(called.into());
    if called == saved::NAME {
        return saved::parse(context, params, read_only, catalog);
    }
    if matches!(called, "help" | "biomcp" | "search" | "fetch") {
        return parse_fixed_tool(context, called, params, catalog);
    }
    let (tool, _, placed, ..) = catalog::front_map::ENTITY_TOOLS
        .iter()
        .find(|(tool, ..)| *tool == called)?;
    let empty = serde_json::Map::new();
    let fields = match params.get("arguments") {
        Some(Value::Object(fields)) => fields,
        Some(Value::Null) | None => &empty,
        Some(_) => return None,
    };
    let actions = catalog.actions(tool);
    Some(
        match understood(context, placed, &actions, fields, (fresh, read_only))? {
            Understood::Call(read, args) => {
                catalog.reading = read;
                Ok(super::research::Call {
                    args,
                    projection: super::research::Projection::Cli,
                    catalog: Some(catalog),
                })
            }
            Understood::Several(several, next) => Err(rejected(
                &several.argument,
                &several.valid,
                next,
                catalog,
                several.cause,
            )),
            Understood::Refused(refused) => Err(Rejected {
                catalog: Some(catalog),
                ..*refused
            }),
        },
    )
}

/// What an entity call is.
enum Understood {
    /// A command line, and the call as read when it was not sent in its right form. One the
    /// command itself refuses is run all the same, for its own refusal.
    Call(Option<reading::Reading>, Vec<std::ffi::OsString>),
    /// Any of these calls, each checked.
    Several(reading::Several, Vec<biomcp_types::Step>),
    Refused(Box<Rejected>),
}

/// A call the ordinary way takes is never read as another. One it refuses is read when that
/// leaves one call, and is refused as ever when it leaves none.
fn understood(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    actions: &[String],
    fields: &reading::Fields,
    asked: (bool, bool),
) -> Option<Understood> {
    let ordinary = ordinary(context.root, placed, actions, fields, asked.0)?;
    if !ordinary
        .as_ref()
        .is_ok_and(|args| crate::command::admits(args, context, asked.1))
    {
        match settled(context, placed, fields, asked) {
            Ok(Some((read, args))) => return Some(Understood::Call(Some(read), args)),
            Ok(None) => {}
            Err(several) => {
                let next = offered(context, placed, &several, asked.1);
                if !next.is_empty() {
                    return Some(Understood::Several(several, next));
                }
            }
        }
    }
    Some(match ordinary {
        Ok(args) => Understood::Call(None, args),
        Err(refused) => Understood::Refused(refused),
    })
}

/// An entity call as it was sent: its command line, or why it has none.
fn ordinary(
    root: &crate::grammar::Root,
    placed: &reading::Placed,
    actions: &[String],
    fields: &reading::Fields,
    fresh: bool,
) -> Option<Result<Vec<std::ffi::OsString>, Box<Rejected>>> {
    let action = fields.get("action").and_then(Value::as_str);
    if placed.iter().any(|(placed, ..)| Some(*placed) == action) {
        return spelled(root, placed, fields, fresh);
    }
    let section = action
        .and_then(|word| refusal::section(root, placed, word, fields))
        .map(|args| step(biomcp_types::StepKind::Section, &args));
    Some(Err(Box::new(rejected(
        "action",
        actions,
        section.into_iter().collect(),
        None,
        cause(action),
    ))))
}

/// The one call a refused call can mean, with its command line, once that call has passed every
/// check a sent one passes before a source is read.
fn settled(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    sent: &reading::Fields,
    asked: (bool, bool),
) -> Result<Option<(reading::Reading, Vec<std::ffi::OsString>)>, reading::Several> {
    Ok(reading::read(placed, sent)?.and_then(|read| checked(context, placed, read, asked)))
}

fn checked(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    mut read: reading::Reading,
    (fresh, read_only): (bool, bool),
) -> Option<(reading::Reading, Vec<std::ffi::OsString>)> {
    let root = context.root;
    let words = |fields: &reading::Fields| spelled(root, placed, fields, fresh)?.ok();
    // While a gene stands for its accession, a real accession checks the rest of the call.
    let whole = |read: &reading::Reading| read.with_accession("P00533");
    let mut args = words(&whole(&read).fields)?;
    if let Some(names) = crate::fields::one_place(root, &args) {
        read.fields.insert("fields".into(), json!(names));
        args = words(&whole(&read).fields)?;
    }
    let read_back = arguments_kept(root, placed, &whole(&read), &args)?;
    if !read_back || !crate::command::admits(&args, context, read_only) {
        return None;
    }
    if read.gene.is_some() {
        args = words(&read.fields)?;
    }
    Some((read, args))
}

/// Whether the command line reads its plain words as the options they came from. After a
/// record ID it takes some words for sections, such as `ALL`, which is also a gene's name.
fn arguments_kept(
    root: &crate::grammar::Root,
    placed: &reading::Placed,
    read: &reading::Reading,
    args: &[std::ffi::OsString],
) -> Option<bool> {
    let (_, command, _) = placed.iter().find(|(action, ..)| *action == read.action)?;
    let (verb, entity, id) = crate::grammar::command_paths()
        .into_iter()
        .find(|&(verb, entity, _)| name(verb, entity) == *command)?;
    let schema = schema(id).ok()?;
    let forms = forms::forms(verb, &schema);
    let sent = read.fields.get(read.action)?.as_object()?;
    let matches = clap::Command::clone(root)
        .try_get_matches_from(
            std::iter::once(std::ffi::OsString::from("biomcp")).chain(args.iter().cloned()),
        )
        .ok()?;
    let (_, matches) = matches.subcommand()?;
    let (_, matches) = matches.subcommand()?;
    let understood = crate::grammar::request_arguments(verb, entity, matches).ok()?;
    let plain = schema
        .get("properties")?
        .as_object()?
        .iter()
        .filter(|(_, node)| {
            node.get("x-positional").is_some() || node.get("x-trailing-section").is_some()
        });
    Some(plain.map(|(field, _)| field.as_str()).all(|field| {
        let value = sent
            .iter()
            .find(|(key, _)| forms::field(&forms, key) == field)
            .map(|(_, value)| value);
        plain_words(value) == plain_words(understood.get(field))
    }))
}

/// The words of a text or list, however they are split, joined or cased.
fn plain_words(value: Option<&Value>) -> Vec<String> {
    let text = match value {
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map_or_else(|| item.to_string(), str::to_owned)
            })
            .collect::<Vec<_>>()
            .join(" "),
        Some(Value::String(text)) => text.clone(),
        Some(value) if !value.is_null() => value.to_string(),
        _ => String::new(),
    };
    text.to_lowercase()
        .split(|letter: char| letter.is_whitespace() || letter == ',')
        .filter(|word| !word.is_empty())
        .map(|word| word.replace('_', "-"))
        .collect()
}

/// The calls a refused call could be, each checked like one that was sent. When only one of
/// them holds some value the caller sent, all are offered or none.
fn offered(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    several: &reading::Several,
    read_only: bool,
) -> Vec<biomcp_types::Step> {
    let calls = several
        .calls
        .iter()
        .map(|call| choice(context, placed, call, read_only));
    if several.together {
        calls.collect::<Option<_>>().unwrap_or_default()
    } else {
        calls.flatten().take(5).collect()
    }
}

/// One of the calls a refused call could be, when it runs as it stands.
fn choice(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    fields: &reading::Fields,
    read_only: bool,
) -> Option<biomcp_types::Step> {
    let (read, args) = settled(context, placed, fields, (false, read_only)).ok()??;
    if read.gene.is_some() {
        return None;
    }
    let chosen = args
        .first()
        .and_then(|word| word.to_str()?.strip_prefix("--fields="));
    let mut step = refusal::runnable(context.root, &args, chosen)?;
    step.kind = biomcp_types::StepKind::Disambiguate;
    Some(step)
}

/// The command line of an entity call whose action is known.
fn spelled(
    root: &crate::grammar::Root,
    placed: &reading::Placed,
    fields: &reading::Fields,
    fresh: bool,
) -> Option<Result<Vec<std::ffi::OsString>, Box<Rejected>>> {
    let action = fields.get("action").and_then(Value::as_str);
    let &(action, command, _) = placed.iter().find(|(placed, ..)| Some(*placed) == action)?;
    // Schema-filling clients may populate every action. Only the chosen payload is read.
    if let Some(key) = fields.keys().find(|key| {
        !matches!(key.as_str(), "action" | "fields")
            && !placed.iter().any(|(name, ..)| *name == key.as_str())
    }) {
        return Some(Err(Box::new(rejected(
            key,
            &["action".into(), action.into()],
            Vec::new(),
            None,
            ErrorMessage::ArgumentUnknown,
        ))));
    }
    let path = crate::grammar::command_paths()
        .into_iter()
        .find(|&(verb, entity, _)| name(verb, entity) == command)?;
    let mut values = fields.get(action).cloned().unwrap_or_else(|| json!({}));
    let chosen = match refusal::take_fields(fields.get("fields"), &mut values) {
        Ok(chosen) => chosen,
        Err(cause) => {
            let form = refusal::fields_form(&cause);
            return Some(Err(Box::new(rejected(
                "fields",
                &[form],
                Vec::new(),
                None,
                cause,
            ))));
        }
    };
    command_args(root, path, action, &values, (fresh, chosen.as_deref()))
}

/// Check one action's object against its command's schema and spell its CLI call.
fn command_args(
    root: &crate::grammar::Root,
    (verb, entity, id): (&'static str, &'static str, &'static str),
    action: &str,
    values: &Value,
    (fresh, chosen): (bool, Option<&str>),
) -> Option<Result<Vec<std::ffi::OsString>, Box<Rejected>>> {
    let schema = schema(id).ok()?;
    let input = arguments::input(&schema);
    let forms = forms::forms(verb, &schema);
    let mut values = values.clone();
    forms::omit_unset(&mut values, &forms, &input, &schema);
    let normalized = forms::normalize(&mut values, &forms, &input);
    // Either paging name reaches the field the command reads it from (1061).
    if let Some(fields) = values.as_object_mut() {
        crate::grammar::paging::rename(&schema, fields);
    }
    let refused = normalized.err().or_else(|| {
        (!validation::valid(&input, &values)).then(|| {
            let unknown = refusal::unknown(&input, &values);
            forms::Refused {
                cause: match unknown.as_deref() {
                    Some("hgvs") if (verb, entity) == ("search", "variant") => {
                        ErrorMessage::ArgumentHgvsSearch
                    }
                    Some(_) => ErrorMessage::ArgumentUnknown,
                    None => ErrorMessage::ArgumentValue,
                },
                argument: unknown.unwrap_or_else(|| action.into()),
                valid: refusal::names(&input, &forms),
            }
        })
    });
    if let Some(refused) = refused {
        let known = refusal::known(&input, &values);
        let args = arguments::cli(root, verb, entity, &schema, &known)?;
        let specific = (refused.cause == ErrorMessage::ArgumentUnknown
            && refused.argument == "source"
            && values.as_object()?.len() == known.as_object()?.len() + 1)
            .then(|| refusal::source(root, &[verb, entity], &args, &values))
            .flatten();
        let mut error = refusal::arguments(&refused, &["help", verb, entity])?;
        if let Some(specific) = specific {
            error = specific;
        } else if let biomcp_types::UsageError::Arguments(usage) = &mut error {
            let steps = refusal::split(root, (verb, entity), &schema, &values, &refused, chosen);
            if !steps.is_empty() {
                usage.next = steps;
            } else if (verb, entity) == ("get", "cell-line")
                && refused.cause == ErrorMessage::ArgumentValue
                && let Some(step) = values
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(crate::grammar::cell_line_name)
            {
                usage.next = vec![step];
                usage.message = crate::grammar::needs((verb, entity), &usage.next);
            } else if refusal::unknown(&input, &values).as_ref() == Some(&refused.argument)
                && let Some(step) = refusal::fix(root, &args, &input, &values)
            {
                usage.next = vec![step];
            }
        }
        return Some(Err(Box::new(Rejected {
            error,
            args,
            command: Some((verb, entity, id)),
            catalog: None,
        })));
    }
    let mut args = arguments::cli(root, verb, entity, &schema, &values)?;
    if fresh {
        args.insert(2, "--fresh".into());
    }
    if let Some(chosen) = chosen {
        args.insert(0, format!("--fields={chosen}").into());
    }
    Some(Ok(args))
}

/// A gene read in place of an accession, looked up when the call runs.
pub(super) enum Protein {
    /// The call for the one reviewed human accession the gene leads to.
    One(Vec<std::ffi::OsString>, Value),
    /// The gene leads to none, to several, or the sources could not say: the reply, the command
    /// that gave it, and the call that was not read when no other call is offered as ever.
    Unsettled(
        crate::command::Outcome,
        Vec<std::ffi::OsString>,
        Option<Value>,
    ),
}

/// Ask the sources which protein a gene names, as `get protein` does.
pub(super) fn protein(
    catalog: &Catalog,
    context: crate::command::Context<'_>,
    http: bool,
) -> io::Result<Option<Protein>> {
    let Some((read, tool, (symbol, option))) = catalog
        .reading
        .as_ref()
        .zip(catalog.current.as_deref())
        .and_then(|(read, tool)| Some((read, tool, read.gene.as_ref()?)))
    else {
        return Ok(None);
    };
    let root = context.root;
    let placed = catalog::front_map::ENTITY_TOOLS
        .iter()
        .find(|(name, ..)| *name == tool)
        .map(|(_, _, placed, ..)| *placed)
        .unwrap_or_default();
    let mut lookup: Vec<std::ffi::OsString> =
        ["get", "protein", symbol.as_str()].map(Into::into).into();
    let fresh = context.globals.fresh;
    if fresh {
        lookup.insert(2, "--fresh".into());
    }
    let mut found = if http {
        crate::command::tool_http(&lookup, context)?
    } else {
        crate::command::tool(&lookup, context)?
    };
    let item = found.value()?.pointer("/result/items/0");
    let accession = |header: &Value| {
        (header.get("reviewed") == Some(&json!(true)))
            .then(|| header.pointer("/protein/accession")?.as_str())
            .flatten()
            .map(str::to_owned)
    };
    let complete = item.and_then(|item| item.get("status")) == Some(&json!("complete"));
    let one = item
        .and_then(|item| accession(item.get("header")?))
        .filter(|_| complete);
    if let Some(one) = one {
        let read = read.with_accession(&one);
        return match spelled(root, placed, &read.fields, fresh) {
            Some(Ok(args)) => Ok(Some(Protein::One(args, read.call(tool)))),
            _ => Err(io::Error::other("protein call was not spelled")),
        };
    }
    let several: Vec<_> = item
        .and_then(|item| item.get("candidates"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(accession)
        .collect();
    let failed = failed_sources(found.value()?);
    if complete && !several.is_empty() {
        let next = calls_with(context, placed, read, &several, http);
        let refused = rejected(option, &several, next, None, ErrorMessage::ArgumentMissing);
        let outcome = crate::command::usage_envelope(refused.error, crate::command::Encoding::Mcp)?;
        return Ok(Some(Protein::Unsettled(outcome, refused.args, None)));
    }
    // The lookup only serves the call. Without a protein its reply answers nothing that was
    // asked, so it never stands in for the answer.
    let absent = found.value()?.get("status") == Some(&json!("absent"));
    if failed.is_empty() && (complete || absent) {
        let why = format!("No reviewed human protein was found for {symbol}");
        let refused = without_protein(placed, read.action);
        let outcome = crate::command::usage_envelope(refused.error, crate::command::Encoding::Mcp)?;
        let said = read.unread(tool, &why);
        return Ok(Some(Protein::Unsettled(outcome, refused.args, Some(said))));
    }
    let open = unread_records(found.value()?);
    let mut left = failed;
    left.extend(open.iter().map(|id| format!("{id} was not read")));
    let left = if left.is_empty() {
        String::new()
    } else {
        format!(" ({})", left.join("; "))
    };
    let why = format!("The lookup of the protein for {symbol} did not finish{left}");
    let known: Vec<_> = several.into_iter().chain(open).collect();
    let next = calls_with(context, placed, read, &known, http);
    let said = read.unread(tool, &why);
    unfinished(&mut found, &next)?;
    Ok(Some(Protein::Unsettled(found, lookup, Some(said))))
}

/// The refusal of a gene that names no protein, with the help of the action it was sent to.
fn without_protein(placed: &reading::Placed, action: &str) -> Rejected {
    let help = placed
        .iter()
        .find(|(name, ..)| *name == action)
        .and_then(|(_, command, _)| {
            crate::grammar::command_paths()
                .into_iter()
                .find(|&(verb, entity, _)| name(verb, entity) == *command)
        })
        .map(|(verb, entity, _)| {
            let words = ["help", verb, entity].map(std::ffi::OsString::from);
            step(biomcp_types::StepKind::Configure, &words)
        });
    rejected(
        "gene",
        &[],
        help.into_iter().collect(),
        None,
        ErrorMessage::ArgumentRefused,
    )
}

/// The call for each of these accessions, all or none.
fn calls_with(
    context: crate::command::Context<'_>,
    placed: &reading::Placed,
    read: &reading::Reading,
    accessions: &[String],
    read_only: bool,
) -> Vec<biomcp_types::Step> {
    accessions
        .iter()
        .map(|id| choice(context, placed, &read.with_accession(id).fields, read_only))
        .collect::<Option<_>>()
        .unwrap_or_default()
}

/// Each source that did not answer, with its reason. One that says `not-found` did answer.
fn failed_sources(reply: &Value) -> Vec<String> {
    let sources = reply.get("sources").and_then(Value::as_array);
    sources
        .into_iter()
        .flatten()
        .filter(|source| {
            source.get("state") == Some(&json!("failed"))
                && source.get("reason") != Some(&json!("not-found"))
        })
        .filter_map(|source| {
            let name = source.get("source")?.as_str()?;
            let reason = source.get("reason").and_then(Value::as_str);
            Some(match reason {
                Some(reason) => format!("{name} failed: {reason}"),
                None => format!("{name} failed"),
            })
        })
        .collect()
}

/// The UniProt records a reply names but could not read.
fn unread_records(reply: &Value) -> Vec<String> {
    let problems = reply.get("problems").and_then(Value::as_array);
    problems
        .into_iter()
        .flatten()
        .filter(|problem| problem.get("source") == Some(&json!("uniprot")))
        .filter_map(|problem| Some(problem.get("record")?.as_str()?.to_owned()))
        .collect()
}

/// An unfinished lookup as the reply to the call it served: what failed stays, and what it found
/// goes, because it is no part of that call's answer. `next` keeps the calls for the proteins it
/// names and the download of a missing copy.
fn unfinished(found: &mut crate::command::Outcome, calls: &[biomcp_types::Step]) -> io::Result<()> {
    use crate::exit::Status;
    if matches!(found.status, Status::Success | Status::Absent) {
        found.status = Status::Failed;
    }
    let Some(reply) = found.value_mut()?.as_object_mut() else {
        return Ok(());
    };
    // What was found in part, or found to be absent, was the protein and not the answer.
    if let Some(status) = reply.get_mut("status")
        && matches!(status.as_str(), Some("complete" | "partial" | "absent"))
    {
        *status = json!("failed");
    }
    for part in ["result", "page", "incomplete"] {
        reply.shift_remove(part);
    }
    let mut next: Vec<Value> = calls
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<_, _>>()?;
    if let Some(Value::Array(steps)) = reply.shift_remove("next") {
        let sync = |step: &Value| step.pointer("/args/0") == Some(&json!("sync"));
        next.extend(steps.into_iter().filter(sync));
    }
    if !next.is_empty() {
        reply.insert("next".into(), json!(next));
    }
    Ok(())
}

/// Say in the reply how a call was read, or that it was not, right after its status.
pub(super) fn say(
    outcome: &mut crate::command::Outcome,
    said: &str,
    call: Value,
) -> io::Result<()> {
    if let Some(reply) = outcome.value_mut()?.as_object_mut() {
        let at = reply
            .keys()
            .position(|key| key == "status")
            .map_or(reply.len(), |at| at + 1);
        reply.shift_insert(at, said.into(), call);
    }
    Ok(())
}

fn parse_fixed_tool(
    context: crate::command::Context<'_>,
    called: &str,
    params: &Value,
    catalog: Catalog,
) -> Option<Result<super::research::Call, Rejected>> {
    if called != "help" && !catalog.tools.iter().any(|tool| tool["name"] == called) {
        return None;
    }
    let parsed = if called == "help" {
        help::parse(params)
    } else {
        super::research::parse(params)
    };
    match parsed {
        Some(mut call) => {
            call.catalog = Some(catalog);
            Some(Ok(call))
        }
        None if super::discovery::configured(context) => {
            let expected = match called {
                "help" => "command",
                "biomcp" => "args",
                "search" => "query",
                "fetch" => "id",
                _ => return None,
            };
            simple_rejection(params, expected, catalog)
        }
        None => None,
    }
}

/// Refuse a single-parameter tool call (`help`, `biomcp`, `search`, `fetch`) in compact mode
/// as a usage error so its first next step offers `search_tools {"name": TOOL}`.
fn simple_rejection(
    params: &Value,
    expected: &str,
    catalog: Catalog,
) -> Option<Result<super::research::Call, Rejected>> {
    let empty = serde_json::Map::new();
    let fields = match params.get("arguments") {
        Some(Value::Object(fields)) => fields,
        Some(Value::Null) | None => &empty,
        Some(_) => return None,
    };
    if let Some(unknown) = fields.keys().find(|key| key.as_str() != expected) {
        return Some(Err(rejected(
            unknown,
            &[expected.into()],
            Vec::new(),
            catalog,
            ErrorMessage::ArgumentUnknown,
        )));
    }
    let message = if fields.contains_key(expected) {
        ErrorMessage::ArgumentValue
    } else {
        ErrorMessage::ArgumentMissing
    };
    Some(Err(rejected(expected, &[], Vec::new(), catalog, message)))
}

fn step(kind: biomcp_types::StepKind, args: &[std::ffi::OsString]) -> biomcp_types::Step {
    biomcp_types::Step {
        kind,
        args: args
            .iter()
            .map(|word| word.to_string_lossy().into())
            .collect(),
        options: Default::default(),
    }
}

/// Refuse an entity call's own shape: a missing or unknown action, or a field beside it.
/// `next` holds the calls it could be; help stands in when there is none.
fn rejected(
    argument: &str,
    valid: &[String],
    mut next: Vec<biomcp_types::Step>,
    catalog: impl Into<Option<Catalog>>,
    message: ErrorMessage,
) -> Rejected {
    if next.is_empty() {
        next.push(step(biomcp_types::StepKind::Configure, &["help".into()]));
    }
    let error = biomcp_types::UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some(argument.into()),
        valid_values: (!valid.is_empty())
            .then(|| {
                valid
                    .iter()
                    .map(|value| biodata::Text::new(value).ok())
                    .collect::<Option<Vec<_>>>()
                    .map(Into::into)
            })
            .flatten(),
        next,
        message: Some(message),
    });
    Rejected {
        error,
        args: vec!["help".into()],
        command: None,
        catalog: catalog.into(),
    }
}

/// A required word left out is missing; one given but not accepted is a bad value.
fn cause(given: Option<&str>) -> ErrorMessage {
    given.map_or(ErrorMessage::ArgumentMissing, |_| {
        ErrorMessage::ArgumentValue
    })
}

pub(super) struct Rejected {
    error: biomcp_types::UsageError,
    args: Vec<std::ffi::OsString>,
    /// The command whose arguments were refused; none when the entity call's shape was.
    command: Option<(&'static str, &'static str, &'static str)>,
    catalog: Option<Catalog>,
}
pub(super) fn rejection(
    id: Value,
    mut rejected: Rejected,
    version: super::protocol::ReplyVersion,
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<Value> {
    if context.globals.hosted
        && let Some((verb, entity, id)) = rejected.command
    {
        let excluded = catalog::excluded(context)?;
        let schema = catalog::hosted_schema(schema(id)?, verb, entity, &excluded);
        if let biomcp_types::UsageError::Arguments(arguments) = &mut rejected.error
            && let Some(values) = arguments.valid_values.take()
        {
            let forms = forms::forms(verb, &schema);
            let values = values
                .into_vec()
                .into_iter()
                .filter(|value| {
                    schema
                        .get("properties")
                        .and_then(|fields| fields.get(forms::field(&forms, value.as_str())))
                        .is_some()
                })
                .collect::<Vec<_>>();
            arguments.valid_values = (!values.is_empty()).then(|| values.into());
        }
    }
    let mut outcome =
        crate::command::usage_envelope(rejected.error, crate::command::Encoding::Mcp)?;
    super::hosted::project(
        &mut outcome,
        context,
        &rejected.args,
        rejected.catalog.as_ref(),
    )?;
    if let Some(catalog) = rejected.catalog.as_ref() {
        prepare_with_catalog(&mut outcome, context, &rejected.args, catalog)?;
    } else {
        prepare(&mut outcome, context, &rejected.args, read_only)?;
    }
    Ok(tool_result(
        id,
        &super::research::Completed { outcome },
        version,
        context,
    ))
}
