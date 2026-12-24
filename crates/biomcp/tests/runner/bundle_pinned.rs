//! Feature gene-bundle: hosted schedules replace whole bundles and retain the last good copy.
use super::{
    bundle_wait::native_body, configuration::invoke, http::Server, launch::Environment,
    mcp::request, network_stub::Stub,
};
use biomcp_test_support::wait::machine_wait;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{
    fs,
    sync::mpsc,
    time::{Duration, Instant},
};

const OLD_NAME: &str = "ornithine decarboxylase 1";
const NEW_NAME: &str = "Synthetic refreshed gene";
const OLD_DATE: &str = "2026-01-01";
const RETRIEVED: i64 = 1_767_225_600;
const EVENT_LIMIT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scenario {
    Disabled,
    Published,
    Failure,
}

pub(super) fn trials() -> Vec<Trial> {
    [
        ("hosted-past-refresh-states-date", Scenario::Disabled),
        ("hosted-scheduled-publication", Scenario::Published),
        ("hosted-scheduled-failure", Scenario::Failure),
    ]
    .into_iter()
    .map(|(name, scenario)| {
        super::transcript::trial(format!("gene-bundle/{name}"), move || {
            read(scenario).map_err(Into::into)
        })
    })
    .collect()
}

fn read(scenario: Scenario) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let (admitted, admission) = mpsc::channel();
    let (release, held) = mpsc::channel();
    let stub = publisher(scenario, admitted, held)?;
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let mut config = json!({"proxy":format!("http://{}",stub.address),"ca_bundle":ca,
        "disable_sources":["oncokb"],"hosted_bundle_refresh":scenario != Scenario::Disabled,
        "hosted_bundle_start_delay_seconds":1});
    if scenario == Scenario::Failure {
        config
            .as_object_mut()
            .ok_or("hosted test config must be an object")?
            .insert("hosted_bundle_refresh_interval_seconds".into(), json!(2));
    }
    env.config(&config).map_err(|e| e.to_string())?;
    invoke(&env, args(&["get", "gene", "ODC1"]), 0)?;
    expire(&env, scenario)?;
    let mut server = hosted(&env)?;
    let result = match scenario {
        Scenario::Disabled => pinned(&env, &server),
        _ => scheduled(&server, scenario, admission, release),
    };
    let stopped = server.stop();
    let fixture = stub.finish().and_then(|requests| {
        let counted = match scenario {
            Scenario::Disabled => requests.len() == 1,
            Scenario::Published => requests.len() == 2,
            Scenario::Failure => requests.len() >= 3,
        };
        if counted
            && requests.iter().all(|(connect, request)| {
                connect.starts_with("CONNECT storage.googleapis.com:443 ")
                    && request.contains("hgnc_complete_set")
            })
        {
            Ok(())
        } else {
            Err(format!("unexpected publisher requests: {requests:?}"))
        }
    });
    result.and(stopped).and(fixture)
}

fn publisher(
    scenario: Scenario,
    admitted: mpsc::Sender<()>,
    held: mpsc::Receiver<()>,
) -> Result<Stub, String> {
    let replay = super::launch::fixtures().join("replies/gene/gencc");
    let body = native_body(&replay, "hgnc")?;
    let mut downloads = 0;
    let mut replies = 0;
    Stub::for_source_status(
        "storage.googleapis.com",
        "text/tab-separated-values",
        move |_| {
            downloads += 1;
            match (scenario, downloads) {
                (_, 1) => Ok(body.clone()),
                (Scenario::Published, 2) => {
                    admitted.send(()).map_err(|e| e.to_string())?;
                    // Released by the case, or ended when the case drops its sender.
                    held.recv().map_err(|e| e.to_string())?;
                    Ok(body.replace(OLD_NAME, NEW_NAME))
                }
                (Scenario::Failure, _) => Ok(String::new()),
                _ => Err("unexpected bundle download".into()),
            }
        },
        move |_| {
            replies += 1;
            if scenario == Scenario::Failure && replies > 1 {
                403
            } else {
                200
            }
        },
    )
}

fn pinned(env: &Environment, server: &Server) -> Result<(), String> {
    let cli = invoke(env, args(&["--offline", "get", "gene", "ODC1"]), 0)?;
    if notice(checked(&cli, "partial", "stale", OLD_NAME)?).is_some() {
        return Err(format!("the CLI stated a hosted copy date: {cli}"));
    }
    let reply = call(server, &["get", "gene", "ODC1"])?;
    expect_copy(&reply, OLD_NAME, OLD_DATE)
}

fn scheduled(
    server: &Server,
    scenario: Scenario,
    admission: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
) -> Result<(), String> {
    if scenario == Scenario::Published {
        admission
            .recv_timeout(machine_wait(EVENT_LIMIT))
            .map_err(|e| format!("scheduled download: {e}"))?;
        let during = call(server, &["get", "gene", "ODC1"])?;
        expect_copy(&during, OLD_NAME, OLD_DATE)?;
        if during.to_string().contains(NEW_NAME) {
            return Err(format!("read mixed snapshots: {during}"));
        }
        release.send(()).map_err(|e| e.to_string())?;
        event(server, "published")?;
        let after = call(server, &["get", "gene", "ODC1"])?;
        let source = checked(&after, "complete", "ok", NEW_NAME)?;
        if notice(source).is_none_or(|date| date.contains(OLD_DATE))
            || after.to_string().contains(OLD_NAME)
        {
            return Err(format!(
                "new rows and retrieval date were not published together: {after}"
            ));
        }
    } else {
        event(server, "failed")?;
        let after = call(server, &["get", "gene", "ODC1"])?;
        expect_copy(&after, OLD_NAME, OLD_DATE)?;
        // Every initial check is due before this retry, including the seeded exclusions
        // if they were accidentally admitted to the scheduler.
        event(server, "failed")?;
    }
    let refused = call(server, &["sync", "hgnc"])?;
    if refused.pointer("/error/code") != Some(&json!("usage.mcp_unavailable")) {
        return Err(format!("hosted caller could synchronize: {refused}"));
    }
    Ok(())
}

fn event(server: &Server, outcome: &str) -> Result<(), String> {
    let diagnostics = server.diagnostics.lock().map_err(|e| e.to_string())?;
    let end = Instant::now() + machine_wait(EVENT_LIMIT);
    loop {
        let line = diagnostics
            .recv_timeout(end.saturating_duration_since(Instant::now()))
            .map_err(|e| format!("missing {outcome} refresh diagnostic: {e}"))?;
        let Ok(event) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if event.get("event") != Some(&json!("hosted_bundle_refresh")) {
            continue;
        }
        if event.get("outcome") != Some(&json!(outcome))
            || event.get("source") != Some(&json!("hgnc"))
            || event.get("bundle") != Some(&json!("hgnc"))
            || (outcome == "failed"
                && (event.get("reason") != Some(&json!("rejected"))
                    || event.get("http_status") != Some(&json!(403))))
        {
            return Err(format!("unexpected refresh diagnostic: {event}"));
        }
        return Ok(());
    }
}

fn call(server: &Server, words: &[&str]) -> Result<Value, String> {
    let frame = request(
        json!("hosted"),
        "tools/call",
        json!({"name":"biomcp","arguments":{"args":words}}),
    );
    let (_, reply) = server.request_with_headers(
        "POST",
        "/mcp",
        &frame.to_string(),
        "x-biomcp-use: academic\r\n",
    )?;
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or_else(|| format!("missing content: {reply}"))
}

fn expect_copy(reply: &Value, name: &str, date: &str) -> Result<(), String> {
    let source = checked(reply, "complete", "ok", name)?;
    if !notice(source).is_some_and(|message| message.contains(date)) {
        return Err(format!(
            "hosted reply did not state the selected copy date: {reply}"
        ));
    }
    Ok(())
}

/// Hosted mode serves only HTTP: one hosted server in this environment.
pub(super) fn hosted(env: &Environment) -> Result<Server, String> {
    Server::configured_launch(
        "127.0.0.1:0",
        None,
        None,
        None,
        None,
        &["--hosted".into()],
        |_, args| env.command(env!("CARGO_BIN_EXE_biomcp"), args),
    )
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.into()).collect()
}

fn checked<'a>(
    value: &'a Value,
    status: &str,
    state: &str,
    name: &str,
) -> Result<&'a Value, String> {
    let hgnc = value
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|sources| {
            sources
                .iter()
                .find(|source| source.get("source") == Some(&json!("hgnc")))
        })
        .ok_or_else(|| format!("missing HGNC outcome: {value}"))?;
    if value.get("status") != Some(&json!(status)) || hgnc.get("state") != Some(&json!(state)) {
        return Err(format!("expected {status} with HGNC {state}: {value}"));
    }
    if !value.to_string().contains(name) {
        return Err(format!("stored rows missing: {value}"));
    }
    Ok(hgnc)
}

fn notice(hgnc: &Value) -> Option<&str> {
    hgnc.get("notices")?
        .as_array()?
        .iter()
        .filter_map(|notice| notice.get("message").and_then(Value::as_str))
        .find(|message| message.starts_with("Local copy retrieved"))
}

fn expire(env: &Environment, scenario: Scenario) -> Result<(), String> {
    let store = super::bundle_sync::database(env)?;
    // Updating a bundle row clears its content row, so restore it with a fixed date.
    let revisions: Vec<(String, String)> = store
        .prepare("SELECT name,revision FROM bundle_content")
        .and_then(|mut rows| {
            rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect()
        })
        .map_err(|e| e.to_string())?;
    if revisions.is_empty() {
        return Err("seeded bundle has no retrieval date".into());
    }
    // For the failure case the source's seven-day validity still holds. The shorter
    // configured interval alone makes the copy due for the first failed refresh.
    let freshness = if scenario == Scenario::Failure {
        7 * 86400 - 3
    } else {
        -1
    };
    store
        .execute("UPDATE bundle SET fresh_until=unixepoch()+?1", [freshness])
        .map_err(|e| e.to_string())?;
    for (name, revision) in revisions {
        store
            .execute(
                "INSERT INTO bundle_content VALUES(?1,?2,?3)",
                rusqlite::params![name, revision, RETRIEVED],
            )
            .map_err(|e| e.to_string())?;
    }
    if scenario == Scenario::Failure {
        store
            .execute_batch(
                "INSERT INTO bundle(name,bytes,rows,fresh_until) VALUES
             ('ddinter',1,1,0),('who-pq',1,1,0),('who-ivd',1,1,0)",
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
