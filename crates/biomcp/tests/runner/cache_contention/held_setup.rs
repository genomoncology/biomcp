//! Feature cache-resilience: a cache another BioMCP process holds says busy and to retry (1504).
use super::super::{launch::Environment, mcp::request, publication::Peer, schema::Registry};
use biomcp_test_support::wait::machine_wait;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const BUSY: &str = "another BioMCP process is using the cache. Retry shortly.";

// The test holds the cache's setup lock as another BioMCP process setting it up would, and
// never lets go, so every open spends its whole wait. A one-second command budget keeps the
// CLI and MCP waits short; the fetch tests prove the wait comes out of that budget.
pub(super) fn held() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"command_timeout_seconds": 1}))
        .map_err(|e| e.to_string())?;
    let args: Vec<String> = ["--offline", "health"].map(str::to_owned).to_vec();
    let first = run(&env, &args)?;
    if first.status.code() != Some(0) {
        return Err(format!("first open failed: {first:?}"));
    }
    let lock = setup_lock(&env)?;
    lock.lock().map_err(|e| e.to_string())?;
    let held = run(&env, &args)?;
    let stderr = String::from_utf8_lossy(&held.stderr);
    let cli: Value = serde_json::from_slice(&held.stdout).map_err(|e| e.to_string())?;
    Registry::embedded()?.validate(&cli, &args, false)?;
    if held.status.code() != Some(5)
        || !busy(&cli)
        || stderr.trim_end() != format!("biomcp: local.failure: {BUSY}")
    {
        return Err(format!("CLI hid the held cache: {cli}; stderr: {stderr}"));
    }
    let mut peer = Peer::with_globals(&env, &[])?;
    peer.send(&request(
        json!(1),
        "tools/call",
        json!({"name":"biomcp","arguments":{"args":["health","--offline"]}}),
    ))?;
    let reply = peer.next()?;
    let content = reply
        .pointer("/result/structuredContent")
        .ok_or("content missing")?;
    if reply.pointer("/result/isError") != Some(&json!(true)) || !busy(content) {
        return Err(format!("MCP hid the held cache: {reply}"));
    }
    drop(lock);
    Ok(())
}

// A server that started while the setup lock was held reopens the cache on each call. The
// calls share one reopen lock, so each must wait only for what is left of its own call:
// together they take about one budget, where a full wait each would take one budget per call.
pub(super) fn calls() -> Result<(), String> {
    const CALLS: u64 = 5;
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"command_timeout_seconds": 2}))
        .map_err(|e| e.to_string())?;
    let args: Vec<String> = ["--offline", "health"].map(str::to_owned).to_vec();
    if run(&env, &args)?.status.code() != Some(0) {
        return Err("first open failed".into());
    }
    let lock = setup_lock(&env)?;
    lock.lock().map_err(|e| e.to_string())?;
    let mut peer = Peer::with_globals(&env, &[])?;
    let call = |id: u64| {
        request(
            json!(id),
            "tools/call",
            json!({"name":"biomcp","arguments":{"args":["health","--offline"]}}),
        )
    };
    // One call first, so the server is reading requests before the clock starts.
    peer.send(&call(0))?;
    peer.next()?;
    let started = Instant::now();
    for id in 1..=CALLS {
        peer.send(&call(id))?;
    }
    for _ in 1..=CALLS {
        let reply = peer.next()?;
        let content = reply.pointer("/result/structuredContent");
        if !content.is_some_and(busy) {
            return Err(format!("MCP hid the held cache: {reply}"));
        }
    }
    let elapsed = started.elapsed();
    let limit = Duration::from_secs(2) + machine_wait(Duration::from_secs(2));
    if elapsed > limit {
        return Err(format!(
            "{CALLS} calls took {elapsed:?}, past one 2 s call budget and {limit:?} in all"
        ));
    }
    drop(lock);
    Ok(())
}

fn busy(reply: &Value) -> bool {
    reply.pointer("/error/code") == Some(&json!("local.failure"))
        && reply.pointer("/error/message") == Some(&json!(BUSY))
        && reply.get("local_error") == Some(&json!("busy"))
}

fn run(env: &Environment, args: &[String]) -> Result<std::process::Output, String> {
    env.command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|e| e.to_string())
}

// The first open left its setup lock file beside the cache file.
fn setup_lock(env: &Environment) -> Result<std::fs::File, String> {
    let folder = env.root().join("cache/biomcp");
    let mut locks = std::fs::read_dir(&folder)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "open-lock")
        });
    let path = locks.next().ok_or("no setup lock beside the cache")?;
    std::fs::File::options()
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())
}
