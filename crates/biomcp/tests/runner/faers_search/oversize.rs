//! Feature adverse-event-search: an any-role page over BioMCP's reply size limit names that
//! cause and offers a smaller page, never a bare failure (1475). Suspect-role candidates over the
//! limit are read in pages (`pages.rs`).
use super::{Check, args, encoded, environment, expression};
use crate::runner::{configuration::invoke, mcp, network_stub::Stub, reply_comparison};
use serde_json::{Value, json};

/// Live adalimumab candidates measured 27 MB for 100 reports on 2026-12-11. A body just over the
/// default 8 MiB limit is enough, because the reader stops there before decoding.
pub(super) fn oversize() -> String {
    format!("{{\"pad\":\"{}\"}}", "x".repeat(8 * 1024 * 1024))
}

/// An any-role page over the limit offers the same search with half the page; a page of one
/// report has nothing smaller to offer, so it says so and offers no step.
pub(super) fn any_role() -> Check {
    let first = |limit: u32| {
        format!(
            "GET /drug/event.json?search={}&limit={limit}&skip=0&sort=receivedate%3Adesc HTTP/1.1",
            encoded(expression())
        )
    };
    let expected = [first(4), first(1)];
    let stub = Stub::for_sources(
        &["api.fda.gov"],
        |_| "application/json",
        move |request| match request.lines().next() {
            Some(line) if expected.iter().any(|want| want == line) => Ok(oversize()),
            _ => Err(format!("wrong any-role request: {request}")),
        },
    )?;
    let env = environment(&stub)?;
    for (limit, half) in [("4", Some("2")), ("1", None)] {
        let mut words = args();
        words.extend(["--limit", limit].map(str::to_owned));
        let cli = invoke(&env, words.clone(), 4)?;
        let reply = mcp::call_with_globals(&env, &words, true, &[])?;
        if !reply_comparison::same_reply(&cli, &reply)? {
            return Err("CLI/MCP any-role oversize reply differs".into());
        }
        let wanted = if half.is_some() {
            "Ask for fewer reports with --limit."
        } else {
            "that report alone is over the limit"
        };
        let step = cli.pointer("/next/0");
        let offered = step
            .and_then(|step| step.get("args"))
            .and_then(Value::as_array)
            .is_some_and(|words| {
                half.is_some_and(|half| {
                    words
                        .windows(2)
                        .any(|pair| pair == [json!("--limit"), json!(half)])
                }) && !words.iter().any(|word| word == "suspect")
            });
        if cli.pointer("/status") != Some(&json!("failed"))
            || cli.pointer("/sources/0/reason") != Some(&json!("too-large"))
            || !said(&cli, &[wanted])?
            || offered != half.is_some()
            || (half.is_none() && step.is_some())
        {
            return Err(format!("any-role oversize lacks its cause or step: {cli}"));
        }
    }
    if stub.finish()?.len() != 4 {
        return Err("each surface should send one page request per limit".into());
    }
    Ok(())
}

pub(super) fn said(value: &Value, parts: &[&str]) -> Result<bool, String> {
    let notices = value
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no FAERS notices: {value}"))?;
    Ok(notices.iter().any(|notice| {
        notice
            .get("message")
            .and_then(Value::as_str)
            .is_some_and(|text| {
                text.contains("exceeded BioMCP's reply size limit")
                    && parts.iter().all(|part| text.contains(part))
            })
    }))
}
