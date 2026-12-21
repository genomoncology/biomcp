//! A section word the command does not have is answered with the call that works.
//!
//! The fix is derived from what the command already declares: a section another name stands
//! for, the sections a named source publishes, the source selector, and the label headings.
//! It is offered as the next call and never run in place of the one given.
use biomcp_types::{ErrorMessage, Source, Step, UsageArguments, UsageError};
use clap::Command;
use serde_json::{Map, Value, json};
use std::ffi::OsString;

/// Section words agents type for a section under its own name, by entity.
const SYNONYMS: &[(&str, &str, &str)] = &[
    ("article", "text", "fulltext"),
    ("article", "full-text", "fulltext"),
    ("article", "full_text", "fulltext"),
    ("article", "body", "fulltext"),
];

/// Send reader options through the article text parser, including its selector
/// conflicts and save policy. A bare section still follows get's batch rules.
pub(super) fn reader_args(
    root: &Command,
    args: &[OsString],
    section: &str,
) -> Option<Vec<OsString>> {
    let start = super::command_start(root, args, false);
    let [verb, entity, id, word, rest @ ..] = args.get(start..)? else {
        return None;
    };
    if verb != "get"
        || entity != "article"
        || id.to_str()?.starts_with('-')
        || !word.to_str()?.eq_ignore_ascii_case(section)
        || !rest.iter().take_while(|arg| *arg != "--").any(|arg| {
            matches!(
                arg.to_str().and_then(|s| s.split('=').next()),
                Some("--find" | "--save")
            )
        })
    {
        return None;
    }
    let mut reader = args.get(..start)?.to_vec();
    reader.extend(["article".into(), "text".into(), id.clone()]);
    reader.extend_from_slice(rest);
    Some(reader)
}

/// A single PMID followed by `text` takes the same reader path as `article text`.
pub(super) fn article_text(
    verb: &str,
    entity: &str,
    value: &Value,
) -> Option<biomcp_types::Request> {
    if (verb, entity) != ("get", "article") {
        return None;
    }
    let fields = value.as_object()?;
    let [id, word] = fields.get("input")?.as_array()?.as_slice() else {
        return None;
    };
    if fields.len() != 1 || !word.as_str()?.eq_ignore_ascii_case("text") {
        return None;
    }
    let id = id.as_str()?.parse().ok()?;
    Some(biomcp_types::Request::ArticleText(
        biomcp_types::ArticleText::from_pmid(id),
    ))
}

/// A publisher passed to gene get's unsupported --source flag can name a section.
pub(super) fn gene_source_refusal(
    root: &Command,
    candidate: Vec<OsString>,
    source: Source,
) -> Option<super::ParseInvalid> {
    if !matches!(source, Source::ClinGen | Source::Gencc | Source::Gnomad) {
        return None;
    }
    let matches = root
        .clone()
        .try_get_matches_from(std::iter::once(OsString::from("biomcp")).chain(candidate))
        .ok()?;
    let matches = matches
        .subcommand_matches("get")?
        .subcommand_matches("gene")?;
    let explicit = matches.try_get_raw("section").ok().flatten().is_some();
    let mut value = super::request_arguments("get", "gene", matches).ok()?;
    let fields = value.as_object_mut()?;
    if matches!(source, Source::ClinGen | Source::Gencc) {
        // The trailing validity shorthand, or the disease section word gene-validity, is a
        // section request after at least one gene ID.
        let validity = biomcp_types::DiseaseSection::GeneValidity.as_str();
        let key = if fields.contains_key("section") {
            "section"
        } else {
            "input"
        };
        if let Some(words) = fields.get_mut(key).and_then(Value::as_array_mut)
            && (key == "section" || !explicit && words.len() > 1)
            && words
                .last()
                .and_then(Value::as_str)
                .is_some_and(|word| word == "validity" || word == validity)
        {
            words.pop();
        }
    }
    let schema = super::validation::schema("get", "gene")?;
    by_source("get", "gene", &schema, fields, source)?;
    let next = super::positional::complete(("get", "gene"), &schema, &value)?;
    Some(super::ParseInvalid {
        usage: Some(UsageError::Arguments(UsageArguments {
            argument: Some("--source".into()),
            message: Some(ErrorMessage::GeneSourceSection),
            valid_values: None,
            next: vec![next],
        })),
        ..super::ParseInvalid::default()
    })
}

/// Refuse a call whose section word is wrong with the corrected call, when one checks.
pub(super) fn fix(verb: &str, entity: &str, value: &Value) -> Option<super::ParseInvalid> {
    let schema = super::validation::schema(verb, entity)?;
    let property = schema.get("properties")?.get("section")?;
    let words = super::validation::accepted(&schema, property)?;
    let valid = |word: &str| words.iter().any(|known| known.as_str() == word);
    let (word, mut candidate) = wrong_word(value, property, &valid)?;
    replace(verb, entity, &schema, &word, candidate.as_object_mut()?)?;
    refusal(
        (verb, entity),
        &schema,
        &candidate,
        ErrorMessage::ArgumentValue,
    )
}

/// Refuse a label read that names a label heading as a second section.
pub(super) fn label(verb: &str, entity: &str, value: &Value) -> Option<super::ParseInvalid> {
    let schema = super::validation::schema(verb, entity)?;
    let candidate = label_word(&schema, value)?;
    refusal(
        (verb, entity),
        &schema,
        &candidate,
        ErrorMessage::ArgumentValue,
    )
}

/// The section refusal whose next call is the checked candidate.
fn refusal(
    path: (&str, &str),
    schema: &Value,
    candidate: &Value,
    message: ErrorMessage,
) -> Option<super::ParseInvalid> {
    let property = schema.get("properties")?.get("section")?;
    let next = vec![super::positional::complete(path, schema, candidate)?];
    let argument = if property.get("x-positional").is_some() {
        "section"
    } else {
        "--section"
    };
    Some(super::ParseInvalid {
        argument: None,
        usage: Some(UsageError::Arguments(UsageArguments {
            argument: Some(argument.into()),
            message: Some(message),
            valid_values: super::validation::drug_source_sections(
                path.0, path.1, "section", candidate,
            )
            .or_else(|| super::validation::accepted(schema, property)),
            next,
        })),
        prefer_argument_error: true,
        dropped: false,
    })
}

/// A label read with a second section that names a label heading, as in
/// `label --section indications`: that heading is the label section.
fn label_word(schema: &Value, value: &Value) -> Option<Value> {
    schema.pointer("/properties/label_section")?;
    if value.get("label_section").is_some() {
        return None;
    }
    let mut candidate = value.clone();
    let fields = candidate.as_object_mut()?;
    let trailing = schema.pointer("/properties/section/x-trailing-section") == Some(&json!(true));
    let has_label = fields
        .get("section")
        .and_then(Value::as_array)
        .is_some_and(|items| items.contains(&json!("label")));
    if !has_label {
        if !trailing {
            return None;
        }
        let trailing_label = fields
            .get("input")
            .and_then(Value::as_array)
            .filter(|input| input.len() >= 2)
            .and_then(|input| {
                input
                    .last()
                    .and_then(Value::as_str)
                    .filter(|word| word.eq_ignore_ascii_case("label"))
            })
            .is_some();
        if !trailing_label {
            return None;
        }
        fields.get_mut("input")?.as_array_mut()?.pop();
        fields
            .get_mut("section")?
            .as_array_mut()?
            .insert(0, json!("label"));
    }
    let items = fields.get_mut("section")?.as_array_mut()?;
    let index = items.iter().position(|item| {
        item.as_str()
            .is_some_and(|word| word != "label" && heading(word).is_some())
    })?;
    let word = items.remove(index);
    let heading = heading(word.as_str()?)?;
    fields.insert("label_section".into(), json!(heading));
    Some(candidate)
}

/// The first section word the command does not have, and the call without it. A command
/// whose trailing words are sections reads an unknown one as a record ID, so its last
/// record word is the candidate there.
fn wrong_word(
    value: &Value,
    property: &Value,
    valid: &dyn Fn(&str) -> bool,
) -> Option<(String, Value)> {
    let mut candidate = value.clone();
    let fields = candidate.as_object_mut()?;
    let wrong = match fields.get("section") {
        Some(Value::String(word)) if !valid(word) => Some(None),
        Some(Value::Array(items)) => items
            .iter()
            .position(|item| item.as_str().is_some_and(|word| !valid(word)))
            .map(Some),
        _ => None,
    };
    let word = match wrong {
        Some(None) => fields.remove("section")?,
        Some(Some(index)) => {
            let items = fields.get_mut("section")?.as_array_mut()?;
            let word = items.remove(index);
            if items.is_empty() {
                fields.remove("section");
            }
            word
        }
        None if property.get("x-trailing-section") == Some(&json!(true)) => {
            let input = fields.get_mut("input")?.as_array_mut()?;
            if input.len() < 2 {
                return None;
            }
            input.pop()?
        }
        None => return None,
    };
    Some((word.as_str()?.to_owned(), candidate))
}

/// Edit the call so it asks for what the wrong word meant.
fn replace(
    verb: &str,
    entity: &str,
    schema: &Value,
    word: &str,
    fields: &mut Map<String, Value>,
) -> Option<()> {
    let lower = word.to_ascii_lowercase();
    if let Some((_, _, section)) = SYNONYMS
        .iter()
        .find(|(owner, synonym, _)| *owner == entity && *synonym == lower)
    {
        return add(fields, schema, section);
    }
    if let Ok(source) = lower.parse::<Source>() {
        return by_source(verb, entity, schema, fields, source);
    }
    let heading = heading(&lower)?;
    schema.pointer("/properties/label_section")?;
    add(fields, schema, "label")?;
    fields.insert("label_section".into(), json!(heading));
    Some(())
}

/// A source named as a section: the sections it publishes here, else the source selector,
/// else the record card that source already fills.
fn by_source(
    verb: &str,
    entity: &str,
    schema: &Value,
    fields: &mut Map<String, Value>,
    source: Source,
) -> Option<()> {
    let property = schema.pointer("/properties/section")?;
    let published = super::validation::accepted(schema, property)?
        .iter()
        .map(|word| word.as_str().to_owned())
        // all and drug markets read every source, so neither is the one a source publishes.
        .filter(|word| word != "all" && !(entity == "drug" && word == "markets"))
        .find(|word| {
            biomcp_types::command_section_sources(verb, entity, word, &[source])
                .is_some_and(|sources| sources.contains(&source))
        });
    if let Some(section) = published {
        return add(fields, schema, &section);
    }
    let name = source.to_string();
    if let Some(selector) = schema.pointer("/properties/source")
        && super::validation::accepted(schema, selector)
            .is_some_and(|values| values.iter().any(|value| value.as_str() == name))
    {
        let value = if super::property_type(selector) == Some("array") {
            json!([name])
        } else {
            json!(name)
        };
        fields.insert("source".into(), value);
        return Some(());
    }
    crate::help::coverage::command_sources(verb, entity, schema)
        .contains(&name)
        .then_some(())
}

/// Add one section word, keeping any the call already named.
fn add(fields: &mut Map<String, Value>, schema: &Value, section: &str) -> Option<()> {
    let property = schema.pointer("/properties/section")?;
    if super::property_type(property) == Some("array") {
        let items = fields
            .entry("section")
            .or_insert_with(|| json!([]))
            .as_array_mut()?;
        if !items.contains(&json!(section)) {
            items.push(json!(section));
        }
    } else {
        fields.insert("section".into(), json!(section));
    }
    Some(())
}

/// The one label heading a word names exactly, by field or printed-label name, or begins.
fn heading(word: &str) -> Option<&'static str> {
    let headings = biomcp_types::OPENFDA_LABEL_HEADINGS;
    if let Some(exact) = biomcp_types::openfda_label_field(word) {
        return Some(exact);
    }
    let prefix = format!("{word}_");
    let mut matches = headings
        .iter()
        .filter(|heading| heading.starts_with(&prefix) && !heading.ends_with("_table"));
    let first = matches.next()?;
    matches.next().is_none().then_some(*first)
}

/// A pathway accepts one section selector; the existing all section reads both relations.
pub(super) fn pathway_multiple(
    root: &Command,
    command: &Command,
    args: &[OsString],
) -> Option<super::ParseInvalid> {
    let (mut kept, words) = super::positional::split(root, command, "get", "pathway", args)?;
    let [id, first, second] = words.as_slice() else {
        return None;
    };
    if !matches!(
        id.parse::<biodata::PathwayId>().ok()?,
        biodata::PathwayId::Reactome(_)
    ) || !((first.eq_ignore_ascii_case("genes") && second.eq_ignore_ascii_case("events"))
        || (first.eq_ignore_ascii_case("events") && second.eq_ignore_ascii_case("genes")))
    {
        return None;
    }
    kept.extend([id.as_str().into(), "all".into()]);
    let schema = super::validation::schema("get", "pathway")?;
    let matches = root
        .clone()
        .try_get_matches_from(std::iter::once(OsString::from("biomcp")).chain(kept))
        .ok()?;
    let matches = matches
        .subcommand_matches("get")?
        .subcommand_matches("pathway")?;
    let mut candidate = super::request_arguments("get", "pathway", matches).ok()?;
    let fields = candidate.as_object_mut()?;
    fields.remove("section_offset");
    fields.remove("pool");
    refusal(
        ("get", "pathway"),
        &schema,
        &candidate,
        ErrorMessage::PathwayMultipleSections,
    )
}

/// A section word typed after a record word that took the section's place, as in
/// `get pgx G6PD recommendations`: the record word moves to the command's record option.
pub(super) fn misplaced(
    path: (&str, &str),
    schema: &Value,
    value: &Value,
    word: &str,
) -> Option<Step> {
    let property = schema.pointer("/properties/section")?;
    let words = super::validation::accepted(schema, property)?;
    let known = |word: &str| words.iter().any(|known| known.as_str() == word);
    let current = value.get("section")?.as_str()?;
    if !known(word) || known(current) {
        return None;
    }
    let record = ["gene", "input", "id"].into_iter().find(|name| {
        value.get(*name).is_none()
            && schema
                .pointer(&format!("/properties/{name}"))
                .is_some_and(|property| property.get("x-positional").is_none())
    })?;
    let mut candidate = value.clone();
    let fields = candidate.as_object_mut()?;
    fields.insert("section".into(), json!(word));
    fields.insert(record.into(), json!(current));
    super::positional::complete(path, schema, &candidate)
}
