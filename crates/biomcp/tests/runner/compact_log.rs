//! The call log names the tool a compact call runs, and never repeats request text.
use crate::runner::{http::Server, launch::fixtures, mcp::request};
use biomcp_test_support::wait::machine_wait;
use serde_json::{Value, json};
use std::time::Duration;

pub(super) fn check() -> Result<(), String> {
    let server = Server::configured_globals(
        "127.0.0.1:0",
        Some(json!({"mcp_tool_mode":"typed","mcp_catalog":"compact"})),
        Some(fixtures().join("replies/trial/condition")),
        None,
        None,
        &[],
    )?;
    let trial = json!({"action":"search","search":{"condition":"melanoma"}});
    for (name, arguments, tool, status) in [
        (
            "call_tool",
            json!({"name":"trial","arguments":trial}),
            "trial",
            "complete",
        ),
        (
            "search_tools",
            json!({"name":"trial"}),
            "search_tools",
            "complete",
        ),
        (
            "search_tools",
            json!({"query":"private-query"}),
            "search_tools",
            "complete",
        ),
        (
            "call_tool",
            json!({"name":"private-tool","arguments":trial}),
            "unknown",
            "error",
        ),
        (
            "call_tool",
            json!({"name":"search_tools","arguments":{"query":"private-query"}}),
            "unknown",
            "error",
        ),
        ("call_tool", json!("private-query"), "unknown", "error"),
        ("trial", trial.clone(), "trial", "complete"),
    ] {
        let params = json!({"name":name,"arguments":arguments});
        let frame = request(json!(1), "tools/call", params.clone());
        server.request("POST", "/mcp", &frame.to_string())?;
        let line = server
            .diagnostics
            .lock()
            .map_err(|_| "diagnostic receiver poisoned")?
            .recv_timeout(machine_wait(Duration::from_secs(60)))
            .map_err(|e| format!("{params}: {e}"))?;
        let event: Value = serde_json::from_str(&line).map_err(|e| format!("{e}: {line}"))?;
        if event.get("event") != Some(&json!("mcp_call"))
            || event.get("tool") != Some(&json!(tool))
            || event.get("status") != Some(&json!(status))
            || ["private", "melanoma"]
                .iter()
                .any(|text| line.contains(text))
        {
            return Err(format!(
                "{params}: expected {tool} and {status} with no request text, got {line}"
            ));
        }
    }
    Ok(())
}
