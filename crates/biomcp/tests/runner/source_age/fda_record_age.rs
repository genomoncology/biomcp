//! Missing FDA PMA/supplement notices, safety-signal status dates, and over-limit `next` (1599).
use crate::runner::{
    launch::Environment,
    mcp::{exchange_with_globals, request},
    network_stub::Stub,
    trial_get::command,
};
use serde_json::{Value, json};
use std::fs;

type Check = Result<(), String>;

const NOT_FOUND: &str = r#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;
const DATASET_DATE: &str = "2026-12-07";

pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    vec![
        crate::runner::transcript::trial("source-data-age/fda-pma-missing-record", || {
            pma_missing_and_present().map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/fda-safety-signal-status-date", || {
            safety_signal_status_date().map_err(Into::into)
        }),
        crate::runner::transcript::trial("source-data-age/over-limit-next", || {
            over_limit_next().map_err(Into::into)
        }),
    ]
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

fn run(env: &Environment, args: &[&str], exit: i32) -> Result<Value, String> {
    let words: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    command(env, &words, &[], exit)
}

fn notices(reply: &Value) -> Vec<&Value> {
    reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .unwrap_or_default()
}

fn pma_page(rows: Vec<Value>, limit: u32) -> String {
    json!({
        "meta": {
            "last_updated": DATASET_DATE,
            "results": {"skip": 0, "limit": limit, "total": rows.len()}
        },
        "results": rows
    })
    .to_string()
}

fn pma_row(pma: &str, supplement: &str) -> Value {
    json!({
        "pma_number": pma,
        "supplement_number": supplement,
        "trade_name": "MI Cancer Seek",
        "decision_date": "2024-11-05",
        "ao_statement": "Approval order statement."
    })
}

fn is_probe(line: &str) -> bool {
    line == "GET /device/pma.json?limit=1 HTTP/1.1"
}

fn pma_missing_and_present() -> Check {
    check_pma_present()?;
    check_pma_missing_supplement_cold()?;
    check_pma_missing_record_cold()?;
    check_pma_missing_unknown_date()?;
    Ok(())
}

fn check_pma_present() -> Check {
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if line.contains("S005") {
                Ok(pma_page(vec![pma_row("P240010", "S005")], 100))
            } else {
                Ok(pma_page(vec![pma_row("P240010", "")], 100))
            }
        },
        |_| 200,
    )?;
    let env = env_for(&stub)?;
    let base = run(
        &env,
        &["get", "diagnostic", "P240010", "--source", "fda-pma"],
        0,
    )?;
    if base.get("status") != Some(&json!("complete"))
        || base.pointer("/result/header/pma_number") != Some(&json!("P240010"))
    {
        return Err(format!("expected present PMA card: {base}"));
    }
    assert_data_date(&base)?;
    if has_notice(&base, "not in openFDA's copy") {
        return Err(format!("present PMA carried missing notice: {base}"));
    }

    let supp = run(
        &env,
        &[
            "get",
            "diagnostic",
            "P240010",
            "regulatory",
            "--supplement",
            "S005",
            "--source",
            "fda-pma",
        ],
        0,
    )?;
    stub.finish()?;
    if supp.get("status") != Some(&json!("complete"))
        || supp.pointer("/result/items/0/submission/supplement_number") != Some(&json!("S005"))
    {
        return Err(format!("expected present supplement regulatory: {supp}"));
    }
    assert_data_date(&supp)?;
    if has_notice(&supp, "not in openFDA's copy") {
        return Err(format!("present supplement carried missing notice: {supp}"));
    }
    Ok(())
}

fn check_pma_missing_supplement_cold() -> Check {
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) {
                Ok(pma_page(vec![pma_row("P240010", "")], 1))
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) { 200 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let reply = run(
        &env,
        &[
            "get",
            "diagnostic",
            "P240010",
            "regulatory",
            "--supplement",
            "S006",
            "--source",
            "fda-pma",
        ],
        1,
    )?;
    stub.finish()?;
    if reply.get("status") != Some(&json!("absent"))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!("expected absent missing supplement: {reply}"));
    }
    assert_data_date(&reply)?;
    let expected_url =
        "https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfPMA/pma.cfm?ID=P240010S006";
    let expected_copy = format!(
        "not in openFDA's copy dated {DATASET_DATE}; a later decision may not be there yet"
    );
    if !has_notice(&reply, &expected_copy) || !has_notice(&reply, expected_url) {
        return Err(format!(
            "missing dated copy notice or FDA link on missing supplement: {reply}"
        ));
    }
    if has_notice(&reply, "FDA PMA has no supplement") {
        return Err(format!(
            "must never claim FDA has no such supplement: {reply}"
        ));
    }
    if reply.pointer("/next/0/args")
        != Some(&json!([
            "get",
            "diagnostic",
            "P240010",
            "supplements",
            "--source",
            "fda-pma"
        ]))
    {
        return Err(format!(
            "missing supplements next command on missing supplement: {reply}"
        ));
    }
    Ok(())
}

fn check_pma_missing_record_cold() -> Check {
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) {
                Ok(pma_page(vec![pma_row("P240010", "")], 1))
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) { 200 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let reply = run(
        &env,
        &["get", "diagnostic", "P240099", "--source", "fda-pma"],
        1,
    )?;
    stub.finish()?;
    if reply.get("status") != Some(&json!("absent"))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!("expected absent missing PMA: {reply}"));
    }
    assert_data_date(&reply)?;
    let expected_url =
        "https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfPMA/pma.cfm?ID=P240099";
    let expected_copy = format!(
        "not in openFDA's copy dated {DATASET_DATE}; a later decision may not be there yet"
    );
    if !has_notice(&reply, &expected_copy) || !has_notice(&reply, expected_url) {
        return Err(format!(
            "missing dated copy notice or FDA link on missing PMA: {reply}"
        ));
    }
    Ok(())
}

fn check_pma_missing_unknown_date() -> Check {
    let stub = Stub::for_source_status(
        "api.fda.gov",
        "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) {
                Ok(r#"{"error":{"code":"SERVER_ERROR","message":"Unavailable"}}"#.to_owned())
            } else {
                Ok(NOT_FOUND.to_owned())
            }
        },
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if is_probe(line) { 500 } else { 404 }
        },
    )?;
    let env = env_for(&stub)?;
    let reply = run(
        &env,
        &[
            "get",
            "diagnostic",
            "P240010",
            "--supplement",
            "S006",
            "--source",
            "fda-pma",
        ],
        1,
    )?;
    stub.finish()?;
    if reply.get("status") != Some(&json!("absent"))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!(
            "unknown-date missing supplement should remain absent/ok: {reply}"
        ));
    }
    let expected_url =
        "https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfPMA/pma.cfm?ID=P240010S006";
    if !has_notice(
        &reply,
        "not in openFDA's copy (dataset date unknown); a later decision may not be there yet",
    ) || !has_notice(&reply, expected_url)
    {
        return Err(format!(
            "missing unknown-date copy notice or FDA link: {reply}"
        ));
    }
    if has_notice(&reply, "FDA PMA has no supplement") {
        return Err(format!(
            "must never claim FDA has no such supplement: {reply}"
        ));
    }
    Ok(())
}

fn assert_data_date(reply: &Value) -> Check {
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
    Ok(())
}

fn has_notice(reply: &Value, needle: &str) -> bool {
    notices(reply).into_iter().any(|notice| {
        notice
            .get("message")
            .and_then(Value::as_str)
            .is_some_and(|m| m.contains(needle))
    })
}

fn safety_signal_status_date() -> Check {
    safety_signal_shipped()?;
    safety_signal_live()
}

fn safety_signal_shipped() -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let offline = ["--offline".to_owned()];
    let reply = command(
        &env,
        &[
            "search",
            "drug",
            "ocrelizumab",
            "--source",
            "fda-safety-signals",
            "--limit",
            "2",
        ]
        .map(str::to_owned),
        &offline,
        0,
    )?;
    let info = reply
        .pointer("/result/items/0/additional_information")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !info.contains("as of September 4, 2026") {
        return Err(format!(
            "shipped signal row omitted FDA status heading date: {reply}"
        ));
    }
    Ok(())
}

fn safety_signal_live() -> Check {
    let table_html = concat!(
        "<table><thead><tr>",
        "<th>Product Name: Trade (Active Ingredient) or Product Class</th>",
        "<th>New Safety Information or Potential Signal of a Serious Risk</th>",
        "<th>Additional Information(as of&nbsp;December 11, 2026)</th>",
        "</tr></thead><tbody>",
        "<tr><td>Examplemab</td><td>Example signal</td>",
        "<td>FDA is evaluating the need for regulatory action.</td></tr>",
        "<tr><td>BlankStatusMab</td><td>Empty status signal</td><td></td></tr>",
        "</tbody></table>",
    );
    let stub = Stub::for_source("www.fda.gov", "text/html", move |_| Ok(table_html.into()))?;
    let live_env = env_for(&stub)?;
    // Q1 2026 is in the shipped index, so this fetches the report page directly in one request.
    let live = run(
        &live_env,
        &[
            "search",
            "drug",
            "Q1 2026",
            "--source",
            "fda-safety-signals",
        ],
        0,
    )?;
    stub.finish()?;
    if live.pointer("/result/items/0/additional_information")
        != Some(&json!(
            "FDA is evaluating the need for regulatory action. (as of December 11, 2026)"
        ))
    {
        return Err(format!(
            "live signal row did not preserve status heading date: {live}"
        ));
    }
    if live.pointer("/result/items/1/additional_information")
        != Some(&json!("as of December 11, 2026"))
    {
        return Err(format!(
            "empty status cell did not preserve status heading date: {live}"
        ));
    }
    Ok(())
}

fn over_limit_next() -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    over_limit_next_cli_search(&env)?;
    over_limit_next_cli_section_and_zero(&env)?;
    over_limit_next_typed_mcp(&env)?;
    over_limit_next_single_mcp(&env)
}

fn over_limit_next_cli_search(env: &Environment) -> Check {
    let offline = ["--offline".to_owned()];
    let pma = command(
        env,
        &[
            "search",
            "diagnostic",
            "--source",
            "fda-pma",
            "--limit",
            "100",
        ]
        .map(str::to_owned),
        &offline,
        2,
    )?;
    if pma.get("status") != Some(&json!("usage"))
        || pma.pointer("/error/option") != Some(&json!("--limit"))
        || pma.pointer("/next/0/kind") != Some(&json!("configure"))
        || pma.pointer("/next/0/args")
            != Some(&json!([
                "search",
                "diagnostic",
                "--limit",
                "50",
                "--source",
                "fda-pma"
            ]))
        || pma.pointer("/next/1").is_some()
    {
        return Err(format!("CLI over-limit did not offer clamped next: {pma}"));
    }

    let inline = command(
        env,
        &["search", "drug", "aspirin", "--limit=100"].map(str::to_owned),
        &offline,
        2,
    )?;
    if inline.pointer("/next/0/args")
        != Some(&json!(["search", "drug", "aspirin", "--limit", "50"]))
    {
        return Err(format!(
            "CLI inline --limit=100 did not offer clamped next: {inline}"
        ));
    }
    Ok(())
}

fn over_limit_next_cli_section_and_zero(env: &Environment) -> Check {
    let offline = ["--offline".to_owned()];
    let section = command(
        env,
        &[
            "get",
            "diagnostic",
            "P240010",
            "supplements",
            "--source",
            "fda-pma",
            "--section-limit",
            "250",
        ]
        .map(str::to_owned),
        &offline,
        2,
    )?;
    if section.pointer("/next/0/args")
        != Some(&json!([
            "get",
            "diagnostic",
            "P240010",
            "supplements",
            "--limit",
            "200",
            "--source",
            "fda-pma"
        ]))
    {
        return Err(format!(
            "CLI over-section-limit did not offer clamped next: {section}"
        ));
    }

    let zero = command(
        env,
        &[
            "search",
            "diagnostic",
            "--source",
            "fda-pma",
            "--limit",
            "0",
        ]
        .map(str::to_owned),
        &offline,
        2,
    )?;
    if zero.pointer("/next/0/args") != Some(&json!(["help", "search", "diagnostic"])) {
        return Err(format!("--limit 0 must keep help in next: {zero}"));
    }
    Ok(())
}

fn over_limit_next_typed_mcp(env: &Environment) -> Check {
    let typed_replies = exchange_with_globals(
        env,
        &[
            request(
                json!("typed-pma"),
                "tools/call",
                json!({
                    "name": "diagnostic",
                    "arguments": {
                        "action": "search",
                        "search": {"source": "fda-pma", "limit": 100}
                    }
                }),
            ),
            request(
                json!("typed-fields"),
                "tools/call",
                json!({
                    "name": "drug",
                    "arguments": {
                        "action": "search",
                        "fields": ["product", "signal"],
                        "search": {
                            "query": "aspirin",
                            "source": "fda-safety-signals",
                            "limit": 100
                        }
                    }
                }),
            ),
        ],
        &[
            "--offline".into(),
            "--tool-mode".into(),
            "typed".into(),
            "--catalog".into(),
            "full".into(),
        ],
    )?;
    let typed_pma = typed_replies
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing typed-pma structuredContent: {typed_replies:?}"))?;
    if typed_pma.get("status") != Some(&json!("usage"))
        || typed_pma.pointer("/next/0/kind") != Some(&json!("configure"))
        || typed_pma.pointer("/next/0/name") != Some(&json!("diagnostic"))
        || typed_pma.pointer("/next/0/arguments/action") != Some(&json!("search"))
        || typed_pma.pointer("/next/0/arguments/search/source") != Some(&json!("fda-pma"))
        || typed_pma.pointer("/next/0/arguments/search/limit") != Some(&json!(50))
    {
        return Err(format!(
            "typed MCP over-limit did not offer clamped next: {typed_pma}"
        ));
    }
    let typed_fields = typed_replies
        .get(1)
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing typed-fields structuredContent: {typed_replies:?}"))?;
    if typed_fields.pointer("/next/0/arguments/fields") != Some(&json!(["product", "signal"]))
        || typed_fields.pointer("/next/0/arguments/search/limit") != Some(&json!(50))
    {
        return Err(format!(
            "typed MCP over-limit with fields lost fields or limit: {typed_fields}"
        ));
    }
    Ok(())
}

fn over_limit_next_single_mcp(env: &Environment) -> Check {
    let single_replies = exchange_with_globals(
        env,
        &[request(
            json!("single-pma"),
            "tools/call",
            json!({
                "name": "biomcp",
                "arguments": {
                    "args": ["search", "diagnostic", "--source", "fda-pma", "--limit", "100"]
                }
            }),
        )],
        &["--offline".into(), "--tool-mode".into(), "single".into()],
    )?;
    let single_pma = single_replies
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing single-pma structuredContent: {single_replies:?}"))?;
    if single_pma.get("status") != Some(&json!("usage"))
        || single_pma.pointer("/next/0/args")
            != Some(&json!([
                "search",
                "diagnostic",
                "--limit",
                "50",
                "--source",
                "fda-pma"
            ]))
    {
        return Err(format!(
            "single-tool MCP over-limit did not offer clamped next: {single_pma}"
        ));
    }
    Ok(())
}
