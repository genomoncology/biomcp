//! Feature adverse-event-search: a suspect-role search whose candidates are over BioMCP's reply
//! size limit in one reply reads them in smaller pages and checks the role on each (1479). A
//! report over the limit by itself is named as unchecked and the rest of the search stands; when
//! no candidate fits even alone, the search fails and names that cause (1475).
use super::oversize::{oversize, said};
use super::{Check, args, encoded, environment, expression};
use crate::runner::{configuration::invoke, mcp, network_stub::Stub, reply_comparison};
use serde_json::{Value, json};

/// Candidates on one receipt day; even positions name the searched drug as a suspect.
fn candidate(position: u32) -> Value {
    let role = if position.is_multiple_of(2) { "1" } else { "2" };
    json!({"safetyreportid": (900 + position).to_string(), "safetyreportversion": "1",
        "receivedate": "20240102", "serious": "1",
        "patient": {"drug": [{"medicinalproduct": "Synthetic \"A\\B", "drugcharacterization": role}]}})
}

fn candidate_line(skip: u32, limit: u32) -> String {
    format!(
        "GET /drug/event.json?search={}&limit={limit}&skip={skip}&sort=receivedate%3Adesc HTTP/1.1",
        encoded(&selector())
    )
}

fn count_line() -> String {
    format!(
        "GET /drug/event.json?search={}&count=receivedate HTTP/1.1",
        encoded(&selector())
    )
}

fn selector() -> String {
    format!("{} AND patient.drug.drugcharacterization:1", expression())
}

/// The skip and limit of a candidate page request.
fn window(line: &str, prefix: &str) -> Option<(u32, u32)> {
    let rest = line
        .strip_prefix(prefix)?
        .strip_suffix("&sort=receivedate%3Adesc HTTP/1.1")?;
    let (limit, skip) = rest.split_once("&skip=")?;
    Some((skip.parse().ok()?, limit.parse().ok()?))
}

/// Serve `total` candidates whose pages are over the limit when `over(skip, limit)` says so.
fn stub(total: u32, over: fn(u32, u32) -> bool) -> Result<Stub, String> {
    let counts = count_line();
    let prefix = format!(
        "GET /drug/event.json?search={}&limit=",
        encoded(&selector())
    );
    Stub::for_sources(
        &["api.fda.gov"],
        |_| "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if line == counts {
                return Ok(json!({"meta": {"last_updated": "2024-09-01"},
                    "results": [{"time": "20240102", "count": total}]})
                .to_string());
            }
            let Some((skip, limit)) = window(line, &prefix) else {
                return Err(format!("wrong suspect candidate request: {request}"));
            };
            if over(skip, limit) {
                return Ok(oversize());
            }
            let rows: Vec<Value> = (skip..total.min(skip + limit)).map(candidate).collect();
            Ok(json!({"meta": {"last_updated": "2024-09-01",
                "results": {"skip": skip, "limit": limit, "total": total}}, "results": rows})
            .to_string())
        },
    )
}

/// Run the suspect search on both surfaces; the first surface sends `sent` in order, and the
/// second sends only some of the same requests, because checked pages are cached.
fn both(stub: Stub, exit: i32, sent: &[String]) -> Result<Value, String> {
    let env = environment(&stub)?;
    let mut words = args();
    words.extend(["--drug-role", "suspect"].map(str::to_owned));
    let cli = invoke(&env, words.clone(), exit)?;
    let reply = mcp::call_with_globals(&env, &words, exit >= 2, &[])?;
    if !reply_comparison::same_reply(&cli, &reply)? {
        return Err("CLI/MCP suspect page reply differs".into());
    }
    let lines: Vec<String> = stub
        .finish()?
        .into_iter()
        .map(|(_, request)| request.lines().next().unwrap_or_default().to_owned())
        .collect();
    if lines.get(..sent.len()) != Some(sent) || lines.iter().any(|line| !sent.contains(line)) {
        return Err(format!(
            "suspect candidates were not read in halves: {lines:?}"
        ));
    }
    Ok(cli)
}

/// Five candidates: a page of more than two, or one holding the fourth, is over the limit, and
/// so is the fourth alone. The search reads 0-1, 2, then 4 in halves, and names the fourth.
pub(super) fn reads_in_pages() -> Check {
    let sent = [
        candidate_line(0, 100),
        count_line(),
        candidate_line(0, 3),
        candidate_line(0, 2),
        candidate_line(2, 1),
        candidate_line(3, 2),
        candidate_line(3, 1),
        candidate_line(4, 1),
    ];
    let over = |skip: u32, limit: u32| limit > 2 || (skip..skip + limit).contains(&3);
    let cli = both(stub(5, over)?, 0, &sent)?;
    let ids: Vec<&str> = cli
        .pointer("/result/items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|row| row.get("id").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    if cli.pointer("/status") != Some(&json!("partial"))
        || ids != ["900", "902", "904"]
        || !said(
            &cli,
            &[
                "the candidate report at position 4, counted newest first, is over the limit by itself",
            ],
        )?
    {
        return Err(format!(
            "paged suspect search lost its reports or the unread one: {cli}"
        ));
    }
    Ok(())
}

/// Two candidates, each over the limit by itself: nothing could be checked, so the search fails
/// with the cause and offers no step that would read the same reports.
pub(super) fn none_fit() -> Check {
    let sent = [
        candidate_line(0, 100),
        count_line(),
        candidate_line(0, 1),
        candidate_line(1, 1),
    ];
    let cli = both(stub(2, |_, _| true)?, 4, &sent)?;
    if cli.pointer("/status") != Some(&json!("failed"))
        || cli.pointer("/sources/0/reason") != Some(&json!("too-large"))
        || !said(
            &cli,
            &["every candidate report is over the limit by itself"],
        )?
        || cli.pointer("/next/0").is_some()
    {
        return Err(format!("oversize failure lacks its cause: {cli}"));
    }
    Ok(())
}

/// Candidates over the limit in one reply whose receipt-day counts total more than the cap: no
/// page is read, and the search gets 1472's too-broad refusal with the newest window that fits,
/// computed from those day counts.
pub(super) fn counted_past_cap() -> Check {
    let counts = count_line();
    let whole = candidate_line(0, 100);
    let stub = Stub::for_sources(
        &["api.fda.gov"],
        |_| "application/json",
        move |request| {
            let line = request.lines().next().unwrap_or_default();
            if line == counts {
                return Ok(json!({"meta": {"last_updated": "2024-09-01"},
                    "results": [{"time": "20240101", "count": 70}, {"time": "20240102", "count": 60}]})
                .to_string());
            }
            if line == whole {
                return Ok(oversize());
            }
            Err(format!("wrong suspect candidate request: {request}"))
        },
    )?;
    let cli = both(stub, 0, &[candidate_line(0, 100), count_line()])?;
    let fits = cli
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .is_some_and(|notices| {
            notices.iter().any(|notice| {
                notice.get("message")
                    == Some(&json!(
                        "The newest window that fits the candidate cap is the receipt day \
                         2024-01-02, with 60 candidate reports."
                    ))
            })
        });
    let window = cli
        .pointer("/next/0/args")
        .and_then(Value::as_array)
        .is_some_and(|words| {
            words.windows(4).any(|four| {
                four == [
                    json!("--received-from"),
                    json!("2024-01-02"),
                    json!("--received-to"),
                    json!("2024-01-02"),
                ]
            })
        });
    if cli.pointer("/status") != Some(&json!("partial"))
        || cli.pointer("/sources/0/count") != Some(&json!(130))
        || !fits
        || !window
    {
        return Err(format!(
            "oversize candidates past the cap lack the window advice: {cli}"
        ));
    }
    Ok(())
}
