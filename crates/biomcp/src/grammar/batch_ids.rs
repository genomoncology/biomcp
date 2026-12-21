//! Recognize comma lists without splitting identifiers that already contain a comma.
use biodata::{DrugId, NctId};
use biomcp_types::{
    ArticleInput, DrugSource, ErrorMessage, GeneInput, ProteinInput, UsageArguments, UsageError,
};
use serde::Deserialize;
use serde_json::Value;

const FORM: &str = "Separate IDs with spaces or commas.";

struct Ids {
    item: fn(&str) -> bool,
    allow_literal_comma: bool,
    help: Option<&'static str>,
}

fn batch(verb: &str, entity: &str) -> Option<Ids> {
    if verb != "get" {
        return None;
    }
    let (item, allow_literal_comma, help): (fn(&str) -> bool, bool, Option<&str>) = match entity {
        "trial" => (
            |word| word.parse::<NctId>().is_ok(),
            false,
            Some("1–20 NCT IDs. Space or comma."),
        ),
        "article" => (
            article,
            true,
            Some("PubMed, PMC, DOI or Europe PMC preprint IDs in order. Use spaces or commas."),
        ),
        "gene" => (
            gene,
            false,
            Some("Gene symbols or IDs in order. Use spaces or commas."),
        ),
        "protein" => (
            |word| {
                ProteinInput::deserialize(serde::de::value::StrDeserializer::<
                    serde::de::value::Error,
                >::new(word))
                .is_ok()
            },
            false,
            Some("Accessions or gene symbols in order. Spaces or commas."),
        ),
        "drug" => (drug, false, None),
        _ => return None,
    };
    Some(Ids {
        item,
        allow_literal_comma,
        help,
    })
}

fn article(word: &str) -> bool {
    word.parse::<ArticleInput>().is_ok()
}

fn gene(word: &str) -> bool {
    match word.parse::<GeneInput>() {
        Ok(GeneInput::Text(_)) => word.parse::<biodata::GeneSymbol>().is_ok(),
        Ok(GeneInput::HgncId(_) | GeneInput::EnsemblId(_) | GeneInput::EntrezId(_)) => true,
        Err(_) => false,
    }
}

fn drug(word: &str) -> bool {
    word.parse::<DrugId>().is_ok()
        || (super::words::plain(word) && word.starts_with(char::is_alphabetic))
}

/// Keep the legacy comma-separated SPL set ID syntax on `label --find` intact so existing
/// `DrugSections` label-find batch replies keep their exact shape.
fn legacy_label_find_batch(verb: &str, entity: &str, value: &Value) -> bool {
    if (verb, entity) != ("get", "drug") {
        return false;
    }
    let has_find = value
        .get("find")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    let label_only = value
        .get("section")
        .and_then(Value::as_array)
        .is_some_and(|sections| {
            sections.len() == 1
                && sections
                    .first()
                    .and_then(Value::as_str)
                    .is_some_and(|section| section.eq_ignore_ascii_case("label"))
        });
    if !has_find || !label_only {
        return false;
    }
    let Some([single]) = value
        .get("input")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
    else {
        return false;
    };
    let Some(word) = single.as_str().filter(|word| word.contains(',')) else {
        return false;
    };
    word.split(',').all(|part| {
        part.trim()
            .parse::<DrugId>()
            .is_ok_and(|id| DrugSource::OpenfdaLabel.accepts(&id))
    })
}

pub(crate) fn input_help(verb: &str, entity: &str) -> Option<&'static str> {
    batch(verb, entity).and_then(|ids| ids.help)
}

/// Split an argv word only when all its nonempty pieces are checked IDs. Free-text gene aliases
/// and valid comma-bearing article IDs keep their original spelling. Flag empty entries so the
/// caller can offer the cleaned-up input without running it.
pub(super) fn normalize(verb: &str, entity: &str, value: &Value) -> Option<(Value, bool)> {
    if legacy_label_find_batch(verb, entity, value) {
        return None;
    }
    let ids = batch(verb, entity)?;
    let input = value.get("input")?.as_array()?;
    let mut normalized: Option<Vec<Value>> = None;
    let mut empty = false;
    for (index, original) in input.iter().enumerate() {
        if let Some(word) = original.as_str()
            && word.contains(',')
            && !(ids.allow_literal_comma && (ids.item)(word))
        {
            let pieces = word.split(',').map(str::trim);
            if pieces
                .clone()
                .all(|part| part.is_empty() || (ids.item)(part))
            {
                let expanded =
                    normalized.get_or_insert_with(|| input.iter().take(index).cloned().collect());
                empty |= pieces.clone().any(str::is_empty);
                expanded.extend(pieces.filter(|part| !part.is_empty()).map(Value::from));
                continue;
            }
        }
        if let Some(expanded) = &mut normalized {
            expanded.push(original.clone());
        }
    }
    let expanded = normalized?;
    let mut value = value.clone();
    *value.get_mut("input")? = Value::Array(expanded);
    Some((value, empty))
}

pub(super) fn refusal(
    verb: &str,
    entity: &str,
    candidate: Result<biomcp_types::Request, biomcp_types::QueryInvalid>,
    fields: &[String],
) -> super::ParseInvalid {
    let next = candidate.ok().and_then(|request| {
        biomcp_query::Action::Run {
            request: request.clone(),
            fresh: false,
        }
        .prepare()
        .ok()?;
        let mut step = super::recovery::run(&request)?;
        crate::fields::carry_to_correction(&request, fields, &mut step);
        Some(step)
    });
    super::ParseInvalid {
        usage: Some(UsageError::Arguments(UsageArguments {
            argument: Some("input".into()),
            message: Some(ErrorMessage::ArgumentValue),
            valid_values: biodata::Text::new(FORM).ok().map(|text| vec![text].into()),
            next: vec![next.unwrap_or_else(|| super::validation::help([verb, entity]))],
        })),
        prefer_argument_error: true,
        ..super::ParseInvalid::default()
    }
}
