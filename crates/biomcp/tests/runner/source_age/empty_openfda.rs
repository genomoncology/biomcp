//! Empty openFDA searches still state how current the source is (1581).
use crate::runner::{launch::Environment, network_stub::Stub, trial_get::command};
use serde_json::{Value, json};
use std::fs;

type Check = Result<(), String>;

const NOT_FOUND: &str = r#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;
const DATASET_DATE: &str = "2026-12-07";

#[derive(Clone, Copy)]
struct SourceCase {
    path: &'static str,
    match_args: &'static [&'static str],
    empty_args: &'static [&'static str],
    past_args: &'static [&'static str],
    past_start: &'static str,
    has_source_updated: bool,
    sample: fn() -> Value,
}

const PMA: SourceCase = SourceCase {
    path: "/device/pma.json",
    match_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-pma",
        "--decision-from",
        "2026-12-01",
    ],
    empty_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-pma",
        "--name",
        "NoSuchDevice",
    ],
    past_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-pma",
        "--decision-from",
        "2026-12-08",
    ],
    past_start: "2026-12-08",
    has_source_updated: false,
    sample: pma_row,
};

const K510: SourceCase = SourceCase {
    path: "/device/510k.json",
    match_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-510k",
        "--decision-from",
        "2026-12-01",
    ],
    empty_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-510k",
        "--name",
        "NoSuchDevice",
    ],
    past_args: &[
        "search",
        "diagnostic",
        "--source",
        "fda-510k",
        "--decision-from",
        "2026-12-17",
    ],
    past_start: "2026-12-17",
    has_source_updated: false,
    sample: k510_row,
};

const FAERS: SourceCase = SourceCase {
    path: "/drug/event.json",
    match_args: &[
        "search",
        "adverse-event",
        "Soliqua",
        "--exact-term",
        "--received-from",
        "2026-12-01",
    ],
    empty_args: &["search", "adverse-event", "NoSuchDrug", "--exact-term"],
    past_args: &[
        "search",
        "adverse-event",
        "Soliqua",
        "--exact-term",
        "--received-from",
        "2026-12-08",
    ],
    past_start: "2026-12-08",
    has_source_updated: true,
    sample: faers_row,
};

pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    vec![
        crate::runner::transcript::trial("source-data-age/empty-openfda/fda-pma", || {
            check_source(PMA).map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/empty-openfda/fda-510k", || {
            check_source(K510).map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/empty-openfda/faers", || {
            check_source(FAERS).map_err(Into::into)
        }),
    ]
}

fn check_source(case: SourceCase) -> Check {
    check_match_and_warm_empty(case)?;
    check_cold_empty(case)?;
    check_range_past_dataset(case)?;
    check_unknown_dataset_date(case)?;
    Ok(())
}

fn pma_row() -> Value {
    json!({
        "pma_number": "P260001",
        "supplement_number": "",
        "trade_name": "Synthetic PMA",
        "decision_date": "2026-12-05"
    })
}

fn k510_row() -> Value {
    json!({
        "k_number": "K260001",
        "device_name": "Synthetic 510k",
        "decision_date": "2026-12-05"
    })
}

fn faers_row() -> Value {
    json!({
        "safetyreportid": "9900001",
        "safetyreportversion": "1",
        "receivedate": "20261205",
        "serious": "1",
        "patient": {
            "drug": [{"medicinalproduct": "Soliqua"}],
            "reaction": [{"reactionmeddrapt": "Headache"}]
        }
    })
}

fn page_body(case: SourceCase, limit: u32, date: Option<&str>) -> String {
    let mut meta = serde_json::Map::new();
    if let Some(date) = date {
        meta.insert("last_updated".into(), json!(date));
    }
    meta.insert(
        "results".into(),
        json!({"skip": 0, "limit": limit, "total": 1}),
    );
    json!({"meta": meta, "results": [(case.sample)()]}).to_string()
}

fn request_limit(line: &str) -> u32 {
    line.split("limit=")
        .nth(1)
        .and_then(|rest| rest.split(['&', ' ']).next())
        .and_then(|num| num.parse::<u32>().ok())
        .unwrap_or(1)
}

fn is_probe(line: &str, path: &str) -> bool {
    line == format!("GET {path}?limit=1 HTTP/1.1")
}

fn env_for(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "source_data_max_age_days": 1000000
    }))
    .map_err(|e| e.to_string())?;
    Ok(env)
}

fn run(env: &Environment, args: &[&str]) -> Result<Value, String> {
    let words: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    command(env, &words, &[], 0)
}

fn notices(reply: &Value) -> Vec<&Value> {
    reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default()
}

fn assert_dataset_date(reply: &Value, case: SourceCase) -> Check {
    let found = notices(reply).into_iter().any(|notice| {
        notice.get("data_date") == Some(&json!(DATASET_DATE))
            && notice
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|m| m.contains(&format!("Publisher dataset date: {DATASET_DATE}.")))
    });
    if !found {
        return Err(format!("missing publisher dataset date notice: {reply}"));
    }
    if case.has_source_updated
        && reply.pointer("/result/source_updated") != Some(&json!(DATASET_DATE))
    {
        return Err(format!("missing result.source_updated: {reply}"));
    }
    Ok(())
}

fn has_past_notice(reply: &Value, start: &str) -> bool {
    notices(reply).into_iter().any(|notice| {
        notice.get("data_date").is_none()
            && notice
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|m| {
                    m.contains(start) && m.contains(DATASET_DATE) && m.contains("after")
                })
    })
}

/// 1. Match states the publisher date; a subsequent empty search in the same cache reuses it
///    without making an extra `?limit=1` probe request.
fn check_match_and_warm_empty(case: SourceCase) -> Check {
    let path = case.path;
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) {
                return Err(format!("warm cache should not need probe: {line}"));
            }
            if line.contains("2026-12-01") || line.contains("20261201") {
                Ok(page_body(case, request_limit(line), Some(DATASET_DATE)))
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if line.contains("2026-12-01") || line.contains("20261201") {
                200
            } else {
                404
            }
        },
    )?;
    let env = env_for(&stub)?;
    let matched = run(&env, case.match_args)?;
    if matched.pointer("/status") != Some(&json!("complete"))
        || matched.pointer("/page/total") != Some(&json!(1))
    {
        return Err(format!("match failed: {matched}"));
    }
    assert_dataset_date(&matched, case)?;
    if has_past_notice(&matched, "2026-12-01") {
        return Err(format!("match should not claim range past date: {matched}"));
    }

    let empty = run(&env, case.empty_args)?;
    if empty.pointer("/status") != Some(&json!("complete"))
        || empty.pointer("/page/total") != Some(&json!(0))
    {
        return Err(format!("warm empty failed: {empty}"));
    }
    assert_dataset_date(&empty, case)?;
    let requests = stub.finish()?;
    // FAERS also counts reports naming the typed product (1666) and checks the
    // newest receipt for the open-ended December search (1702).
    let expected = if path == "/drug/event.json" { 4 } else { 2 };
    if requests.len() != expected {
        return Err(format!(
            "expected {expected} requests (match + empty), got {}: {requests:?}",
            requests.len()
        ));
    }
    Ok(())
}

/// 2. Cold-cache empty result learns the dataset date via one small `?limit=1` request.
fn check_cold_empty(case: SourceCase) -> Check {
    let path = case.path;
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) {
                Ok(page_body(case, 1, Some(DATASET_DATE)))
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) { 200 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let empty = run(&env, case.empty_args)?;
    if empty.pointer("/status") != Some(&json!("complete"))
        || empty.pointer("/page/total") != Some(&json!(0))
        || empty.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!("cold empty failed: {empty}"));
    }
    assert_dataset_date(&empty, case)?;
    if has_past_notice(&empty, case.past_start) {
        return Err(format!(
            "undated empty should not have past-range notice: {empty}"
        ));
    }
    let requests = stub.finish()?;
    if requests.len() != 2 {
        return Err(format!(
            "expected 2 requests (404 + limit=1 probe), got {}: {requests:?}",
            requests.len()
        ));
    }
    Ok(())
}

// The dated FAERS zero cannot establish coverage without a readable newest receipt.
// These stubs only supply a dataset date or its failure, never a sorted receipt.
fn dated_empty_status(case: SourceCase) -> Value {
    if case.path == FAERS.path {
        json!("partial")
    } else {
        json!("complete")
    }
}

/// 3. An asked date range starting after the dataset date says so plainly in the notice.
fn check_range_past_dataset(case: SourceCase) -> Check {
    let path = case.path;
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) {
                Ok(page_body(case, 1, Some(DATASET_DATE)))
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) { 200 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let reply = run(&env, case.past_args)?;
    stub.finish()?;
    if reply.pointer("/status") != Some(&dated_empty_status(case))
        || reply.pointer("/page/total") != Some(&json!(0))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!("past-range search failed: {reply}"));
    }
    assert_dataset_date(&reply, case)?;
    if !has_past_notice(&reply, case.past_start) {
        return Err(format!(
            "missing range-past-dataset-date notice for start {}: {reply}",
            case.past_start
        ));
    }
    Ok(())
}

/// 4. When the dataset date cannot be learned (probe fails with HTTP 500), the empty search
///    states that the dataset date is unknown.
fn check_unknown_dataset_date(case: SourceCase) -> Check {
    let path = case.path;
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) {
                Ok(r#"{"error":{"code":"SERVER_ERROR","message":"Unavailable"}}"#.to_owned())
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line, path) { 500 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let reply = run(&env, case.past_args)?;
    let requests = stub.finish()?;
    // Probe is a single non-retrying attempt (search + 1 probe = 2 requests).
    if requests.len() != 2 {
        return Err(format!(
            "expected 2 requests (404 + 1 non-retrying probe), got {}: {requests:?}",
            requests.len()
        ));
    }
    if reply.pointer("/status") != Some(&dated_empty_status(case))
        || reply.pointer("/page/total") != Some(&json!(0))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!("unexpected unknown-date empty search: {reply}"));
    }
    let unknown = notices(&reply).into_iter().any(|notice| {
        notice.get("data_date").is_none()
            && notice
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|m| m.to_ascii_lowercase().contains("dataset date is unknown"))
    });
    if !unknown {
        return Err(format!("missing unknown-dataset-date notice: {reply}"));
    }
    if notices(&reply)
        .into_iter()
        .any(|n| n.get("data_date").is_some())
    {
        return Err(format!("unknown date should omit data_date: {reply}"));
    }
    if case.has_source_updated && reply.pointer("/result/source_updated").is_some() {
        return Err(format!("unknown date should omit source_updated: {reply}"));
    }
    Ok(())
}
