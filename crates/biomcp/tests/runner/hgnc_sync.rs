//! Public CLI regressions use fresh homes and a held CONNECT to stop a real sync.
use super::{
    bundle_wait::wait_for_reader, configuration::invoke, launch::Environment, network_stub::Stub,
};
use crate::runner::transcript::trial as transcript_trial;
use biomcp_test_support::wait::machine_wait;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{
    fs,
    net::{TcpListener, TcpStream},
    process::{Child, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

type Check = Result<(), String>;
pub(super) fn live_trials() -> [Trial; 2] {
    [
        transcript_trial("cache-resilience/hgnc-trials-during-live-sync", || {
            live().map_err(Into::into)
        }),
        transcript_trial("gene-bundle/hgnc-record-downloads-once-per-command", || {
            record().map_err(Into::into)
        }),
    ]
}
fn record() -> Check {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let peer = Stub::new()?;
    configure(&env, &peer)?;
    for (directory, fresh) in [("first-recording", false), ("second-recording", true)] {
        let capture = env.root().join(directory);
        let mut args = vec!["--record".into(), capture.to_string_lossy().into_owned()];
        args.extend(["search", "gene", "KRAS"].map(str::to_owned));
        if fresh {
            args.push("--fresh".into());
        }
        let reply = invoke(&env, args.clone(), 0)?;
        let status = reply
            .get("status")
            .and_then(Value::as_str)
            .ok_or("recorded gene search has no status")?;
        let result = reply
            .get("result")
            .ok_or("recorded gene search has no result")?;
        if result.pointer("/items/0/hgnc_id") != Some(&json!("HGNC:6407")) {
            return Err(format!("recorded gene search failed: {reply}"));
        }
        *args.first_mut().ok_or("missing recording mode")? = "--replay".into();
        let replay = invoke(&env, args, 0)?;
        let replay_status = replay.get("status").and_then(Value::as_str);
        if replay_status != Some(status) || replay.get("result") != Some(result) {
            return Err(format!("replayed gene search differs: {replay}"));
        }
    }
    let requests = peer.finish()?;
    if requests.len() != 2
        || requests
            .iter()
            .any(|(_, request)| !request.contains("hgnc_complete_set"))
    {
        return Err(format!(
            "expected one complete-set request per search: {requests:?}"
        ));
    }
    Ok(())
}
tool_only! {
    pub(super) fn trials() -> Vec<Trial> {
        vec![
            transcript_trial("cache-resilience/hgnc-trials-after-killed-sync", || {
                abandoned().map_err(Into::into)
            }),
            transcript_trial(
                "cache-resilience/hgnc-first-snapshot-wait-is-bounded",
                || bounded().map_err(Into::into),
            ),
            transcript_trial("cache-resilience/hgnc-first-snapshot-recovers", || {
                first().map_err(Into::into)
            }),
        ]
    }
}
fn stub(env: &Environment) -> Result<Stub, String> {
    let capture = super::launch::fixtures().join("replies/trial/gene/hgnc");
    let mut bodies = Vec::new();
    for file in fs::read_dir(capture).map_err(|e| e.to_string())? {
        let record: Value = serde_json::from_slice(
            &fs::read(file.map_err(|e| e.to_string())?.path()).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        bodies.push((
            record
                .get("url")
                .and_then(Value::as_str)
                .ok_or("HGNC URL")?
                .ends_with("withdrawn.txt"),
            record
                .pointer("/exchanges/0/body/value")
                .and_then(Value::as_str)
                .ok_or("HGNC body")?
                .to_owned(),
        ));
    }
    let stub = Stub::for_sources(
        &["storage.googleapis.com", "clinicaltrials.gov"],
        |r| {
            if r.contains("/api/v2/") {
                "application/json"
            } else {
                "text/tab-separated-values"
            }
        },
        move |r| {
            if r.contains("/api/v2/version") {
                return Ok(r#"{"dataTimestamp":"2026-10-30T00:00:00Z"}"#.into());
            }
            if r.contains("/api/v2/studies") {
                return Ok(r#"{"studies":[],"totalCount":0}"#.into());
            }
            bodies
                .iter()
                .find(|(withdrawn, _)| *withdrawn == r.contains("withdrawn.txt"))
                .map(|(_, body)| body.clone())
                .ok_or("missing HGNC capture".into())
        },
    )?;
    configure(env, &stub)?;
    Ok(stub)
}
fn configure(env: &Environment, stub: &Stub) -> Check {
    stub.retain(env.shared_root());
    let cert = env.root().join("ca.pem");
    fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"proxy":format!("http://{}",stub.address),"ca_bundle":cert}))
        .map_err(|e| e.to_string())
}
fn args(phase: &str, fresh: bool) -> Vec<String> {
    let mut args: Vec<String> = ["search", "trial", "--gene", "BRAF", "--phase", phase]
        .into_iter()
        .map(str::to_owned)
        .collect();
    if fresh {
        args.push("--fresh".into());
    }
    args
}
fn trial(env: &Environment, phase: &str) -> Check {
    complete(invoke(env, args(phase, true), 0)?)
}
fn complete(out: Value) -> Check {
    if out.get("status") != Some(&json!("complete")) {
        return Err(format!("gene trial search failed: {out}"));
    }
    Ok(())
}
struct Pending {
    child: Child,
    _socket: TcpStream,
}
impl Pending {
    fn start(env: &Environment) -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        env.config(
            &json!({"proxy":format!("http://{}",listener.local_addr().map_err(|e|e.to_string())?)}),
        )
        .map_err(|e| e.to_string())?;
        let mut child = env
            .command(
                env!("CARGO_BIN_EXE_biomcp"),
                &["sync".into(), "hgnc".into()],
            )
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let end = Instant::now() + machine_wait(Duration::from_secs(15));
        loop {
            match listener.accept() {
                Ok((socket, _)) => {
                    return Ok(Self {
                        child,
                        _socket: socket,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                    if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                        return Err(format!("sync exited before CONNECT: {status}"));
                    }
                    std::thread::park_timeout(Duration::from_millis(1));
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("held sync watchdog: {e}"));
                }
            }
        }
    }
    fn kill(&mut self) -> Check {
        self.child.kill().map_err(|e| e.to_string())?;
        self.child.wait().map_err(|e| e.to_string())?;
        Ok(())
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn database(env: &Environment) -> Result<rusqlite::Connection, String> {
    let dir = env.root().join("cache/biomcp");
    let path = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "sqlite"))
        .ok_or("cache missing")?;
    rusqlite::Connection::open(path).map_err(|e| e.to_string())
}
fn live() -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let peer = stub(&env)?;
    trial(&env, "2")?;
    let mut pending = Pending::start(&env)?;
    configure(&env, &peer)?;
    let db = database(&env)?;
    let holder: String = db
        .query_row(
            "SELECT holder FROM bundle_sync WHERE name='hgnc'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    complete(invoke(&env, args("3", false), 0)?)?;
    if pending
        .child
        .try_wait()
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err("publisher ended before ordinary reader completed".into());
    }
    let current: String = db
        .query_row(
            "SELECT holder FROM bundle_sync WHERE name='hgnc'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if current != holder {
        return Err("reader stole active sync".into());
    }
    fresh_wait(&env, &mut pending)?;
    peer.finish()?;
    Ok(())
}
fn fresh_wait(env: &Environment, pending: &mut Pending) -> Check {
    let observations = env.root().join("fresh-observations.jsonl");
    std::thread::scope(|scope| {
        let (done, completion) = mpsc::channel();
        let destination = &observations;
        scope.spawn(move || {
            let mut args = args("4", true);
            args.extend(["--observe".into(), destination.to_string_lossy().into()]);
            let _ = done.send(invoke(env, args, 0));
        });
        let waiting = wait_for_reader(&observations, &completion);
        // Stop only after actual wait admission (or failure), then recover fresh.
        pending.kill()?;
        waiting?;
        complete(
            completion
                .recv_timeout(machine_wait(Duration::from_secs(15)))
                .map_err(|e| e.to_string())??,
        )
    })
}
tool_only! {
    fn abandoned() -> Check {
        let env = Environment::new().map_err(|e| e.to_string())?;
        let peer = stub(&env)?;
        trial(&env, "2")?;
        let mut pending = Pending::start(&env)?;
        pending.kill()?;
        configure(&env, &peer)?;
        trial(&env, "3")?;
        peer.finish()?;
        Ok(())
    }
    fn first() -> Check {
        let env = Environment::new().map_err(|e| e.to_string())?;
        let mut pending = Pending::start(&env)?;
        let peer = stub(&env)?;
        let diagnostic = env.root().join("sqlite-errors.jsonl");
        fs::write(&diagnostic, []).map_err(|e| e.to_string())?;
        let failure = |stage: &str, detail: String| {
            format!(
                "first snapshot {stage}: {detail}; SQLite diagnostics: {}",
                fs::read_to_string(&diagnostic).unwrap_or_default()
            )
        };
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args("2", true));
        command.env(biomcp_fetch::SQLITE_DIAGNOSTICS, &diagnostic);
        let child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| failure("spawn failed", e.to_string()))?;
        pending
            .kill()
            .map_err(|e| failure("publisher stop failed", e))?;
        let output = command
            .wait_with_output(child)
            .map_err(|e| failure("wait failed", e.to_string()))?;
        if !output.status.success() || !output.stderr.is_empty() {
            return Err(failure(
                "failed",
                format!(
                    "{}; stderr: {}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                ),
            ));
        }
        let result: Value = serde_json::from_slice(&output.stdout)
            .map_err(|e| failure("JSON failed", e.to_string()))?;
        if result.get("status") != Some(&json!("complete")) {
            return Err(failure("did not recover completely", result.to_string()));
        }
        peer.finish()?;
        Ok(())
    }

    // A first snapshot is being published and another owner holds the cache for
    // the whole read, so every step finds the store busy until the budget ends.
    // Host speed changes only how long that takes, never where the read stops.
    fn bounded() -> Check {
        use biomcp_fetch::{Fetch, FetchConfig, Secret};
        let env = Environment::new().map_err(|e| e.to_string())?;
        let _pending = Pending::start(&env)?;
        let db = database(&env)?;
        let path: String = db
            .query_row("PRAGMA database_list", [], |r| r.get(2))
            .map_err(|e| e.to_string())?;
        let fetch = Fetch::open(FetchConfig {
            cache: Some(path.into()),
            cache_owners: vec![biomcp_query::store::OWNER],
            proxy: Some(Secret::new("http://127.0.0.1:9")),
            ..Default::default()
        })
        .map_err(|e| e.to_string())?;
        let request = biomcp_types::Request::GetGene(
            biomcp_types::GeneGet::new(Box::new(["BRAF"
                .parse()
                .map_err(|e: biodata::Error| e.to_string())?]))
            .map_err(|e| e.to_string())?,
        );
        let access = fetch.cache_access().map_err(|e| e.to_string())?;
        let (done, completion) = mpsc::channel();
        let result = std::thread::scope(|scope| {
            access
                .admit(fetch.deadline(machine_wait(Duration::from_secs(60))), |_| {
                    scope.spawn(|| {
                        let _ = done.send(biomcp_query::run(
                            &biomcp_query::Ctx {
                                fetch: &fetch,
                                budget: Duration::from_millis(200),
                                ncbi_email: None,
                                fresh: false,
                                drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
                                drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
                                label_bytes: biomcp_query::LABEL_BYTES,
                                trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
                                fit_deadline: biomcp_query::FIT_DEADLINE,
                            },
                            &request,
                        ));
                    });
                    // A watchdog only: the read ends with its own short budget.
                    Ok(completion.recv_timeout(machine_wait(Duration::from_secs(30))))
                })
                .map_err(|e| e.to_string())
        })?
        .map_err(|e| format!("busy read did not answer: {e}"))?;
        if !result.sources.iter().any(|source| {
            source.source == biomcp_types::Source::Hgnc
                && source.reason == Some(biomcp_types::Reason::DeadlineExceeded)
        }) {
            return Err(format!("busy first snapshot did not name why: {result:?}"));
        }
        Ok(())
    }
}
