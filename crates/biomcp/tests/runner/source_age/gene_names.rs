//! An expired copy of UniProt's exact gene names that could not be refreshed can still show a
//! gene that carries a name, never that none does (1675).
use super::names::{expire, unreachable};
use crate::runner::{launch::Environment, response_cases::copy_capture, trial_get::command};
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    vec![
        crate::runner::transcript::trial("source-data-age/stale-gene-name-miss", || {
            miss().map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/stale-gene-name-hit", || {
            hit().map_err(Into::into)
        }),
    ]
}

/// cMYC opened MYC only because UniProt listed no gene by that name. Once that answer has
/// expired and UniProt is unreachable, no other spelling is tried.
fn miss() -> Result<(), String> {
    let (today, later) = stale("same-question/gene-spelling", "cMYC")?;
    let answer = "/result/items/0/answer";
    if today.pointer(&format!("{answer}/gene/symbol")) != Some(&json!("MYC")) {
        return Err(format!("cMYC with UniProt current: {today}"));
    }
    if later.pointer(&format!("{answer}/resolution")) != Some(&json!("not-found")) {
        return Err(format!("a stale miss must open no other spelling: {later}"));
    }
    partial(&later)
}

/// The expired answer that shows HER1 in EGFR's record still opens EGFR, and the reply says the
/// answer is stale.
fn hit() -> Result<(), String> {
    let (_, later) = stale("same-question/gene-uniprot-synonym", "HER1")?;
    if later.pointer("/result/items/0/answer/gene/symbol") != Some(&json!("EGFR")) {
        return Err(format!("a stale hit opens its gene: {later}"));
    }
    partial(&later)
}

/// The replies for a gene with UniProt current, then expired and unreachable.
fn stale(capture: &str, name: &str) -> Result<(Value, Value), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let (current, down) = (env.root().join("current"), env.root().join("down"));
    copy_capture(capture, &current, |_, _| {}).map_err(|e| e.to_string())?;
    copy_capture(capture, &down, |source, record| {
        if source == "uniprot" {
            unreachable(record);
        }
    })
    .map_err(|e| e.to_string())?;
    let args = ["get", "gene", name].map(str::to_owned);
    let today = command(&env, &args, &env.globals(Some(&current), false), 0)?;
    expire(env.root(), "uniprot")?;
    let later = command(&env, &args, &env.globals(Some(&down), false), 0)?;
    Ok((today, later))
}

fn partial(reply: &Value) -> Result<(), String> {
    if reply.get("status") != Some(&json!("partial"))
        || reply.pointer("/sources/1/source") != Some(&json!("uniprot"))
        || reply.pointer("/sources/1/state") != Some(&json!("stale"))
    {
        return Err(format!(
            "the reply must be partial and show UniProt stale: {reply}"
        ));
    }
    Ok(())
}
