//! Exact registry protocol integrity through real CLI/MCP and immutable page walks.
#![expect(
    clippy::indexing_slicing,
    reason = "Captured source fixtures and checked envelopes fail directly on shape drift"
)]
use super::{launch::Environment, response_cases::copy_capture};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;
type Check = Result<(), Box<dyn std::error::Error>>;

pub(super) fn trials() -> Vec<Trial> {
    // The test rejoins runtime Unicode/whitespace fragments and mutates bound snapshot inputs after recording access ends.
    vec![
        transcript_trial(crate::runner::pool_contract::TRIAL.0, || {
            continuations().map_err(|e| e.to_string().into())
        }),
        transcript_trial("trial-get/local-error-keeps-batch-retry", || {
            local_error_retry().map_err(|e| e.to_string().into())
        }),
    ]
}
/// A batch read again over unreadable cache rows: each trial fails with a local error that
/// carries no source reason. Returns the replay globals and the CLI reply.
pub(super) fn local_error_batch(
    env: &Environment,
) -> Result<(Vec<String>, Value), Box<dyn std::error::Error>> {
    let replay = super::launch::fixtures().join("replies/trial/get/NCT02296125");
    let globals = env.globals(Some(&replay), false);
    let args = ["get", "trial", "NCT02296125", "NCT01811710"].map(str::to_owned);
    command(env, &args, &globals, 0)?;
    let db = rusqlite::Connection::open(env.root().join("case-cache/replay.sqlite"))?;
    db.execute("UPDATE reply SET fresh_until = 'invalid'", [])?;
    drop(db);
    let cli = command(env, &args, &globals, 5)?;
    Ok((globals, cli))
}
fn local_error_retry() -> Check {
    let env = Environment::new()?;
    let (_, cli) = local_error_batch(&env)?;
    let retry = cli["next"].as_array().and_then(|steps| {
        steps
            .iter()
            .find(|step| step["kind"] == json!("fresh"))
            .and_then(|step| step["args"].as_array())
    });
    let retries = |word: &str| retry.is_some_and(|args| args.contains(&json!(word)));
    if cli["local_error"] != json!("database") || !retries("NCT02296125") || !retries("--fresh") {
        return Err(format!("a local error lost the batch retry: {cli}").into());
    }
    Ok(())
}
pub(super) fn original(id: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let directory = super::launch::fixtures()
        .join("replies/trial/get")
        .join(id)
        .join("ctgov");
    for file in fs::read_dir(directory)? {
        let record: Value = serde_json::from_slice(&fs::read(file?.path())?)?;
        if record["url"].as_str().is_some_and(|url| url.ends_with(id)) {
            return Ok(record["exchanges"][0]["body"]["value"]["protocolSection"].clone());
        }
    }
    Err("detail recording missing".into())
}
pub(super) fn command(
    env: &Environment,
    args: &[String],
    globals: &[String],
    exit: i32,
) -> Result<Value, String> {
    let mut all = args.to_vec();
    all.extend_from_slice(globals);
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &all)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.code() != Some(exit) || output.stderr.is_empty() != (exit == 0) {
        return Err(format!(
            "trial command exit {:?}, expected {exit}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let value: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    super::schema::Registry::embedded()?.validate(&value, args, exit == 0)?;
    Ok(value)
}

fn continuations() -> Check {
    let env = Environment::new()?;
    let replay = env.root().join("recordings");
    let original = format!(" \n{} Ω\n", "x  \n".repeat(3500));
    copy_capture("trial/get/NCT02296125", &replay, |_, record| {
        if let Some(timestamp) = record.pointer_mut("/exchanges/0/body/value/dataTimestamp") {
            *timestamp = json!("2024-02-30T10:00:00");
        }
        if record["url"]
            .as_str()
            .is_some_and(|u| u.ends_with("NCT02296125"))
        {
            let e = &mut record["exchanges"][0]["body"]["value"]["protocolSection"]["eligibilityModule"];
            e["eligibilityCriteria"] = json!(original);
            e.as_object_mut().map(|e| e.remove("maximumAge"));
        }
    })?;
    let args = ["get", "trial", "NCT02296125", "eligibility"].map(str::to_owned);
    let globals = env.globals(Some(&replay), false);
    let first = command(&env, &args, &globals, 0)?;
    processing_problem(&first)?;
    if first.pointer("/result/items/0/sections/eligibility/data/maximum_age/state")
        != Some(&json!("no_limit"))
    {
        return Err("missing maximum age invented a number".into());
    }
    let mut next = super::action(&first, "page")?;
    let mut joined = first
        .pointer("/result/items/0/sections/eligibility/data/criteria")
        .and_then(Value::as_str)
        .ok_or("missing text")?
        .to_owned();
    // No recording is available to continuations: only the admitted immutable snapshot can answer.
    let offline = env.globals(None, true);
    for _ in 0..10 {
        let out = command(&env, &next, &offline, 0)?;
        processing_problem(&out)?;
        let data = &out["result"]["items"][0]["sections"]["eligibility"]["data"];
        if data["offset"] != json!(joined.chars().count()) {
            return Err("whitespace fragment offset changed".into());
        }
        joined.push_str(data["criteria"].as_str().ok_or("fragment missing")?);
        match super::action(&out, "page") {
            Ok(args) => next = args,
            Err(_) => break,
        }
    }
    if joined != original {
        return Err("continuation changed source Unicode or whitespace".into());
    }
    let mut disabled = next.clone();
    disabled.extend(["--disable-sources".into(), "ctgov".into()]);
    let out = command(&env, &disabled, &offline, 4)?;
    if out["sources"][0]["reason"] != "disabled" || out.pointer("/result/items/0/card").is_some() {
        return Err("disabled source restored a stored protocol".into());
    }
    altered_pool(&env, &next, &offline)?;
    split_walk()
}
/// A split text's pages rebuild the original from preamble plus lists (1044).
fn split_walk() -> Check {
    let env = Environment::new()?;
    let replay = env.root().join("recordings");
    let item = |kind: &str, i: usize| format!("* {kind} item {i} {}", "y".repeat(80));
    let mut inclusion: Vec<String> = (0..70).map(|i| item("inclusion", i)).collect();
    inclusion[0] = "First item\n  * Nested item".to_owned();
    let mut exclusion: Vec<String> = (0..70).map(|i| item("exclusion", i)).collect();
    exclusion[0] = "First exclusion*".to_owned();
    let rebuild = |preamble: &str, inclusion: &[String], exclusion: &[String]| {
        format!(
            "{preamble}\n\nInclusion Criteria:\n\n{}\n\nExclusion Criteria:\n\n{}",
            inclusion.join("\n"),
            exclusion.join("\n")
        )
    };
    let original = rebuild("Read the protocol.", &inclusion, &exclusion)
        .replacen("Inclusion Criteria:\n\n", "Inclusion Criteria: ", 1)
        .replacen("Exclusion Criteria:\n\n", "Exclusion Criteria: ", 1);
    copy_capture("trial/get/NCT02296125", &replay, |_, record| {
        if record["url"]
            .as_str()
            .is_some_and(|u| u.ends_with("NCT02296125"))
        {
            record["exchanges"][0]["body"]["value"]["protocolSection"]["eligibilityModule"]["eligibilityCriteria"] =
                json!(original);
        }
    })?;
    let mut next: Vec<String> = ["get", "trial", "NCT02296125", "eligibility"]
        .map(str::to_owned)
        .into();
    let mut globals = env.globals(Some(&replay), false);
    let (mut preamble, mut walked_in, mut walked_ex) = (String::new(), Vec::new(), Vec::new());
    for page in 0.. {
        if page > 10 {
            return Err("split walk did not end".into());
        }
        let out = command(&env, &next, &globals, 0)?;
        let data = &out["result"]["items"][0]["sections"]["eligibility"]["data"];
        if data.get("criteria").is_some() || data.get("not_split").is_some() {
            return Err("split page repeated the text it replaces".into());
        }
        if page == 0 && data.get("exclusion").is_some() {
            return Err("first page sent an exclusion list before the exclusion heading".into());
        }
        if let Some(text) = data["preamble"].as_str() {
            preamble.push_str(text);
        }
        for (key, walked) in [("inclusion", &mut walked_in), ("exclusion", &mut walked_ex)] {
            for value in data[key].as_array().into_iter().flatten() {
                walked.push(value.as_str().ok_or("non-text item")?.to_owned());
            }
        }
        match super::action(&out, "page") {
            Ok(args) => next = args,
            Err(_) => break,
        }
        globals = env.globals(None, true);
    }
    if preamble != "Read the protocol." || walked_in != inclusion || walked_ex != exclusion {
        return Err("preamble plus lists did not preserve the registry text and items".into());
    }
    Ok(())
}
fn processing_problem(value: &Value) -> Check {
    let count = value
        .get("problems")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|problem| {
            problem.get("field") == Some(&json!("dataTimestamp"))
                && problem.get("code") == Some(&json!("value.unknown"))
        })
        .count();
    if count != 1 || value.pointer("/result/items/0/card/id/id") != Some(&json!("NCT02296125")) {
        return Err(
            "processing timestamp problem or valid study did not survive paging exactly once"
                .into(),
        );
    }
    Ok(())
}
fn altered_pool(env: &Environment, args: &[String], globals: &[String]) -> Check {
    for selector in ["NCT02578680", "offset", "pool"] {
        let mut changed = args.to_vec();
        if selector.starts_with("NCT") {
            changed[2] = selector.into();
        } else {
            let value = changed
                .iter()
                .position(|s| s == &format!("--{selector}"))
                .ok_or("missing continuation selector")?
                + 1;
            changed[value] = if selector == "offset" {
                "4294967295".into()
            } else {
                "0".repeat(32)
            };
        }
        let exit = if selector == "offset" { 2 } else { 3 };
        let out = command(env, &changed, globals, exit)?;
        if out["status"]
            != if selector == "offset" {
                "usage"
            } else {
                "expired"
            }
        {
            return Err("changed continuation was accepted".into());
        }
    }
    Ok(())
}
