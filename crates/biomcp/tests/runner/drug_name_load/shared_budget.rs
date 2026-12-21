//! Every read a name lookup makes shares one budget, and a record read that fails leaves the
//! names a guess (1420 review): both searches fall back to the phrase lookup's names and say
//! partial with the reason, where each read alone would have finished.
use super::super::{
    configuration::{cached, invoke},
    launch::Environment,
    response_cases::copy_capture,
};
use serde_json::{Value, json};

/// The lookup's whole budget: its record step gets three quarters, 1.5 seconds.
const LOOKUP_SECONDS: u64 = 2;
/// Each MyChem read takes 1.2 seconds, so the phrase read fits the record step's budget and
/// the record read after it does not.
const READ_MS: u64 = 1_200;

pub(super) fn trials() -> [libtest_mimic::Trial; 2] {
    [
        super::super::transcript::trial("drug-name-search/lookup-reads-share-one-budget", || {
            shared_budget().map_err(Into::into)
        }),
        super::super::transcript::trial("drug-name-search/failed-record-read-is-partial", || {
            failed_read().map_err(Into::into)
        }),
    ]
}

/// Search trials for the recorded name, with `change` applied to each MyChem reply.
fn search(lookup_seconds: Option<u64>, change: impl Fn(&str, &mut Value)) -> Result<Value, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    if let Some(seconds) = lookup_seconds {
        env.config(&json!({ "drug_name_lookup_seconds": seconds }))
            .map_err(|e| e.to_string())?;
    }
    let recordings = env.root().join("replay");
    copy_capture("search/drug-names", &recordings, |source, reply| {
        if source == "mychem" {
            let url = reply
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            change(&url, reply);
        }
    })
    .map_err(|e| e.to_string())?;
    let args = cached(
        &["search", "trial", "Common therapy"],
        &env.root().join("case"),
        Some(&recordings),
    );
    invoke(&env, args, 0)
}

/// A partial reply that says its names are a guess, and why.
fn guessed(reply: &Value, why: &str) -> Result<(), String> {
    if reply.get("status") != Some(&json!("partial")) || !reply.to_string().contains(why) {
        return Err(format!(
            "a lookup that did not settle its record was not partial for {why:?}: {reply}"
        ));
    }
    Ok(())
}

fn shared_budget() -> Result<(), String> {
    let slow = |_: &str, reply: &mut Value| {
        if let Some(exchanges) = reply.get_mut("exchanges").and_then(Value::as_array_mut) {
            for exchange in exchanges {
                exchange["delay_ms"] = json!(READ_MS);
            }
        }
    };
    guessed(
        &search(Some(LOOKUP_SECONDS), slow)?,
        "name lookup ran out of time",
    )
}

fn failed_read() -> Result<(), String> {
    let failed = |url: &str, reply: &mut Value| {
        if !url.contains("/v1/chem/") {
            return;
        }
        if let Some(exchanges) = reply.get_mut("exchanges").and_then(Value::as_array_mut) {
            for exchange in exchanges.iter_mut() {
                exchange["status"] = json!(500);
            }
            let first = exchanges.first().cloned();
            exchanges.extend(first.clone());
            exchanges.extend(first);
        }
    };
    guessed(&search(None, failed)?, "name lookup failed")
}
