//! Feature drug-fda-safety-signals: quota-exceeded fallback returns immediately without
//! sleeping 8 seconds, omits misleading unread-quarters text when none are unread, and omits
//! CLI-only `biomcp sync` actions from MCP `next` while keeping them on the CLI.
use crate::runner::{
    configuration::invoke, launch::Environment, mcp::request, network_stub::Stub,
    publication::Peer, transcript,
};
use biomcp_test_support::wait::machine_wait;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{
    fs,
    time::{Duration, Instant},
};

const WITHDRAWALS_HTML: &str = "\
<table>\
<tr><th>Drug Name</th><th>Accelerated Approval (AA) Indication</th>\
<th>Accelerated Approval Date</th><th>Withdrawal Date</th></tr>\
<tr><td>Example drug</td><td>Example indication</td><td>01/01/2020</td><td>01/01/2021</td></tr>\
</table>";

pub(super) fn trials() -> Vec<Trial> {
    vec![transcript::trial(
        "drug-fda-safety-signals/fast-fallback-on-quota-and-mcp-sync-hints",
        || fast_fallback_and_mcp_sync_hints().map_err(Into::into),
    )]
}

fn fast_fallback_and_mcp_sync_hints() -> Result<(), String> {
    let stub = Stub::for_source("www.fda.gov", "text/html", |_| Ok(WITHDRAWALS_HTML.into()))?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "mcp_tool_mode": "typed"
    }))
    .map_err(|e| e.to_string())?;

    quota_fallback_over_typed_mcp(&env, stub)?;
    offline_typed_mcp(&env)?;
    offline_cli(&env)
}

fn quota_fallback_over_typed_mcp(env: &Environment, stub: Stub) -> Result<(), String> {
    let mut server = Peer::with_globals(env, &["--tool-mode".into(), "typed".into()])?;
    let result = (|| {
        // Consume the shared 30-second FDA crawl-delay token with one live FDA list read.
        server.send(&request(
            json!("withdrawals"),
            "tools/call",
            json!({"name":"drug","arguments":{"action":"search",
                "search":{"source":"fda-withdrawn-approvals","query":"Example drug"}}}),
        ))?;
        let first = structured(&server.next()?)?;
        if first.get("status") != Some(&json!("complete")) {
            return Err(format!("expected withdrawals read to complete: {first}"));
        }

        // An immediate fda-safety-signals call has ~30s remaining on the FDA quota inside an 8s
        // deadline; it must fall back to the bundled copy immediately without sleeping 8 seconds.
        let started = Instant::now();
        server.send(&request(
            json!("signals"),
            "tools/call",
            json!({"name":"drug","arguments":{"action":"search",
                "search":{"source":"fda-safety-signals","query":"ocrelizumab","limit":2}}}),
        ))?;
        let reply = structured(&server.next()?)?;
        let elapsed = started.elapsed();
        if elapsed >= machine_wait(Duration::from_secs(1)) {
            return Err(format!(
                "fda-safety-signals stalled {elapsed:?} instead of fast-falling back: {reply}"
            ));
        }
        check_bundled_fallback(&reply)?;
        assert_no_sync_next(&reply, "typed MCP quota fallback")?;

        // Even when unread quarters exist (unchecked archive), MCP next omits CLI sync.
        server.send(&request(
            json!("archive"),
            "tools/call",
            json!({"name":"drug","arguments":{"action":"search",
                "search":{"source":"fda-safety-signals","query":"Q1 2007"}}}),
        ))?;
        let archive = structured(&server.next()?)?;
        if archive.get("status") != Some(&json!("partial"))
            || archive.get("page").is_some()
            || archive.get("result").is_some()
            || !archive
                .pointer("/sources/0/notices")
                .and_then(Value::as_array)
                .is_some_and(|notes| {
                    notes.iter().any(|note| {
                        note.get("message")
                            .and_then(Value::as_str)
                            .is_some_and(|message| {
                                message.contains("archive was not checked for Q1 2007")
                            })
                    })
                })
        {
            return Err(format!("expected unchecked archive reply: {archive}"));
        }
        assert_no_sync_next(&archive, "typed MCP unchecked archive")
    })();
    let stopped = server.finish();
    let requests = stub.finish()?;
    result.and(stopped)?;
    if requests.len() != 1 {
        return Err(format!(
            "FDA crawl delay must prevent early second requests; saw {} requests: {requests:?}",
            requests.len()
        ));
    }
    Ok(())
}

fn offline_typed_mcp(env: &Environment) -> Result<(), String> {
    let mut offline = Peer::with_globals(
        env,
        &["--offline".into(), "--tool-mode".into(), "typed".into()],
    )?;
    let result = (|| {
        offline.send(&request(
            json!("offline"),
            "tools/call",
            json!({"name":"drug","arguments":{"action":"search",
                "search":{"source":"fda-safety-signals","query":"ocrelizumab","limit":2}}}),
        ))?;
        let reply = structured(&offline.next()?)?;
        if reply.get("status") != Some(&json!("partial"))
            || reply.pointer("/result/unread_quarters") != Some(&json!(0))
        {
            return Err(format!("expected offline typed MCP partial reply: {reply}"));
        }
        assert_no_unread_quarters_notice(&reply)?;
        assert_no_sync_next(&reply, "offline typed MCP")
    })();
    result.and(offline.finish())
}

fn offline_cli(env: &Environment) -> Result<(), String> {
    let cli = invoke(
        env,
        [
            "--offline",
            "search",
            "drug",
            "ocrelizumab",
            "--source",
            "fda-safety-signals",
            "--limit",
            "2",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        0,
    )?;
    if cli.pointer("/result/unread_quarters") != Some(&json!(0))
        || cli.pointer("/next/0/args") != Some(&json!(["sync", "fda-safety-signals"]))
    {
        return Err(format!("CLI must retain its sync follow-up: {cli}"));
    }
    assert_no_unread_quarters_notice(&cli)
}

fn structured(reply: &Value) -> Result<Value, String> {
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or_else(|| format!("missing structuredContent: {reply}"))
}

fn check_bundled_fallback(reply: &Value) -> Result<(), String> {
    if reply.get("status") != Some(&json!("partial"))
        || reply.pointer("/sources/0/source") != Some(&json!("fda-safety-signals"))
        || reply.pointer("/sources/0/state") != Some(&json!("stale"))
        || reply.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || reply.pointer("/result/seed_date") != Some(&json!("2026-11-21"))
        || reply.pointer("/result/unread_quarters") != Some(&json!(0))
        || reply.pointer("/result/items/0/signal") != Some(&json!("Pneumonitis"))
    {
        return Err(format!("unexpected bundled fallback reply: {reply}"));
    }
    assert_no_unread_quarters_notice(reply)
}

fn assert_no_unread_quarters_notice(reply: &Value) -> Result<(), String> {
    let misleading = reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|notice| {
            notice
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|message| message.contains("listed unread quarters"))
        });
    if misleading {
        return Err(format!(
            "unread_quarters is 0 but notice mentioned listed unread quarters: {reply}"
        ));
    }
    Ok(())
}

fn assert_no_sync_next(reply: &Value, context: &str) -> Result<(), String> {
    let has_sync = reply
        .get("next")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|step| {
            step.get("kind") == Some(&json!("sync"))
                || step.pointer("/args/0") == Some(&json!("sync"))
                || step.pointer("/arguments/args/0") == Some(&json!("sync"))
        });
    if has_sync {
        return Err(format!("{context} emitted CLI sync step in next: {reply}"));
    }
    Ok(())
}
