//! Explain recognized selectors for records outside the public grammar.
use super::{ParseInvalid, validation};
use biomcp_types::{ErrorMessage, UsageArguments, UsageError};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use serde_json::Value;

pub(super) fn checked(verb: &str, entity: &str, fields: &Value) -> Option<ParseInvalid> {
    let value = |name: &str| fields.get(name).and_then(Value::as_str);
    let words = |name: &str| {
        fields
            .get(name)
            .into_iter()
            .flat_map(|value| {
                value
                    .as_array()
                    .map_or(std::slice::from_ref(value), Vec::as_slice)
            })
            .filter_map(Value::as_str)
    };
    let (argument, message) = match (verb, entity) {
        ("get", "variant") if words("section").any(snpedia) => {
            ("section", ErrorMessage::SnpediaNoRoute)
        }
        ("get", "pgx") if value("section").is_some_and(alleles) => {
            ("section", ErrorMessage::CpicAllelesNoRoute)
        }
        ("get", "pgx") if value("kind").is_some_and(variant) => {
            ("--kind", ErrorMessage::ClinpgxVariantKindNoRoute)
        }
        ("get", "disease") if value("id").is_some_and(mesh) => {
            ("id", ErrorMessage::MeshDiseaseNoRoute)
        }
        ("get", "disease")
            if value("source").is_some_and(|source| source.eq_ignore_ascii_case("seer"))
                && words("section").any(|section| section.eq_ignore_ascii_case("prevalence")) =>
        {
            ("section", ErrorMessage::SeerPrevalenceNoRoute)
        }
        ("get", "article") => words("input").find_map(article)?,
        _ => return None,
    };
    Some(refusal([verb, entity], argument, message))
}

pub(super) fn parser(path: &[&str], error: &clap::Error) -> Option<ParseInvalid> {
    if error.kind() != ErrorKind::InvalidValue {
        return None;
    }
    let ContextValue::String(word) = error.get(ContextKind::InvalidValue)? else {
        return None;
    };
    let (argument, message) = match path {
        ["get", "variant"] if snpedia(word) => ("section", ErrorMessage::SnpediaNoRoute),
        ["get", "pgx"] if alleles(word) => ("section", ErrorMessage::CpicAllelesNoRoute),
        ["get", "pgx"] if variant(word) => ("--kind", ErrorMessage::ClinpgxVariantKindNoRoute),
        ["get", "article"] => article(word)?,
        _ => return None,
    };
    Some(refusal(path.iter().copied(), argument, message))
}

fn refusal<'a>(
    path: impl IntoIterator<Item = &'a str>,
    argument: &str,
    message: ErrorMessage,
) -> ParseInvalid {
    ParseInvalid {
        usage: Some(UsageError::Arguments(UsageArguments {
            argument: Some(argument.into()),
            message: Some(message),
            next: vec![validation::help(path)],
            ..UsageArguments::default()
        })),
        prefer_argument_error: true,
        ..ParseInvalid::default()
    }
}

fn snpedia(word: &str) -> bool {
    word.eq_ignore_ascii_case("snpedia")
}

fn alleles(word: &str) -> bool {
    word.eq_ignore_ascii_case("alleles")
}

fn variant(word: &str) -> bool {
    word.eq_ignore_ascii_case("variant")
}

fn mesh(word: &str) -> bool {
    numbered_id(word, "MESH:D") || numbered_id(word, "MESH:C")
}

fn article(word: &str) -> Option<(&'static str, ErrorMessage)> {
    if prefix(word, "PAT:") || prefix(word, "ETH:") || prefix(word, "THES:") {
        Some(("input", ErrorMessage::EuropePmcNonArticleNoRoute))
    } else if numbered_id(word, "NBK") {
        Some(("input", ErrorMessage::BookshelfNoRoute))
    } else {
        None
    }
}

fn numbered_id(word: &str, namespace: &str) -> bool {
    prefix(word, namespace)
        && word.get(namespace.len()..).is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|digit| digit.is_ascii_digit())
        })
}

fn prefix(word: &str, prefix: &str) -> bool {
    word.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}
