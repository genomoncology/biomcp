//! A typed call that can mean one thing is answered as that call; one that can mean two is
//! refused with calls that run (1682).
use super::super::{
    launch::Environment,
    mcp::{exchange_with_globals, request},
    response_cases,
    trial_get::command,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Table {
    read: Vec<Read>,
    refused: Vec<Refused>,
    unread: Vec<Unread>,
}

/// `read_as` is both the notice the reply carries and the right call it must equal.
#[derive(Deserialize)]
struct Read {
    name: String,
    replay: String,
    /// A source whose copy must be fetched before the call.
    sync: Option<String>,
    tool: String,
    sent: Value,
    read_as: Value,
}

#[derive(Deserialize)]
struct Refused {
    name: String,
    replay: String,
    tool: String,
    sent: Value,
    option: String,
    /// The refusal's own next calls; none where only that they run matters.
    next: Option<Vec<Value>>,
}

/// A call whose gene led to no protein: the reply says that call was not read, and why.
#[derive(Deserialize)]
struct Unread {
    name: String,
    replay: String,
    tool: String,
    sent: Value,
    status: String,
    reason: String,
    next: Vec<Value>,
}

fn table() -> Result<Table, String> {
    serde_json::from_str(include_str!("one_meaning.json")).map_err(|e| e.to_string())
}

/// Calls one server is sent at most, so a slow machine ends each server in time.
const CALLS: usize = 4;

/// One server's recordings and the calls it is sent. A recorded exchange answers once, so calls
/// that read the same source each have their own server.
struct Server<'a> {
    replay: &'a str,
    sync: Option<&'a str>,
    calls: Vec<Value>,
}

/// Each server's replies, in the order of its calls.
fn replies(servers: &[Server<'_>]) -> Result<Vec<Vec<Value>>, String> {
    let share = servers.len().div_ceil(4).max(1);
    std::thread::scope(|scope| {
        let workers: Vec<_> = servers
            .chunks(share)
            .map(|servers| scope.spawn(move || servers.iter().map(answers).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|_| vec![Err("a server's worker stopped".into())])
            })
            .collect()
    })
}

fn answers(server: &Server<'_>) -> Result<Vec<Value>, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"mcp_tool_mode":"typed","mcp_catalog":"full"}))
        .map_err(|e| e.to_string())?;
    let recordings = response_cases::replay(&env, Some(server.replay), None)?;
    let globals = env.globals(recordings.as_deref(), false);
    if let Some(source) = server.sync {
        command(&env, &["sync".into(), source.into()], &globals, 0)?;
    }
    let frames: Vec<_> = server
        .calls
        .iter()
        .enumerate()
        .map(|(id, call)| request(json!(id), "tools/call", call.clone()))
        .collect();
    let replies = exchange_with_globals(&env, &frames, &globals)?;
    (0..frames.len())
        .map(|id| {
            replies
                .iter()
                .find(|reply| reply.get("id") == Some(&json!(id)))
                .and_then(|reply| reply.pointer("/result/structuredContent"))
                .cloned()
                .ok_or_else(|| format!("{:?}: {replies:?}", server.calls.get(id)))
        })
        .collect()
}

pub(super) fn read() -> Result<(), String> {
    let rows = table()?.read;
    let call = |tool: &str, arguments: &Value| json!({"name":tool,"arguments":arguments});
    // Rows often share their right call, which is then asked once.
    let mut asked: Vec<(&str, Value, Option<&str>)> = Vec::new();
    for row in &rows {
        asked.push((&row.replay, call(&row.tool, &row.sent), row.sync.as_deref()));
    }
    for row in &rows {
        let right = (
            row.replay.as_str(),
            call(&row.tool, &row.read_as),
            row.sync.as_deref(),
        );
        if !asked.contains(&right) {
            asked.push(right);
        }
    }
    let servers: Vec<_> = asked
        .iter()
        .map(|(replay, call, sync)| Server {
            replay,
            sync: *sync,
            calls: vec![call.clone()],
        })
        .collect();
    let replies = replies(&servers)?;
    let reply = |replay: &str, call: &Value| {
        asked
            .iter()
            .position(|(at, asked, _)| *at == replay && asked == call)
            .and_then(|at| replies.get(at)?.first())
            .ok_or_else(|| format!("{call} was not asked"))
    };
    let mut wrong = Vec::new();
    for row in &rows {
        let sent = reply(&row.replay, &call(&row.tool, &row.sent))?;
        let right_call = call(&row.tool, &row.read_as);
        let right = reply(&row.replay, &right_call)?;
        let mut unread = sent.clone();
        let said = unread
            .as_object_mut()
            .and_then(|reply| reply.shift_remove("read_as"));
        if said != Some(right_call) {
            wrong.push(format!("{}: read as {said:?}", row.name));
        }
        if right.get("result").is_none()
            || right.get("read_as").is_some()
            || unread.get("result") != right.get("result")
            // A copy fetched for one server says when, so only its result is the same.
            || row.sync.is_none() && without_pools(&unread) != without_pools(right)
        {
            wrong.push(format!("{}: {sent}\nright call: {right}", row.name));
        }
    }
    report(&wrong)
}

/// The reply without its pools, whose names and times are each server's own.
fn without_pools(reply: &Value) -> Value {
    match reply {
        Value::Object(fields) => fields
            .iter()
            .filter(|(key, _)| *key != "pool")
            .map(|(key, value)| (key.clone(), without_pools(value)))
            .collect(),
        Value::Array(items) => items.iter().map(without_pools).collect(),
        value => value.clone(),
    }
}

pub(super) fn refused() -> Result<(), String> {
    let rows = table()?.refused;
    // A refusal reads no source, so rows that share recordings can share a server.
    let mut groups: Vec<(&str, Vec<&Refused>)> = Vec::new();
    for row in &rows {
        match groups
            .iter_mut()
            .find(|(replay, rows)| *replay == row.replay && rows.len() < CALLS)
        {
            Some((_, rows)) => rows.push(row),
            None => groups.push((&row.replay, vec![row])),
        }
    }
    let first: Vec<_> = groups
        .iter()
        .map(|(replay, rows)| Server {
            replay,
            sync: None,
            calls: rows
                .iter()
                .map(|row| json!({"name":row.tool,"arguments":row.sent}))
                .collect(),
        })
        .collect();
    let mut wrong = Vec::new();
    let mut follow = Vec::new();
    for ((replay, rows), replies) in groups.iter().zip(replies(&first)?) {
        let mut calls = Vec::new();
        for (row, reply) in rows.iter().zip(replies) {
            let next = next_calls(&reply);
            if reply.get("status") != Some(&json!("usage"))
                || reply.pointer("/error/option") != Some(&json!(row.option))
                || next.is_empty()
                || row.next.as_ref().is_some_and(|wanted| *wanted != next)
            {
                wrong.push(format!("{}: {reply}", row.name));
            }
            calls.extend(next);
        }
        follow.push(Server {
            replay,
            sync: None,
            calls,
        });
    }
    // The recordings may lack a source's reply. The call itself must be one BioMCP takes.
    for (server, replies) in follow.iter().zip(replies(&follow)?) {
        for (step, reply) in server.calls.iter().zip(replies) {
            if reply.get("status") == Some(&json!("usage")) || reply.get("read_as").is_some() {
                wrong.push(format!("next {step} gave {reply}"));
            }
        }
    }
    report(&wrong)
}

/// A lookup that settles no protein never becomes another action's answer.
pub(super) fn unread() -> Result<(), String> {
    let rows = table()?.unread;
    let servers: Vec<_> = rows
        .iter()
        .map(|row| Server {
            replay: &row.replay,
            sync: None,
            calls: vec![json!({"name":row.tool,"arguments":row.sent})],
        })
        .collect();
    let mut wrong = Vec::new();
    for (row, replies) in rows.iter().zip(replies(&servers)?) {
        let reply = replies.first().ok_or("no reply")?;
        let said = json!({"name":row.tool,"arguments":row.sent,"reason":row.reason});
        if reply.get("status") != Some(&json!(row.status))
            || reply.get("not_read") != Some(&said)
            || reply.get("read_as").is_some()
            || reply.get("result").is_some()
            || next_calls(reply) != row.next
        {
            wrong.push(format!("{}: {reply}", row.name));
        }
    }
    report(&wrong)
}

/// The calls a reply offers.
fn next_calls(reply: &Value) -> Vec<Value> {
    let steps = reply.get("next").and_then(Value::as_array);
    steps
        .into_iter()
        .flatten()
        .map(|step| json!({"name":step["name"],"arguments":step["arguments"]}))
        .collect()
}

fn report(wrong: &[String]) -> Result<(), String> {
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n\n"))
    }
}
