//! Turn a fixed message's directions into calls under the same policy as ordinary next steps.
use super::{Catalog, catalog::front_map::placement, guidance, summary};
use biomcp_types::{ErrorMessage, PgxCard, ResponseBody};
use serde_json::{Value, json};
use std::ffi::OsString;

pub(in crate::mcp) fn message(value: &mut Value) -> Option<ErrorMessage> {
    let text = value.pointer_mut("/error/message")?;
    let fixed = serde_json::from_value::<ErrorMessage>(text.clone()).ok()?;
    *text = Value::String(guidance::render(fixed, placement));
    Some(fixed)
}

pub(super) fn pair_hint() -> String {
    guidance::render(ErrorMessage::PgxText, placement)
}

pub(super) fn project(
    root: &crate::grammar::Root,
    value: &mut Value,
    args: &[OsString],
    tools: &Catalog,
) {
    let card = value.get("schema").and_then(Value::as_str) == Some(PgxCard::SCHEMA);
    let call = if card {
        value
            .pointer("/result/header/gene")
            .and_then(Value::as_str)
            .and_then(|gene| pairs(root, tools, "gene", gene))
    } else if let Some(fixed) = message(value) {
        correction(root, tools, args, fixed)
    } else {
        None
    };
    let Some(mut call) = call else { return };
    let Some(fields) = call.as_object_mut() else {
        return;
    };
    fields
        .entry("kind")
        .or_insert_with(|| json!(if card { "pivot" } else { "configure" }));
    if card {
        fields.insert("description".into(), json!(pair_hint()));
    }
    if let Some(reply) = value.as_object_mut()
        && let Some(next) = reply
            .entry("next")
            .or_insert_with(|| json!([]))
            .as_array_mut()
    {
        next.retain(|old| {
            old.get("name") != call.get("name") || old.get("arguments") != call.get("arguments")
        });
        next.insert(0, call);
    }
}

fn pairs(
    root: &crate::grammar::Root,
    tools: &Catalog,
    selector: &str,
    value: &str,
) -> Option<Value> {
    let words = [
        "search",
        "pgx",
        "--source=cpic",
        &format!("--{selector}={value}"),
    ];
    summary::translate(root, &words.map(Value::from), tools)
}

fn correction(
    root: &crate::grammar::Root,
    tools: &Catalog,
    args: &[OsString],
    fixed: ErrorMessage,
) -> Option<Value> {
    use ErrorMessage as M;
    match fixed {
        M::PgxText | M::PgxDrugId | M::PgxPhenotype | M::PgxInteractions => {
            let matches = clap::Command::clone(root)
                .try_get_matches_from(
                    std::iter::once(OsString::from("biomcp")).chain(args.iter().cloned()),
                )
                .ok()?;
            let (verb, command) = matches.subcommand()?;
            let pgx = command.subcommand_matches("pgx")?;
            let fields = crate::grammar::request_arguments(verb, "pgx", pgx).ok()?;
            if !fields.get("source")?.as_str()?.eq_ignore_ascii_case("cpic") {
                return None;
            }
            let selector = if fields.get("gene").is_some() {
                "gene"
            } else {
                "drug"
            };
            pairs(root, tools, selector, fields.get(selector)?.as_str()?)
        }
        M::SavedRecordUnknown | M::SavedNoteUnknown | M::McpSaved => {
            let call = json!({"name":super::saved::NAME,"arguments":{"action":"show","show":{}}});
            super::followups::allowed(&call, &tools.tools).then_some(call)
        }
        M::SchemaUsage => {
            let call = json!({"name":"biomcp","arguments":{"args":["schema"]}});
            super::followups::allowed(&call, &tools.tools).then_some(call)
        }
        // The VAERS get message gives an example vaccine, not the caller's selector.
        M::VaersGet => None,
        _ => concrete(root, tools, fixed.as_str()),
    }
}

/// Only complete literal suggestions qualify. Placeholders and prose never become arguments.
fn concrete(root: &crate::grammar::Root, tools: &Catalog, text: &str) -> Option<Value> {
    for clause in text.split("; ") {
        let Some((_, example)) = clause
            .split_once("use: ")
            .or_else(|| clause.split_once("use "))
            .or_else(|| clause.split_once("Use "))
        else {
            continue;
        };
        let example = example
            .split(" to ")
            .next()?
            .split(", then ")
            .next()?
            .trim_end_matches('.');
        if example.contains(['<', '[']) {
            continue;
        }
        let example = example.strip_prefix("biomcp ").unwrap_or(example);
        let Some((verb, rest)) = example.split_once(' ') else {
            continue;
        };
        let entity = rest.split_whitespace().next()?;
        if !matches!(verb, "help" | "sync")
            && !biomcp_types::COMMANDS
                .iter()
                .any(|row| (row.verb, row.entity) == (verb, entity))
        {
            continue;
        }
        if example
            .split_whitespace()
            .any(|word| matches!(word, "ID" | "TEXT" | "NAME"))
        {
            continue;
        }
        let words = example
            .split_whitespace()
            .map(Value::from)
            .collect::<Vec<_>>();
        if example.starts_with("sync ") {
            return super::followups::sync(root, &words, tools);
        }
        if let Some(call) = summary::translate(root, &words, tools) {
            return Some(call);
        }
    }
    None
}
