//! HGNC's second read, which checks a gene's previous symbols, against live-mode timing and
//! failure (1677). A replay reads HGNC's file once per command, so it can't show either.
use super::{Check, invoke};
use crate::runner::{launch::Environment, network_stub::Stub};
use serde_json::{Value, json};
use std::{thread::sleep, time::Duration};

const BUDGET_SECONDS: u64 = 10;
/// CPIC answers twice at this pace, so less than 6 seconds are left for HGNC's second read.
const CPIC_SECONDS: Duration = Duration::from_secs(2);
/// Longer than what is left, and shorter than a new budget.
const RECHECK_SECONDS: Duration = Duration::from_secs(8);
const HGNC: &str = concat!(
    "hgnc_id\tsymbol\tname\tlocus_group\tlocus_type\tstatus\tprev_symbol\n",
    "HGNC:8312\tOR4H6P\tSynthetic OR4H6P\tpseudogene\tpseudogene\tApproved\tOR4H9P|OR4H10P\n",
);

/// The previous-symbol check takes what the command has left, never a budget of its own.
pub(super) fn one_deadline(command: &str) -> Check {
    let mut tables = 0;
    let stub = stub(
        move |request| {
            if is_table(request) {
                tables += 1;
                if tables > 1 {
                    sleep(RECHECK_SECONDS);
                }
                return HGNC.into();
            }
            sleep(CPIC_SECONDS);
            "[]".into()
        },
        |_| 200,
    )?;
    let env = environment(&stub)?;
    let args = [
        command, "pgx", "--gene", "OR4H6P", "--source", "cpic", "--fresh",
    ]
    .map(str::to_owned)
    .to_vec();
    let reply = invoke(&env, args.clone(), 0)?;
    let open = "HGNC could not be read to check the previous symbols of OR4H6P";
    if reply.get("status") != Some(&json!("partial"))
        || source(&reply, "hgnc", "state") != Some(&json!("failed"))
        || source(&reply, "hgnc", "reason") != Some(&json!("deadline-exceeded"))
        || source(&reply, "cpic", "state") != Some(&json!("ok"))
        || !reply.to_string().contains(open)
        || reply.pointer("/next/0/args") != Some(&json!(args))
    {
        return Err(format!("a second budget for HGNC: {reply}"));
    }
    Ok(())
}

/// ClinPGx keeps its classification: no annotation and an unread HGNC is a failed read.
pub(super) fn clinpgx_unread() -> Check {
    let mut tables = 0;
    let stub = stub(
        |request| {
            if is_table(request) {
                return HGNC.into();
            }
            json!({"status":"fail","data":{"errors":[{"message":"No results matching criteria."}]}})
                .to_string()
        },
        move |request| {
            if !is_table(request) {
                return 404;
            }
            tables += 1;
            if tables == 1 { 200 } else { 500 }
        },
    )?;
    let env = environment(&stub)?;
    let args = "get pgx annotations --gene OR4H6P --source clinpgx --fresh";
    let reply = invoke(&env, args.split(' ').map(str::to_owned).collect(), 4)?;
    if reply.get("status") != Some(&json!("failed"))
        || source(&reply, "hgnc", "state") != Some(&json!("failed"))
        || source(&reply, "clinpgx", "state") != Some(&json!("ok"))
    {
        return Err(format!("ClinPGx classification changed: {reply}"));
    }
    if stub.finish()?.len() < 3 {
        return Err("HGNC was not read again for the previous symbols".into());
    }
    Ok(())
}

fn is_table(request: &str) -> bool {
    request.contains("hgnc_complete_set.txt")
}

fn stub(
    mut reply: impl FnMut(&str) -> String + Send + 'static,
    status: impl FnMut(&str) -> u16 + Send + 'static,
) -> Result<Stub, String> {
    Stub::with_headers(
        &[
            "storage.googleapis.com",
            "api.cpicpgx.org",
            "api.clinpgx.org",
        ],
        |request| {
            if is_table(request) {
                "text/plain"
            } else {
                "application/json"
            }
        },
        move |request| Ok(reply(request)),
        |_, bytes| bytes,
        status,
        |request| {
            if is_table(request) {
                String::new()
            } else {
                "Content-Range: */0\r\n".into()
            }
        },
    )
}

fn environment(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let ca = env.root().join("ca.pem");
    stub.retain(env.shared_root());
    std::fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(
        &json!({"ca_bundle":ca,"proxy":format!("http://{}",stub.address),
        "command_timeout_seconds":BUDGET_SECONDS}),
    )
    .map_err(|e| e.to_string())?;
    Ok(env)
}

fn source<'a>(reply: &'a Value, name: &str, field: &str) -> Option<&'a Value> {
    reply
        .get("sources")?
        .as_array()?
        .iter()
        .find(|row| row.get("source") == Some(&json!(name)))?
        .get(field)
}
