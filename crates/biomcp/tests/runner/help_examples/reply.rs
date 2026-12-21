//! One example's run and what its reply says about its sources.
use crate::runner::{launch, saved_terms};
use serde_json::Value;

pub(super) enum Failure {
    /// Replaying or recording, every failed source's terms keep its replies out of the
    /// repository (`saved_terms`), so the example runs only live.
    Unsaved(String),
    /// A source request had no saved reply.
    Missing(Value),
    /// Every failing source refused for want of a key, a keyless rate limit or time: the reason,
    /// and the failed sources with their reasons.
    NotRun(String, String),
    /// Any other failure, with the reply when there was one.
    Other(String, Value),
}

pub(super) fn run(
    env: &launch::Environment,
    args: &[String],
    globals: &[String],
) -> Result<Value, Failure> {
    // Global options go before the command words.
    let full: Vec<String> = globals.iter().chain(args).cloned().collect();
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &full)
        .output()
        .map_err(|error| Failure::Other(error.to_string(), Value::Null))?;
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    // `schema` and `health` take no global options and reach no source, so they run bare.
    if !globals.is_empty()
        && !output.status.success()
        && reply.get("status").and_then(Value::as_str) == Some("usage")
    {
        return run(env, args, &[]);
    }
    let failed = failed_names(&reply);
    if !globals.is_empty()
        && !failed.is_empty()
        && failed
            .iter()
            .all(|source| saved_terms::synthetic_source(source))
    {
        return Err(Failure::Unsaved(failed.join(", ")));
    }
    let mut reasons = Vec::new();
    collect_reasons(&reply, &mut reasons);
    // Replaying, a source with no saved reply says so, or reports itself offline.
    let replaying = globals.first().is_some_and(|flag| flag == "--replay");
    if reasons
        .iter()
        .any(|reason| reason == "replay-miss" || (replaying && reason == "offline"))
    {
        return Err(Failure::Missing(reply));
    }
    if !output.status.success() {
        if let Some(reason) = refusal(&reasons) {
            let sources = failed_sources(&reply).unwrap_or_else(|| reason.clone());
            return Err(Failure::NotRun(reason, sources));
        }
        if let Some(sources) = failed_sources(&reply) {
            return Err(Failure::Other(
                format!("{}: {sources}", output.status),
                reply,
            ));
        }
        return Err(Failure::Other(
            format!(
                "{}: {}{}",
                output.status,
                String::from_utf8_lossy(&output.stdout)
                    .chars()
                    .take(600)
                    .collect::<String>(),
                String::from_utf8_lossy(&output.stderr)
            ),
            reply,
        ));
    }
    Ok(reply)
}

/// The failed sources of an example that failed only because sources with sync bundles were
/// unavailable or unsaved: a recorded or replayed read does not download a missing bundle.
pub(super) fn unsynced(outcome: &Result<Value, Failure>) -> Option<Vec<String>> {
    let (Err(Failure::Other(_, reply)) | Err(Failure::Missing(reply))) = outcome else {
        return None;
    };
    let rows: Vec<&Value> = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("failed"))
        .collect();
    let bundled = rows.iter().all(|row| {
        let reason = row
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source = row
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or_default();
        ["unavailable", "replay-miss", "offline"].contains(&reason) && !bundles(source).is_empty()
    });
    (!rows.is_empty() && bundled).then(|| failed_names(reply))
}

/// The published sync bundles of a source: its own name, or its name and a suffix.
pub(super) fn bundles(source: &str) -> Vec<String> {
    let catalog = std::fs::read(launch::checkout().join("../../site/src/data/help.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .unwrap_or(Value::Null);
    catalog
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|command| command.get("command") == Some(&serde_json::json!(["sync"])))
        .filter_map(|command| command.pointer("/arguments/0/choices")?.as_array().cloned())
        .flatten()
        .filter_map(|choice| choice.as_str().map(str::to_owned))
        .filter(|bundle| {
            bundle == source
                || bundle
                    .strip_prefix(source)
                    .is_some_and(|rest| rest.starts_with('-'))
        })
        .collect()
}

/// The names of the sources a reply says failed.
fn failed_names(reply: &Value) -> Vec<String> {
    reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("failed"))
        .filter_map(|row| row.get("source").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

/// The sources a reply says failed, with their reasons, so a live failure names its source.
fn failed_sources(reply: &Value) -> Option<String> {
    let failed: Vec<String> = reply
        .get("sources")?
        .as_array()?
        .iter()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("failed"))
        .map(|row| {
            let field = |name| row.get(name).and_then(Value::as_str).unwrap_or("unknown");
            format!("{}: {}", field("source"), field("reason"))
        })
        .collect();
    (!failed.is_empty()).then(|| failed.join(", "))
}

/// The one reason every failing source gave, when it is a missing key, a keyless rate limit or
/// a publisher that did not answer in time: conditions of the gate run, not of the example.
fn refusal(reasons: &[String]) -> Option<String> {
    let first = reasons.first()?.clone();
    (["no-key", "rate-limited", "deadline-exceeded"].contains(&first.as_str())
        && reasons.iter().all(|reason| *reason == first))
    .then_some(first)
}

fn collect_reasons(value: &Value, reasons: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reason)) = map.get("reason") {
                reasons.push(reason.clone());
            }
            map.values()
                .for_each(|value| collect_reasons(value, reasons));
        }
        Value::Array(items) => items
            .iter()
            .for_each(|value| collect_reasons(value, reasons)),
        _ => {}
    }
}
