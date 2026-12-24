//! Suggest only requests accepted by the registry's existing checked constructors.
use biomcp_types::{PhenotypeSource, Request, Rewrite, Step, StepKind};
use serde_json::Value;

pub(super) fn checked(via: Rewrite, path: (&str, &str), value: Value) -> Option<Step> {
    let request = super::rewrite::request(via, path.0, path.1, value).ok()?;
    run(&request)
}

/// The corrected call, with the options it also takes, so the fix needs no help read.
pub(super) fn run(request: &biomcp_types::Request) -> Option<Step> {
    let mut step = crate::spell::step(
        StepKind::Configure,
        &biomcp_query::Action::Run {
            request: request.clone(),
            fresh: false,
        },
    )
    .ok()?;
    step.options = super::options(request);
    Some(step)
}

/// A corrected call, and whether it is certain: false only when `allow_omission` let it drop
/// what the caller asked for, which is a guess that keeps help beside it. A listed value is
/// offered only when it is certain; a bare command, or several values that would each pass,
/// get no correction.
pub(super) fn corrected(
    via: Rewrite,
    path: (&str, &str),
    schema: &Value,
    value: &Value,
    names: &[&str],
    allow_omission: bool,
) -> Option<(Step, bool)> {
    if let Some(step) = checked(via, path, value.clone()) {
        return Some((step, true));
    }
    for name in names {
        let property = schema.get("properties")?.get(*name)?;
        if allow_omission && let Some(values) = value.get(*name).and_then(Value::as_array) {
            let accepted: Vec<_> = values
                .iter()
                .filter(|item| {
                    let mut candidate = value.clone();
                    let Some(fields) = candidate.as_object_mut() else {
                        return false;
                    };
                    fields.insert((*name).into(), Value::Array(vec![(*item).clone()]));
                    checked(via, path, candidate).is_some()
                })
                .cloned()
                .collect();
            if !accepted.is_empty() {
                let mut candidate = value.clone();
                candidate
                    .as_object_mut()?
                    .insert((*name).into(), Value::Array(accepted));
                if let Some(step) = checked(via, path, candidate) {
                    return Some((step, true));
                }
            }
        }
        // Without the refused filter or section the call asks for less than the caller did,
        // so it is a guess that keeps help beside it.
        if allow_omission {
            let mut candidate = value.clone();
            candidate.as_object_mut()?.remove(*name);
            if let Some(step) = checked(via, path, candidate) {
                return Some((step, false));
            }
        }
        let missing = value.get(*name).is_none() || allow_omission;
        let defaulted = missing && property.get("default").is_some();
        // A PGx selector may leave just one provider when the supplied source name is unknown.
        let unknown_pgx_source = path == ("search", "pgx")
            && *name == "source"
            && value
                .get(*name)
                .and_then(Value::as_str)
                .is_some_and(|given| {
                    super::validation::accepted(schema, property).is_some_and(|sources| {
                        !sources
                            .iter()
                            .any(|source| source.as_str().eq_ignore_ascii_case(given))
                    })
                });
        let mut passing = candidates(schema, property, missing || unknown_pgx_source)
            .into_iter()
            .enumerate()
            .filter_map(|(index, replacement)| {
                let mut candidate = value.clone();
                candidate
                    .as_object_mut()?
                    .insert((*name).into(), replacement);
                checked(via, path, candidate).map(|step| (index, step))
            });
        if let Some((index, step)) = passing.next() {
            // The declared default is certain, and so is the only listed value that passes when
            // the call already names what it is after. Otherwise the value is a guess: on a bare
            // command the call shows no intent to pick it (bare `search drug` runs only on
            // recalls), and among several passing values the first is only the first declared.
            // Help alone answers those refusals.
            let certain = (defaulted && index == 0)
                || (passing.next().is_none() && super::options::names_something(schema, value));
            return certain.then_some((step, true));
        }
    }
    None
}

fn candidates(schema: &Value, property: &Value, missing: bool) -> Vec<Value> {
    let resolved = super::validation::resolve(schema, property);
    // A supplied value expresses intent. Only a singleton vocabulary is unambiguous.
    if !missing
        && resolved
            .get("enum")
            .and_then(Value::as_array)
            .is_none_or(|v| v.len() != 1)
    {
        return Vec::new();
    }
    let mut values: Vec<_> = property
        .get("default")
        .filter(|_| missing)
        .into_iter()
        .cloned()
        .chain(
            resolved
                .get("enum")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .cloned(),
        )
        .collect();
    // An integer's schema minimum is never offered: it is no one's value, and a model copies
    // it as if it named the input's record, as `civic_profile: 1` and `drug_index: 0` did
    // (1251, 1255).
    if super::property_type(property) == Some("array") {
        values = values
            .into_iter()
            .map(|value| {
                if value.is_array() {
                    value
                } else {
                    Value::Array(vec![value])
                }
            })
            .collect();
    }
    values
}

/// An unqualified cell line name belongs to search, which can return its accession.
pub(crate) fn cell_line_name(name: &str) -> Option<Step> {
    if name.contains(':') || name.to_ascii_uppercase().starts_with("CVCL_") {
        return None;
    }
    checked(
        Rewrite::SearchCellLine,
        ("search", "cell-line"),
        serde_json::json!({"query": name}),
    )
}

/// What a `get` needs, when its correction is a search. The generic message names no command, so
/// a reader took the search beside it for the command that refused (1665).
pub(crate) fn needs(path: (&str, &str), next: &[Step]) -> Option<biomcp_types::ErrorMessage> {
    use biomcp_types::ErrorMessage;
    let searches = next.first().is_some_and(|step| {
        matches!(step.args.as_ref(), [verb, leaf, ..] if &**verb == "search" && &**leaf == path.1)
    });
    match path {
        ("get", "cell-line") if searches => Some(ErrorMessage::CellLineAccession),
        ("get", "drug") if searches => Some(ErrorMessage::DrugCommunicationId),
        _ => None,
    }
}

/// A refusal with one known correction. FDA communication IDs come from search, markets
/// takes a name and at most a source, and label history offsets need every-version mode.
pub(super) fn fixed(
    via: Rewrite,
    path: (&str, &str),
    value: &Value,
    cause: &biomcp_types::QueryInvalid,
) -> Option<Step> {
    if path == ("get", "cell-line") && matches!(cause.arguments(), [name] if name.as_ref() == "id")
    {
        return cell_line_name(value.get("id")?.as_str()?);
    }
    let fda_dsc = biomcp_types::DrugSource::FdaDsc;
    if path == ("get", "drug")
        && matches!(cause.arguments(), [name] if name.as_ref() == "input")
        && value
            .get("source")
            .and_then(Value::as_str)
            .is_some_and(|source| source.eq_ignore_ascii_case(fda_dsc.as_str()))
    {
        let query_input = match value.get("input")? {
            Value::Array(items) if items.len() == 1 => items.first()?,
            other @ Value::String(_) => other,
            _ => return None,
        };
        return checked(
            Rewrite::Direct,
            ("search", "drug"),
            serde_json::json!({"query": query_input, "source": fda_dsc}),
        );
    }
    if path == ("get", "diagnostic")
        && matches!(cause.arguments(), [name] if name.as_ref() == "supplement")
    {
        let mut candidate = value.clone();
        let fields = candidate.as_object_mut()?;
        for key in [
            "supplement",
            "find",
            "section_limit",
            "section_offset",
            "bundle_revision",
        ] {
            fields.remove(key);
        }
        fields.insert("section".into(), Value::String("supplements".into()));
        return checked(via, path, candidate);
    }
    if path == ("get", "variant")
        && cause
            .arguments()
            .iter()
            .any(|name| name.as_ref() == "civic_profile")
    {
        return civic_profile_dropped(via, value);
    }
    let mut candidate = value.clone();
    let fields = candidate.as_object_mut()?;
    match cause.message()? {
        biomcp_types::ErrorMessage::DrugMarketsSource => {
            for name in cause.arguments() {
                fields.remove(name.as_ref());
            }
        }
        biomcp_types::ErrorMessage::LabelHistoryOffset => {
            fields.insert("every_version".into(), Value::Bool(true));
        }
        _ => return None,
    }
    checked(via, path, candidate)
}

/// A CIViC profile ID comes from the source, never from the schema's minimum, which a model
/// copies as if it were the input's profile (1251). The call without the profile works when the
/// input names one profile; otherwise the profile overview lists each profile's real ID.
fn civic_profile_dropped(via: Rewrite, value: &Value) -> Option<Step> {
    let mut candidate = value.clone();
    let fields = candidate.as_object_mut()?;
    fields.remove("civic_profile");
    checked(via, ("get", "variant"), candidate.clone()).or_else(|| {
        let fields = candidate.as_object_mut()?;
        fields.remove("civic_kind");
        fields.remove("civic_cursor");
        checked(via, ("get", "variant"), candidate)
    })
}

/// A certain correction replaces help: the refusal's only step is the call to run.
pub(super) fn next(arguments: &mut biomcp_types::UsageArguments, corrected: Option<Step>) {
    if let Some(step) = corrected {
        arguments.next.retain(|step| !is_help(step));
        arguments.next.insert(0, step);
    }
}

pub(super) fn is_help(step: &Step) -> bool {
    step.args
        .first()
        .is_some_and(|word| word.as_ref() == "help")
}

/// A request refused before any source is read, for one argument with named valid values:
/// when the call already asks for something and exactly one valid value passes the check,
/// that call replaces help. When several pass, or the call names nothing but the command,
/// any value would be a guess, so help stays.
pub(crate) fn prepared(
    request: &biomcp_types::Request,
    mut error: biomcp_types::UsageError,
) -> biomcp_types::UsageError {
    use biomcp_types::{DrugSection, ErrorMessage, Request, UsageError};
    if let (
        Request::GetDrug(query),
        UsageError::SourceSelector {
            message: ErrorMessage::DrugFdaRegulatorySection,
            next,
            ..
        },
    ) = (request, &mut error)
        && let Ok(approvals) = query.for_section(DrugSection::Approvals)
        && let Some(step) = run(&Request::GetDrug(approvals))
    {
        *next = vec![step];
    } else if let (
        Request::GetDrugBatch(batch),
        UsageError::SourceSelector {
            message: ErrorMessage::DrugFdaRegulatorySection,
            next,
            ..
        },
    ) = (request, &mut error)
        && let Ok(approvals) = batch.for_section(DrugSection::Approvals)
        && let Some(step) = run(&Request::GetDrugBatch(approvals))
    {
        *next = vec![step];
    }
    let UsageError::Arguments(arguments) = &mut error else {
        return error;
    };
    if arguments.next.iter().any(|step| !is_help(step)) || !super::options::asked(request) {
        return error;
    }
    let (Some(argument), Some(values)) = (&arguments.argument, &arguments.valid_values) else {
        return error;
    };
    let (verb, entity) = request.path();
    let name = argument.trim_start_matches('-').replace('-', "_");
    let (Some(schema), Ok(value)) = (
        super::validation::schema(verb, entity),
        super::rewrite::query_value(request),
    ) else {
        return error;
    };
    let array = schema
        .pointer(&format!("/properties/{name}"))
        .and_then(super::property_type)
        == Some("array");
    let mut passing = values.iter().filter_map(|choice| {
        let choice = Value::from(choice.as_str());
        let mut candidate = value.clone();
        candidate.as_object_mut()?.insert(
            name.clone(),
            if array {
                Value::Array(vec![choice])
            } else {
                choice
            },
        );
        let request = super::rewrite::request(request.rewrite(), verb, entity, candidate).ok()?;
        // The corrected call must pass the same check that refused this one.
        biomcp_query::Action::Run {
            request: request.clone(),
            fresh: false,
        }
        .prepare()
        .ok()?;
        run(&request)
    });
    let corrected = match (passing.next(), passing.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    };
    next(arguments, corrected);
    error
}

/// An option no spelling of this command takes: the same call without it, and without the
/// word after it when that word is not an option, if that call checks. No call is offered
/// when the word after it could also be the caller's own operand.
pub(super) fn dropped(
    root: &clap::Command,
    spelling: &str,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::Step> {
    let spelling = spelling.split('=').next()?;
    let at = args.iter().position(|word| {
        word.to_str().is_some_and(|word| {
            word == spelling
                || word
                    .strip_prefix(spelling)
                    .is_some_and(|rest| rest.starts_with('='))
        })
    })?;
    if args.iter().take(at).any(|word| word.to_str() == Some("--")) {
        return None;
    }
    let after_option = args
        .iter()
        .take(at)
        .any(|word| word.to_str().is_some_and(|word| word.starts_with('-')));
    let mut without = args.to_vec();
    let flag = without.remove(at);
    if !flag.to_str()?.contains('=')
        && without
            .get(at)
            .and_then(|word| word.to_str())
            .is_some_and(|word| !word.starts_with('-'))
    {
        // The word after the option may be its value or the caller's own search word. When
        // the call also reads with that word kept, which one it is would be a guess — unless
        // an earlier flag already ended the leading positional operands.
        if !after_option && super::parse(root, &without).is_ok() {
            return None;
        }
        without.remove(at);
    }
    let biomcp_query::Action::Run { request, .. } = super::parse(root, &without).ok()?.action?
    else {
        return None;
    };
    // The offered call must also pass the check made before any source is read, or be the
    // one correction that check names.
    let action = biomcp_query::Action::Run {
        request: request.clone(),
        fresh: false,
    };
    match action.prepare() {
        Ok(_) => run(&request),
        Err(error) => match prepared(&request, error) {
            biomcp_types::UsageError::Arguments(arguments) => arguments
                .next
                .into_iter()
                .next()
                .filter(|step| !is_help(step)),
            _ => None,
        },
    }
}

/// A filter or section the selected source refuses, kept with the one source that accepts it
/// and passes the check made before any source is read. It is certain only when the caller
/// named no source, so the default was refused; replacing a source the caller named drops
/// something they asked for, so that swap is a guess that keeps help beside it.
pub(super) fn source_swap(
    via: Rewrite,
    path: (&str, &str),
    schema: &Value,
    value: &Value,
    valid: &[&str],
    fields: &[String],
) -> Option<(Step, bool)> {
    let array = schema
        .pointer("/properties/source")
        .and_then(super::property_type)
        == Some("array");
    let mut passing = valid.iter().filter_map(|source| {
        let source = Value::from(*source);
        let mut candidate = value.clone();
        candidate.as_object_mut()?.insert(
            "source".into(),
            if array {
                Value::Array(vec![source])
            } else {
                source
            },
        );
        let request = super::rewrite::request(via, path.0, path.1, candidate).ok()?;
        biomcp_query::Action::Run {
            request: request.clone(),
            fresh: false,
        }
        .prepare()
        .ok()?;
        let mut step = run(&request)?;
        if let Request::GetPhenotype(query) = &request
            && query.source() == PhenotypeSource::Monarch
            && query.source() == query.default_source()
            && value
                .get("source")
                .and_then(Value::as_str)
                .is_some_and(|source| source.eq_ignore_ascii_case(PhenotypeSource::Hpo.as_str()))
        {
            // Changing HPO to Monarch should be visible even when Monarch is the default.
            let mut args = step.args.into_vec();
            args.extend(["--source".into(), query.source().as_str().into()]);
            step.args = args.into_boxed_slice();
        }
        crate::fields::carry_to_correction(&request, fields, &mut step);
        Some(step)
    });
    let only = passing.next()?;
    if passing.next().is_some() || !super::options::names_something(schema, value) {
        return None;
    }
    let named = value.get("source").is_some_and(|source| !source.is_null());
    Some((only, !named))
}
