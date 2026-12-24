//! Features diagnostic-cdx and disease-orphadata: a live first read fetches a missing small list,
//! or the pages for one disorder; an offline one never fetches.
mod ema;
mod gtr;
mod limits;
mod linked;
mod parity;
mod publisher;
mod sync_deadline;

use super::{configuration::invoke, launch::Environment, network_stub::Stub};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;

type Check = Result<(), String>;

// Use the export's exact title so these transport cases only call the GenCC fixture.
const GENCC_DISEASE_TITLE: &str = "Fixture alternative label";
const GENCC_VALIDITY: &[&str] = &[
    "get",
    "disease",
    GENCC_DISEASE_TITLE,
    "gene-validity",
    "--source",
    "gencc",
];

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = vec![
        super::transcript::trial("diagnostic-cdx/first-read-fetches-the-list", || {
            companion().map_err(Into::into)
        }),
        super::transcript::trial("diagnostic-cdx/over-limit-first-read-asks-for-sync", || {
            backoff().map_err(Into::into)
        }),
        super::transcript::trial("diagnostic-cdx/first-read-timeout-names-the-wait", || {
            timeout().map_err(Into::into)
        }),
        super::transcript::trial(
            "diagnostic-cdx/first-read-keeps-publisher-retry-after",
            || publisher_retry_after().map_err(Into::into),
        ),
        super::transcript::trial("diagnostic-cdx/offline-first-read-never-fetches", || {
            offline().map_err(Into::into)
        }),
        super::transcript::trial("disease-orphadata/first-read-reads-one-disorder", || {
            prevalence().map_err(Into::into)
        }),
    ];
    trials.extend(ema::trials());
    trials.extend(gtr::trials());
    trials.extend(limits::trials());
    trials.push(linked::trial());
    trials.push(linked::stored());
    trials.extend(parity::trials());
    trials.extend(publisher::trials());
    trials.extend(sync_deadline::trials());
    trials
}

/// The synthetic publisher bodies from one replay folder, by URL path.
fn bodies(capture: &str) -> Result<Vec<(String, String)>, String> {
    let folder = super::launch::fixtures().join("replies").join(capture);
    let mut found = Vec::new();
    for file in fs::read_dir(folder).map_err(|e| e.to_string())? {
        let path = file.map_err(|e| e.to_string())?.path();
        let record: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let url = record
            .get("url")
            .and_then(Value::as_str)
            .ok_or("capture URL")?;
        let body = record
            .pointer("/exchanges/0/body/value")
            .and_then(Value::as_str)
            .ok_or("capture body")?;
        let url = url::Url::parse(url).map_err(|error| error.to_string())?;
        found.push((url.path().to_owned(), body.to_owned()));
    }
    Ok(found)
}

/// A fresh home whose only route to the publisher is the synthetic stub.
fn live(host: &'static str, capture: &str, extra: Value) -> Result<(Environment, Stub), String> {
    let bodies = bodies(capture)?;
    let stub = Stub::for_sources(
        &[host],
        |r| {
            if r.contains(".xml") {
                "application/xml"
            } else {
                "text/html"
            }
        },
        move |r| {
            bodies
                .iter()
                .find(|(path, _)| r.contains(path.as_str()))
                .map(|(_, body)| body.clone())
                .ok_or_else(|| format!("unexpected request: {r}"))
        },
    )?;
    configured(stub, extra)
}

fn configured(stub: Stub, extra: Value) -> Result<(Environment, Stub), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    configure(&env, &stub, extra)?;
    Ok((env, stub))
}

fn configure(env: &Environment, stub: &Stub, extra: Value) -> Check {
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let mut config = json!({"proxy":format!("http://{}",stub.address),"ca_bundle":ca});
    if let (Some(config), Some(extra)) = (config.as_object_mut(), extra.as_object()) {
        config.extend(extra.clone());
    }
    env.config(&config).map_err(|e| e.to_string())
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|word| (*word).to_owned()).collect()
}

const COMPANION: &str = "diagnostic/fda-cdx-synthetic/fda-cdx";
/// A companion search that finds rows also asks HGNC for the biomarker's other names (1430);
/// these first-read checks reach only FDA, so HGNC is off.
fn fda_only(extra: Value) -> Value {
    let mut config = json!({"disable_sources": ["hgnc"]});
    if let (Some(config), Some(extra)) = (config.as_object_mut(), extra.as_object()) {
        config.extend(extra.clone());
    }
    config
}
const SEARCH: &[&str] = &[
    "search",
    "diagnostic",
    "--source",
    "fda-cdx",
    "--biomarker",
    "KRAS",
];

fn companion() -> Check {
    let (env, stub) = live("www.fda.gov", COMPANION, fda_only(json!({})))?;
    let reply = invoke(&env, words(SEARCH), 0)?;
    stub.finish()?;
    let answered = reply.get("status") == Some(&json!("complete"))
        && reply.pointer("/sources/0/state") == Some(&json!("ok"))
        && reply
            .pointer("/page/returned")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            > 0;
    if !answered {
        return Err(format!("first companion read: {reply}"));
    }
    Ok(())
}

/// Separate CLI readers share a failed first fetch and explicit sync can recover immediately.
fn backoff() -> Check {
    let (env, stub) = live(
        "www.fda.gov",
        COMPANION,
        fda_only(json!({"auto_sync_max_bytes":1000})),
    )?;
    let size = bodies(COMPANION)?
        .first()
        .ok_or("missing companion recording")?
        .1
        .len();
    let mut replies = Vec::new();
    for _ in 0..3 {
        replies.push(invoke(&env, words(SEARCH), 4)?);
    }
    invoke(&env, words(&["sync", "fda-cdx"]), 0)?;
    invoke(&env, words(SEARCH), 0)?;
    let requests = stub.finish()?;
    if requests.len() != 2 {
        return Err(format!(
            "expected one first fetch and one explicit sync, saw {} requests: {replies:?}",
            requests.len()
        ));
    }
    for reply in replies {
        check_failure(&reply, "size limit", &format!("{size} bytes"))?;
        if reply.pointer("/sources/0/state") != Some(&json!("failed"))
            || reply.pointer("/sources/0/reason") != Some(&json!("too-large"))
        {
            return Err(format!(
                "over-limit first fetch is not a size refusal: {reply}"
            ));
        }
    }
    Ok(())
}

fn check_failure(reply: &Value, cause: &str, size: &str) -> Check {
    let message = reply
        .pointer("/sources/0/notices/0/message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let delay = reply
        .pointer("/sources/0/notices/0/retry_after_seconds")
        .and_then(Value::as_u64);
    if !message.contains("fetch")
        || !message.contains(cause)
        || !message.contains(size)
        // A retry cannot pass the size limit, so only a timeout names a delay (1247).
        || (cause == "size limit") != delay.is_none()
        || delay == Some(0)
        || reply.pointer("/next/0/args") != Some(&json!(["sync", "fda-cdx"]))
    {
        return Err(format!("missing first-fetch guidance: {reply}"));
    }
    Ok(())
}

/// The publisher accepted the request but never sent headers, so its size is unknown.
fn timeout() -> Check {
    let stub = Stub::for_source_with_held_response("www.fda.gov", "text/html", |_| Ok(None))?;
    let (env, stub) = configured(stub, json!({"command_timeout_seconds":2}))?;
    let first = invoke(&env, words(SEARCH), 4)?;
    let again = invoke(&env, words(SEARCH), 4)?;
    let requests = stub.finish()?;
    if requests.len() != 1 {
        return Err(format!(
            "expected one timed-out request, got {}",
            requests.len()
        ));
    }
    for reply in [first, again] {
        check_failure(&reply, "ran out of time", "size: unknown")?;
    }
    Ok(())
}

fn publisher_retry_after() -> Check {
    let (env, stub) = configured(publisher::retry_peer("www.fda.gov")?, json!({}))?;
    let first = invoke(&env, words(SEARCH), 4)?;
    let again = invoke(&env, words(SEARCH), 4)?;
    let requests = stub.finish()?;
    if requests.len() != 1 {
        return Err(format!(
            "expected one rate-limited request, got {}",
            requests.len()
        ));
    }
    for reply in [first, again] {
        publisher::assert_backoff(&reply, 300)?;
        let context = reply
            .pointer("/sources/0/notices")
            .and_then(Value::as_array);
        let explains_failure = context
            .into_iter()
            .flatten()
            .filter_map(|notice| notice.get("message").and_then(Value::as_str))
            .any(|message| {
                message.contains("first fetch")
                    && message.contains("HTTP 429")
                    && message.contains("Size: unknown")
            });
        if !explains_failure {
            return Err(format!("missing first-fetch context: {reply}"));
        }
    }
    Ok(())
}

/// Offline, a first companion search asks for a sync and no request reaches the publisher.
fn offline() -> Check {
    let (env, stub) = live(
        "www.fda.gov",
        "diagnostic/fda-cdx-synthetic/fda-cdx",
        json!({}),
    )?;
    let search = words(&[
        "--offline",
        "search",
        "diagnostic",
        "--source",
        "fda-cdx",
        "--biomarker",
        "KRAS",
    ]);
    let reply = invoke(&env, search, 4)?;
    let requests = stub.finish()?;
    if reply.pointer("/sources/0/reason") != Some(&json!("offline"))
        || reply.pointer("/next/0/args") != Some(&json!(["sync", "fda-cdx"]))
        || !requests.is_empty()
    {
        return Err(format!(
            "offline first read fetched or answered: {reply}; {requests:?}"
        ));
    }
    Ok(())
}

const ESTIMATES: &str = "/rd-epidemiology/orphacodes/900001";
const HISTORY: &str = "/rd-natural_history/orphacodes/900001";

/// One disorder as Orphanet's API gives it, invented for this check.
fn disorder(facts: Value) -> String {
    let mut results = json!({
        "Date": "2026-12-14 08:15:36", "ORPHAcode": 900_001,
        "Preferred term": "Synthetic disorder", "Typology": "Disease"
    });
    if let (Some(results), Some(facts)) = (results.as_object_mut(), facts.as_object()) {
        results.extend(facts.clone());
    }
    json!({"data": {
        "__count": 1,
        "__licence": {
            "identifier": "CC-BY-4.0",
            "link": "https://creativecommons.org/licenses/by/4.0",
            "name": "Creative Commons Attribution 4.0 International"
        },
        "results": results
    }})
    .to_string()
}

/// With no stored copy, prevalence reads the two pages for the one disorder and never the whole
/// files, which are at another address this stub refuses (1665).
fn prevalence() -> Check {
    let stub = Stub::for_sources(
        &["api.orphadata.com"],
        |_| "application/json",
        |request| {
            if request.contains(ESTIMATES) {
                Ok(disorder(json!({"Prevalence": [
                    {"PrevalenceType": "Point prevalence", "PrevalenceClass": "1-9 / 100 000",
                     "PrevalenceGeographic": "Europe", "PrevalenceValidationStatus": "Validated"},
                    {"PrevalenceType": "Prevalence at birth", "PrevalenceClass": "1-9 / 100 000",
                     "ValMoy": "1.5", "PrevalenceGeographic": "Worldwide",
                     "PrevalenceValidationStatus": "Validated"}
                ]})))
            } else if request.contains(HISTORY) {
                Ok(disorder(json!({
                    "AverageAgeOfOnset": ["Infancy"], "TypeOfInheritance": ["Autosomal recessive"]
                })))
            } else {
                Err(format!("unexpected request: {request}"))
            }
        },
    )?;
    let (env, stub) = configured(stub, json!({}))?;
    let get = words(&["get", "disease", "Orphanet:900001", "prevalence"]);
    let reply = invoke(&env, get.clone(), 0)?;
    let again = invoke(&env, get, 0)?;
    let requests = stub.finish()?;
    for reply in [reply, again] {
        if requests.len() != 2
            || reply.get("status") != Some(&json!("complete"))
            || reply.pointer("/query/source") != Some(&json!("orphadata"))
            || reply.pointer("/result/items/0/prevalence/1/value") != Some(&json!("1.5"))
            || reply.pointer("/result/items/0/onset/0") != Some(&json!("Infancy"))
        {
            return Err(format!(
                "a first prevalence read made {} requests: {reply}",
                requests.len()
            ));
        }
    }
    Ok(())
}
