//! Bundle contracts through the public transport boundary.
#![expect(
    clippy::unwrap_used,
    clippy::disallowed_methods,
    reason = "Fixture failures fail the contract"
)]
use biomcp_fetch::Input;
use biomcp_test_support::wait::machine_wait;

use biomcp_test_support::environment as child_environment;
const OFFLINE_WAIT: Duration = Duration::from_secs(1);
const BUNDLE_READ_WAIT: Duration = Duration::from_secs(5);
const CAPTURE_WAIT: Duration = Duration::from_secs(30);

use crate::support;
use biomcp_fetch::{
    Bundle, Fetch, FetchConfig, Find, Freshness, KeyKind, KeyUse, Keys, Quota, Rate, Row,
    RowFormat, ScheduledBundle, ScheduledRefresh, SourceKey,
};
use serde::Deserialize;
use std::{marker::PhantomData, num::NonZeroU32, time::Duration};
#[derive(Debug, Deserialize)]
struct Gene {
    symbol: String,
    band: String,
    name: String,
}
impl Row for Gene {
    fn keys(&self) -> Keys {
        Keys {
            exact: vec![
                (KeyKind::Symbol, self.symbol.clone().into()),
                (KeyKind::Band, self.band.clone().into()),
            ],
            words: vec![self.name.clone().into()],
        }
    }
}
const QUOTA: Quota = Quota::new(
    SourceKey::declare("bundle-contract"),
    Rate::per_second(1000),
    None,
    4,
);
fn declared(server: &support::Server) -> Bundle<Gene> {
    Bundle {
        spec: server.spec(&QUOTA, KeyUse::None),
        name: "genes",
        path: "/genes",
        format: RowFormat::Tsv,
        fresh: Freshness::Days(1),
        row: PhantomData,
    }
}
const TSV: &str = "symbol\tband\tname\nBRAF\t9p21.1\t\"B raf kinase\"\n";
fn cached(path: &std::path::Path) -> Fetch {
    Fetch::open(FetchConfig {
        cache: Some(path.to_owned()),
        ..Default::default()
    })
    .unwrap()
}
fn sync_reply(
    fetch: &Fetch,
    bundle: &Bundle<Gene>,
    server: &support::Server,
    status: u16,
    headers: &str,
    body: &str,
) -> Result<biomcp_fetch::BundleInfo, biomcp_fetch::RequestError> {
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync(bundle));
        server.next().respond(status, headers, body);
        call.join().unwrap()
    })
}
#[test]
fn nonpositive_declarations_do_not_start_refresh_work() {
    // The scheduler reports skipped bundles on the process's stderr.
    let environment = child_environment::new().unwrap();
    let output =
        child_environment::command(&std::env::current_exe().unwrap(), environment.path(), &[])
            .args([
                "--exact",
                "bundle::nonpositive_declarations_child",
                "--nocapture",
            ])
            .env("NONPOSITIVE_CHILD", "1")
            .output()
            .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let skipped = stderr
        .lines()
        .filter(|line| {
            serde_json::from_str::<serde_json::Value>(line).is_ok_and(|event| {
                event["outcome"] == "skipped"
                    && event["bundle"] == "genes"
                    && event["reason"] == "no-refresh-period"
            })
        })
        .count();
    assert_eq!(skipped, 2, "{stderr}");
}
#[test]
fn nonpositive_declarations_child() {
    if std::env::var_os("NONPOSITIVE_CHILD").is_none() {
        return;
    }
    for (fresh, interval) in [
        (Freshness::Days(0), None),
        (Freshness::Never, Some(Duration::from_secs(10))),
    ] {
        let server = support::Server::new();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.sqlite");
        let fetch = Fetch::open(FetchConfig {
            cache: Some(path.clone()),
            hosted_bundle_start_delay_seconds: NonZeroU32::MIN,
            ..Default::default()
        })
        .unwrap();
        let mut excluded = declared(&server);
        let mut active = declared(&server);
        active.name = "active";
        active.path = "/active";
        for bundle in [&excluded, &active] {
            sync_reply(&fetch, bundle, &server, 200, "", TSV).unwrap();
        }
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute("UPDATE bundle SET fresh_until=0", [])
            .unwrap();
        excluded.fresh = fresh;

        let bundles: [&'static dyn ScheduledBundle; 2] =
            [Box::leak(Box::new(excluded)), Box::leak(Box::new(active))];
        let _scheduler = ScheduledRefresh::start(&fetch, bundles.into_iter(), interval).unwrap();
        let request = server.next();
        assert!(
            request.text.starts_with("GET /active "),
            "scheduled a nonpositive declaration: {}",
            request.text
        );
        request.respond(200, "", TSV);
    }
}

#[test]
fn missing_bundle_recheck_uses_the_configured_delay() {
    let server = support::Server::new();
    let dir = tempfile::tempdir().unwrap();
    let bundle = declared(&server);
    let config = || FetchConfig {
        cache: Some(dir.path().join("cache.sqlite")),
        ..FetchConfig::default()
    };
    let fetch = Fetch::open(config()).unwrap();
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(60));
    assert!(
        result.unwrap().is_none(),
        "first reads should acquire missing bundles"
    );

    let fetch = Fetch::open(FetchConfig {
        hosted_bundle_recheck_seconds: NonZeroU32::MIN,
        ..config()
    })
    .unwrap();
    let (delay, result) = bundle.refresh_if_due(&fetch, None);
    assert_eq!(delay, Duration::from_secs(1));
    assert!(
        result.unwrap().is_none(),
        "first reads should acquire missing bundles"
    );
}

#[test]
fn source_failure_retains_stale_rows_but_local_errors_do_not() {
    let server = support::Server::new();
    let b = declared(&server);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let f = cached(&path);
    sync_reply(&f, &b, &server, 200, "", TSV).unwrap();
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute("UPDATE bundle SET fresh_until=0", []).unwrap();
    let leg = f.leg(b.spec, f.deadline(machine_wait(BUNDLE_READ_WAIT)));
    std::thread::scope(|scope| {
        let call = scope.spawn(|| leg.rows(&b, Find::Exact(KeyKind::Symbol, "BRAF")));
        for _ in 0..3 {
            server.next().respond(500, "", "");
        }
        assert_eq!(call.join().unwrap().unwrap().len(), 1);
    });
    let report = leg.finish();
    assert!(report.stale);
    assert_eq!(report.failures[0].status, Some(500));
    db.execute_batch("UPDATE bundle SET fresh_until=2147483647; DROP TABLE bundle_key")
        .unwrap();
    assert!(matches!(
        f.leg(b.spec, f.deadline(machine_wait(OFFLINE_WAIT)))
            .rows(&b, Find::Exact(KeyKind::Symbol, "BRAF")),
        Err(biomcp_fetch::RequestError::Cache(_))
    ));
}
#[path = "bundle/recorded.rs"]
mod recorded;

#[test]
fn recording_replay_replaces_warm_case_rows_once_and_ignores_user_cache() {
    let server = support::Server::new();
    let b = declared(&server);
    let dir = tempfile::tempdir().unwrap();
    let capture = dir.path().join("recordings");
    let path = dir.path().join("live.sqlite");
    let initial = cached(&path);
    sync_reply(&initial, &b, &server, 200, "", TSV).unwrap();
    let record = Fetch::open(FetchConfig {
        cache: Some(path.clone()),
        mode: biomcp_fetch::Mode::Record {
            dir: capture.clone(),
        },
        ..Default::default()
    })
    .unwrap();
    recorded::record_while_cache_refreshes(&server, &b, &initial, &record);
    drop(record);
    let case = biomcp_fetch::ReplayCache::temporary().unwrap();
    let recording = recording_path(&capture);
    for round in 0..2 {
        if round == 1 {
            replace_recorded_body(&recording, TSV);
        }
        let replay = Fetch::open(FetchConfig {
            cache: Some(dir.path().join("must-not-exist.sqlite")),
            mode: biomcp_fetch::Mode::Replay {
                dir: capture.clone(),
            },
            replay_cache: Some(case.clone()),
            ..Default::default()
        })
        .unwrap();
        let leg = replay.leg(b.spec, replay.deadline(machine_wait(BUNDLE_READ_WAIT)));
        let (present, absent) = if round == 0 {
            ("NEW", "BRAF")
        } else {
            ("BRAF", "NEW")
        };
        assert_eq!(
            leg.rows(&b, Find::Exact(KeyKind::Symbol, present))
                .unwrap()
                .len(),
            1
        );
        assert!(
            leg.rows(&b, Find::Exact(KeyKind::Symbol, absent))
                .unwrap()
                .is_empty()
        );
        assert!(!dir.path().join("must-not-exist.sqlite").exists());
    }
    let offline = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Offline,
        replay_cache: Some(case),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        offline
            .leg(b.spec, offline.deadline(machine_wait(OFFLINE_WAIT)))
            .rows(&b, Find::Prefix(KeyKind::Symbol, ""))
            .unwrap()
            .len(),
        1
    );
    assert!(server.requests.try_recv().is_err());
}

struct Child {
    process: std::process::Child,
    _environment: tempfile::TempDir,
}
impl Child {
    fn start(path: &std::path::Path, base: &str, expected: &str) -> Self {
        let environment = child_environment::new().unwrap();
        let mut command =
            child_environment::command(&std::env::current_exe().unwrap(), environment.path(), &[]);
        command
            .args(["--exact", "bundle::bundle_sync_child", "--nocapture"])
            .env("BUNDLE_PATH", path)
            .env("BUNDLE_BASE", base)
            .env("BUNDLE_EXPECTED", expected)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        Self {
            process: command.spawn().unwrap(),
            _environment: environment,
        }
    }
    fn finish(&mut self) {
        let end = std::time::Instant::now() + machine_wait(Duration::from_secs(15));
        loop {
            if let Some(status) = self.process.try_wait().unwrap() {
                let mut output = String::new();
                use std::io::Read;
                self.process
                    .stdout
                    .take()
                    .unwrap()
                    .read_to_string(&mut output)
                    .unwrap();
                self.process
                    .stderr
                    .take()
                    .unwrap()
                    .read_to_string(&mut output)
                    .unwrap();
                assert!(status.success(), "{output}");
                // A filter that matches no test exits 0 (1454).
                assert!(output.contains(" 1 passed"), "child ran no test: {output}");
                break;
            }
            assert!(std::time::Instant::now() < end, "bundle child stalled");
            std::thread::park_timeout(Duration::from_millis(1));
        }
    }
}
impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
#[test]
fn bundle_sync_child() {
    let Ok(path) = std::env::var("BUNDLE_PATH") else {
        return;
    };
    let base = Box::leak(std::env::var("BUNDLE_BASE").unwrap().into_boxed_str());
    let spec = Box::leak(Box::new(biomcp_fetch::SourceSpec {
        destinations: biomcp_fetch::Destinations::Primary,
        user_agent: None,
        terms: biomcp_fetch::Terms {
            name: "Synthetic test data",
            url: "https://example.test/terms",
            usage: biomcp_types::Use::Open,
        },
        base,
        source: biomcp_types::Source::PubMed,
        key: KeyUse::None,
        quota: &QUOTA,
        deadline: machine_wait(Duration::from_secs(10)),
        command_budget: None,
    }));
    let b = Bundle::<Gene> {
        spec,
        name: "genes",
        path: "/genes",
        format: RowFormat::Tsv,
        fresh: Freshness::Days(1),
        row: PhantomData,
    };
    let f = cached(std::path::Path::new(&path));
    let result = f.sync(&b);
    if std::env::var("BUNDLE_EXPECTED").unwrap() == "syncing" {
        assert!(
            matches!(result,Err(biomcp_fetch::RequestError::Source(e)) if e.reason==biomcp_types::Reason::Syncing)
        );
    } else {
        assert_eq!(result.unwrap().rows, 1);
    }
}
#[test]
fn independent_holders_contend_and_takeover_fences_the_old_publisher() {
    let server = support::Server::<()>::new();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let _ = cached(&path);
    let mut old = Child::start(&path, server.base, "syncing");
    let old_request = server.next();
    let mut contender = Child::start(&path, server.base, "syncing");
    contender.finish();
    assert!(server.requests.try_recv().is_err());
    let db = rusqlite::Connection::open(&path).unwrap();
    let old_path: String = db
        .query_row("SELECT part FROM bundle_sync", [], |r| r.get(0))
        .unwrap();
    db.execute("UPDATE bundle_sync SET lease_until=0", [])
        .unwrap();
    let mut successor = Child::start(&path, server.base, "ok");
    let next_request = server.next();
    let successor_path: String = db
        .query_row("SELECT part FROM bundle_sync", [], |r| r.get(0))
        .unwrap();
    assert_ne!(old_path, successor_path);
    old_request.respond(200, "ETag: \"old\"\r\n", TSV);
    old.finish();
    assert!(std::path::Path::new(&successor_path).exists());
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM bundle_sync WHERE holder IS NOT NULL",
            [],
            |r| r.get::<_, u32>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM bundle_row", [], |r| r
            .get::<_, u32>(0))
            .unwrap(),
        0
    );
    next_request.respond(200, "ETag: \"new\"\r\n", TSV);
    successor.finish();
    assert_eq!(
        db.query_row("SELECT etag FROM bundle", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "\"new\""
    );
    assert!(!std::path::Path::new(&old_path).exists());
}
#[test]
fn bundle_source_and_storage_boundaries_are_checked_before_requests() {
    let server = support::Server::<()>::new();
    let b = declared(&server);
    let foreign = declared(&server);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let f = cached(&path);
    assert!(matches!(f.leg(foreign.spec,
f.deadline(machine_wait(OFFLINE_WAIT))).rows(&b,
Find::Words("x")),
Err(biomcp_fetch::RequestError::Source(e)) if e.reason==biomcp_types::Reason::Rejected));
    assert!(matches!(f.leg(b.spec,
f.deadline(Duration::ZERO)).rows(&b,
Find::Words("x")),
Err(biomcp_fetch::RequestError::Source(e)) if e.reason==biomcp_types::Reason::DeadlineExceeded));
    let uncached = Fetch::open(FetchConfig::default()).unwrap();
    assert!(matches!(
        uncached.sync(&b),
        Err(biomcp_fetch::RequestError::Cache(_))
    ));
    let offline = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Offline,
        ..Default::default()
    })
    .unwrap();
    assert!(
        matches!(offline.sync(&b),Err(biomcp_fetch::RequestError::Source(e)) if e.reason==biomcp_types::Reason::Offline)
    );
    assert!(matches!(offline.leg(b.spec,
offline.deadline(machine_wait(OFFLINE_WAIT))).rows(&b,
Find::Words("x")),
Err(biomcp_fetch::RequestError::Source(e)) if e.reason==biomcp_types::Reason::Offline));
    assert!(server.requests.try_recv().is_err());
}
#[test]
// A body larger than the prior recording-file cap round-trips through record and replay.
fn release_large_bundle_capture_round_trips() {
    let server = support::Server::new();
    let b = declared(&server);
    let dir = tempfile::tempdir().unwrap();
    let capture = dir.path().join("recordings");
    let body = format!(
        "symbol\tband\tname\nBRAF\t9p\t{}\n",
        "x".repeat(17 * 1024 * 1024)
    );
    let record = Fetch::open(FetchConfig {
        cache: Some(dir.path().join("cache.sqlite")),
        mode: biomcp_fetch::Mode::Record {
            dir: capture.clone(),
        },
        max_body: 64,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        sync_reply(&record, &b, &server, 200, "", &body)
            .unwrap()
            .bytes,
        body.len() as u64
    );
    drop(record);
    let replay = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Replay { dir: capture },
        max_body: 64,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(replay.sync(&b).unwrap().bytes, body.len() as u64);
    // A larger ordinary response limit does not grant the bundle recording cap.
    let ordinary = Fetch::open(FetchConfig {
        mode: biomcp_fetch::Mode::Replay {
            dir: dir.path().join("recordings"),
        },
        max_body: biomcp_fetch::MAX_BUNDLE_BYTES,
        ..Default::default()
    })
    .unwrap();
    ordinary.sync(&b).unwrap();
    assert!(matches!(
        ordinary
            .leg(b.spec, ordinary.deadline(machine_wait(BUNDLE_READ_WAIT)))
            .call(
                &b.spec.get(b.path),
                Input::Params(&[]),
                biomcp_fetch::Read::<support::Answer>::json()
            )
            .map(|received| received.value),
        Err(biomcp_fetch::RequestError::Recording(
            biomcp_fetch::RecordError::Limit
        ))
    ));
}

fn recording_path(dir: &std::path::Path) -> std::path::PathBuf {
    let source = std::fs::read_dir(dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::read_dir(source)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
}
fn replace_recorded_body(path: &std::path::Path, body: &str) {
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    *value.pointer_mut("/exchanges/0/body/value").unwrap() = body.into();
    std::fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
}

#[path = "bundle/download.rs"]
mod download;
#[path = "bundle/rows.rs"]
mod rows;

#[path = "bundle/native.rs"]
mod native;

#[path = "bundle/rejections.rs"]
mod rejections;

#[path = "bundle/renewal.rs"]
mod renewal;

#[path = "bundle/resume.rs"]
mod resume;

#[path = "bundle/set_record.rs"]
mod set_record;

#[path = "bundle/shutdown.rs"]
mod shutdown;

#[path = "bundle/streamed.rs"]
mod streamed;

/// A sync and its own follow-up read run on the configured sync limit, not the source's
/// request deadline (0951). Replay time is frozen, so the remaining budgets are exact.
#[test]
fn sync_leg_follows_the_configured_limit() {
    let spec = Box::leak(Box::new(biomcp_fetch::SourceSpec {
        destinations: biomcp_fetch::Destinations::Primary,
        user_agent: None,
        terms: biomcp_fetch::Terms {
            name: "Synthetic test data",
            url: "https://example.test/terms",
            usage: biomcp_types::Use::Open,
        },
        base: "https://example.test",
        source: biomcp_types::Source::Gtr,
        key: KeyUse::None,
        quota: &QUOTA,
        deadline: Duration::from_secs(15),
        command_budget: None,
    }));
    let dir = tempfile::tempdir().unwrap();
    for (limit, expected) in [(600, 600), (1, 1)] {
        let f = Fetch::open(FetchConfig {
            mode: biomcp_fetch::Mode::Replay {
                dir: dir.path().into(),
            },
            sync_budget: Duration::from_secs(limit),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(f.sync_budget(), Duration::from_secs(limit));
        assert_eq!(f.sync_leg(spec).remaining(), Duration::from_secs(expected));
        // An ordinary leg stays capped by the source's own 15-second deadline.
        assert_eq!(
            f.leg(spec, f.deadline(f.sync_budget())).remaining(),
            Duration::from_secs(expected.min(15))
        );
    }
    assert_eq!(FetchConfig::default().sync_budget, Duration::from_secs(600));
}
