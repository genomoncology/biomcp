//! Checked reply cache through the public transport API and documented SQLite schema.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "Fixture setup, child processes and failed source assertions must abort the contract test"
)]
#![expect(
    clippy::disallowed_methods,
    reason = "Scoped callers exercise public cache behavior against controlled local peers"
)]
use biomcp_fetch::{Input, Read};
use biomcp_test_support::wait::machine_wait;
#[path = "support/cache_process.rs"]
mod cache_process;
use crate::early;
use crate::support;
use biomcp_fetch::{
    Arg, BadReply, CacheError, Credential, Endpoint, Fetch, FetchConfig, FetchError, Freshness,
    KeyPlace, KeyUse, Mode, Quota, Rate, Reply, RequestError, Secret, SecretName, SourceKey,
    SourceSpec,
};
use biomcp_types::Reason;
use rusqlite::Connection;
use std::{path::Path, thread, time::Duration};
use support::Answer;
type Server = support::Server<()>;

fn spec(server: &Server, key: KeyUse) -> &'static SourceSpec {
    server.spec(
        Box::leak(Box::new(Quota::new(
            SourceKey::declare("cache"),
            Rate::per_second(1000),
            None,
            8,
        ))),
        key,
    )
}
fn config(path: &Path) -> FetchConfig {
    FetchConfig {
        cache: Some(path.to_owned()),
        ..FetchConfig::default()
    }
}
fn get(
    fetch: &Fetch,
    spec: &'static SourceSpec,
    endpoint: &Endpoint,
    params: &[(&str, Arg<'_>)],
) -> Result<Answer, RequestError> {
    fetch
        .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(10))))
        .call(endpoint, Input::Params(params), Read::json())
        .map(|received| received.value)
}
fn exchange<T: Send>(
    server: &Server,
    status: u16,
    body: &str,
    call: impl FnOnce() -> T + Send,
) -> T {
    exchange_with(server, status, "", body, call)
}
fn exchange_with<T: Send>(
    server: &Server,
    status: u16,
    headers: &str,
    body: &str,
    call: impl FnOnce() -> T + Send,
) -> T {
    thread::scope(|scope| {
        let worker = scope.spawn(call);
        let request = server.next();
        assert!(
            request.text.starts_with("GET /answer"),
            "Cache admission must perform only the expected network exchange"
        );
        request.respond(status, headers, body);
        worker.join().unwrap()
    })
}
fn expire(path: &Path) {
    Connection::open(path)
        .unwrap()
        .execute("UPDATE reply SET fresh_until=0", [])
        .unwrap();
}
fn source(error: RequestError) -> biomcp_fetch::SourceError {
    let RequestError::Source(error) = error else {
        panic!("expected provider failure: {error}");
    };
    error
}

#[path = "cache/ceiling.rs"]
mod ceiling;
#[path = "cache/credentials.rs"]
mod credentials;
#[path = "cache/freshness.rs"]
mod freshness;
#[path = "cache/storage.rs"]
mod storage;

const CHECKED_OWNER: biomcp_fetch::SchemaOwner = biomcp_fetch::SchemaOwner {
    name: "checked-owner",
    version: 1,
    tables: &["checked_data"],
};

struct Initialization {
    writer: Connection,
    result: Option<rusqlite::Result<()>>,
}

thread_local! {
    #[expect(clippy::disallowed_types, reason = "Each test thread owns its injected SQLite initialization state")]
    static INITIALIZATION: std::cell::RefCell<Option<Initialization>> = const {
        std::cell::RefCell::new(None)
    };
}

fn initialize_between_owner_reads(event: rusqlite::trace::TraceEvent<'_>) {
    let rusqlite::trace::TraceEvent::Stmt(_, sql) = event else {
        return;
    };
    if !sql.contains("sqlite_master WHERE name=?1") {
        return;
    }
    INITIALIZATION.with(|state| {
        if let Some(state) = state.borrow_mut().as_mut()
            && state.result.is_none()
        {
            state.result = Some(state.writer.execute_batch(
                "BEGIN IMMEDIATE;
                 CREATE TABLE meta(owner TEXT PRIMARY KEY, version INTEGER NOT NULL);
                 INSERT INTO meta VALUES('checked-owner',1);
                 CREATE TABLE checked_data(value TEXT);
                 COMMIT;",
            ));
        }
    });
}

#[test]
fn ownership_accepts_initialization_committed_between_metadata_and_table_reads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shared.sqlite");
    let writer = Connection::open(&path).unwrap();
    writer.pragma_update(None, "journal_mode", "WAL").unwrap();
    let mut reader = Connection::open(&path).unwrap();
    INITIALIZATION.with(|state| {
        *state.borrow_mut() = Some(Initialization {
            writer,
            result: None,
        });
    });
    reader
        .trace_v2(
            rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
            Some(initialize_between_owner_reads),
        )
        .expect("install ownership initialization trace");
    let result = biomcp_fetch::check_owners(&reader, &[CHECKED_OWNER]);
    reader
        .trace_v2(
            rusqlite::trace::TraceEventCodes::empty(),
            None::<fn(rusqlite::trace::TraceEvent<'_>)>,
        )
        .expect("remove ownership initialization trace");
    INITIALIZATION.with(|state| {
        let initialization = state.borrow_mut().take().unwrap();
        initialization.result.unwrap().unwrap();
    });
    assert!(
        result.is_ok(),
        "valid concurrently initialized store: {result:?}"
    );
    assert!(reader.is_autocommit());
    assert!(biomcp_fetch::check_owners(&reader, &[CHECKED_OWNER]).is_ok());
}

#[test]
fn ownership_preserves_version_and_sql_error_contracts() {
    for (sql, expected) in [
        ("CREATE TABLE checked_data(value TEXT)", CacheError::Version),
        (
            "CREATE TABLE meta(owner TEXT,version); INSERT INTO meta VALUES('checked-owner',2)",
            CacheError::Version,
        ),
        (
            "CREATE TABLE meta(owner TEXT,version); INSERT INTO meta VALUES('checked-owner','bad')",
            CacheError::Version,
        ),
        (
            "CREATE TABLE meta(owner TEXT,version); INSERT INTO meta VALUES('checked-owner',-1)",
            CacheError::Version,
        ),
        (
            "CREATE TABLE meta(owner TEXT,version); INSERT INTO meta VALUES('checked-owner',NULL)",
            CacheError::Version,
        ),
        ("CREATE TABLE meta(owner TEXT)", CacheError::Database),
        ("CREATE TABLE meta(version INTEGER)", CacheError::Database),
    ] {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(sql).unwrap();
        let result = biomcp_fetch::check_owners(&connection, &[CHECKED_OWNER]);
        assert!(
            matches!(result, Err(ref error) if std::mem::discriminant(error) == std::mem::discriminant(&expected)),
            "{sql}: {result:?}"
        );
        assert!(connection.is_autocommit());
    }
}

#[test]
fn ownership_retains_caller_transaction_on_success_and_failure() {
    for (version, accepted) in [(1, true), (2, false)] {
        let mut connection = Connection::open_in_memory().unwrap();
        let transaction = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        transaction
            .execute_batch("CREATE TABLE meta(owner TEXT,version INTEGER); CREATE TABLE checked_data(value TEXT);")
            .unwrap();
        transaction
            .execute("INSERT INTO meta VALUES('checked-owner',?1)", [version])
            .unwrap();
        assert_eq!(
            biomcp_fetch::check_owners(&transaction, &[CHECKED_OWNER]).is_ok(),
            accepted
        );
        assert!(!transaction.is_autocommit());
        transaction
            .execute("INSERT INTO checked_data VALUES('caller')", [])
            .unwrap();
        transaction.rollback().unwrap();
        let count: u32 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name IN ('meta','checked_data')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
    }
}

#[test]
fn ownership_version_query_reports_a_locked_table_as_busy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("locked.sqlite");
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE
        | rusqlite::OpenFlags::SQLITE_OPEN_CREATE
        | rusqlite::OpenFlags::SQLITE_OPEN_SHARED_CACHE;
    let mut writer = Connection::open_with_flags(&path, flags).unwrap();
    writer
        .execute_batch("CREATE TABLE meta(owner TEXT PRIMARY KEY,version INTEGER); INSERT INTO meta VALUES('checked-owner',1);")
        .unwrap();
    let reader = Connection::open_with_flags(&path, flags).unwrap();
    let transaction = writer.transaction().unwrap();
    transaction
        .execute("UPDATE meta SET version=1", [])
        .unwrap();
    let result = biomcp_fetch::check_owners(&reader, &[CHECKED_OWNER]);
    assert!(matches!(result, Err(CacheError::Busy)), "{result:?}");
    assert!(reader.is_autocommit());
    transaction.rollback().unwrap();
}

#[test]
fn a_case_directory_reopens_after_the_open_lock_exists() {
    let directory = tempfile::tempdir().unwrap();
    let case = directory.path().join("case");
    biomcp_fetch::ReplayCache::create_case_with_owners(&case, &[]).unwrap();
    assert!(case.join("replay.open-lock").is_file());
    for _ in 0..2 {
        biomcp_fetch::ReplayCache::open_case_with_owners(&case, &[]).unwrap();
    }
}

// Another BioMCP process holds the setup lock and this command's budget is spent: the open
// says busy at once instead of waiting a separate fixed limit (1504).
#[test]
fn a_held_setup_lock_past_the_command_budget_is_busy_at_once() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let holder = std::fs::File::create(path.with_extension("open-lock")).unwrap();
    holder.lock().unwrap();
    let started = std::time::Instant::now();
    let result = Fetch::open(FetchConfig {
        cache: Some(path),
        cache_wait: Duration::ZERO,
        mode: Mode::Offline,
        ..Default::default()
    });
    assert!(
        matches!(result, Err(FetchError::Cache(CacheError::Busy))),
        "{result:?}"
    );
    assert!(
        started.elapsed() < machine_wait(Duration::from_secs(2)),
        "a spent budget must not wait for the holder"
    );
}

// The wait for another process's setup comes out of the command's budget (1504). The open
// starts its clock before it creates the file, and the holder lets go 200 ms after the file
// appears, so the open waited at least that long whatever the machine's load.
#[test]
fn the_wait_for_another_process_setup_comes_out_of_the_command_budget() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let holder = std::fs::File::create(path.with_extension("open-lock")).unwrap();
    holder.lock().unwrap();
    let held = Duration::from_millis(200);
    let created = path.clone();
    let release = thread::spawn(move || {
        while !created.exists() {
            thread::park_timeout(Duration::from_millis(1));
        }
        thread::sleep(held);
        drop(holder);
    });
    let budget = machine_wait(Duration::from_secs(15));
    let fetch = Fetch::open(FetchConfig {
        cache: Some(path),
        cache_wait: budget,
        mode: Mode::Offline,
        ..Default::default()
    })
    .expect("the open must wait for the setup lock")
    .charging_cache_wait();
    release.join().unwrap();
    let remaining = fetch.command_deadline(budget).deadline().remaining();
    assert!(
        remaining <= budget.saturating_sub(held),
        "the command kept {remaining:?} of {budget:?} after waiting at least {held:?}"
    );
}
