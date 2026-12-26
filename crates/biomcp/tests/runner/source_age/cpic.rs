//! An empty CPIC reply from a saved copy that could not be refreshed is not a miss (1677).
use super::names::{expire, unreachable, unread};
use crate::runner::{launch::Environment, response_cases::copy_capture, trial_get::command};
use serde_json::{Value, json};

pub(super) fn trials() -> [libtest_mimic::Trial; 2] {
    [
        crate::runner::transcript::trial("source-data-age/stale-cpic-approved-symbol", || {
            approved_symbol().map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/stale-cpic-brand", || {
            brand().map_err(Into::into)
        }),
    ]
}

/// Ask once with CPIC current, then again with CPIC's saved copies expired and the replies whose
/// URL holds `typed` failing; the other replies still answer.
fn refreshed(capture: &str, args: &[&str], typed: &str) -> Result<(Value, Value), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let current = env.root().join("current");
    let down = env.root().join("down");
    copy_capture(capture, &current, |_, _| {}).map_err(|e| e.to_string())?;
    copy_capture(capture, &down, |source, record| {
        let url = record.get("url").and_then(Value::as_str);
        if source == "cpic" && url.is_some_and(|url| url.contains(typed)) {
            unreachable(record);
        }
    })
    .map_err(|e| e.to_string())?;
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let today = command(&env, &args, &env.globals(Some(&current), false), 0)?;
    expire(env.root(), "cpic")?;
    let later = command(&env, &args, &env.globals(Some(&down), false), 0)?;
    unread(&later, "cpic", "fresh")?;
    if today.get("status") != Some(&json!("complete"))
        || later.get("status") != Some(&json!("partial"))
    {
        return Err(format!("{args:?}: current {today}; later {later}"));
    }
    Ok((today, later))
}

/// The gene stays open under its approved symbol: no older symbol's record stands in for it, and
/// nothing says that CPIC has no record.
fn approved_symbol() -> Result<(), String> {
    let capture = "same-question/pgx-gene-alias";
    let card = ["get", "pgx", "--gene", "GBA1", "--source", "cpic"];
    let (today, later) = refreshed(capture, &card, "GBA1")?;
    let text = later.to_string();
    if today.pointer("/result/identity/symbol") != Some(&json!("GBA"))
        || later.get("result").is_some_and(|result| !result.is_null())
        || later.pointer("/query/gene") != Some(&json!("GBA1"))
        || text.contains("has no gene record")
        || text.contains("lists nothing")
        || !text.contains("whether CPIC has a gene record for GBA1 is open")
    {
        return Err(format!("card from a saved copy: {later}"));
    }
    let pairs = ["search", "pgx", "--gene", "GBA1", "--source", "cpic"];
    let (today, later) = refreshed(capture, &pairs, "GBA1")?;
    if today.pointer("/result/page/total") != Some(&json!(1))
        || later.pointer("/query/gene") != Some(&json!("GBA1"))
        || later.pointer("/result/page/total") != Some(&json!(0))
        || later.to_string().contains("lists nothing")
    {
        return Err(format!("pairs from a saved copy: {later}"));
    }
    Ok(())
}

/// A brand still finds its drug's pairs, and the reply keeps that CPIC was not current.
fn brand() -> Result<(), String> {
    let args = ["search", "pgx", "--drug", "Coumadin", "--source", "cpic"];
    let (today, later) = refreshed(
        "same-question/pgx-brand-names",
        &args,
        "/pair_view?select=%2A&drugname=imatch.%5ECoumadin",
    )?;
    if today.pointer("/result/items") != later.pointer("/result/items")
        || later.pointer("/result/page/total") != Some(&json!(7))
        || later.to_string().contains("CPIC lists no pair under")
    {
        return Err(format!("brand from a saved copy: {later}"));
    }
    Ok(())
}
