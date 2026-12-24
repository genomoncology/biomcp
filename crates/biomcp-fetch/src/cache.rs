//! Transport-owned SQLite schema. Other owners and tables remain untouched.
use crate::{CacheError, Deadline};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
mod admission;
#[cfg(test)]
mod contention;
mod schema;
pub use schema::{SchemaOwner, check_owners};
pub(crate) use schema::{check_current_owners, db_error, predecessor_is_current};
#[expect(
    clippy::disallowed_types,
    reason = "Share bounded transport state across the request owners named by this module"
)]
use std::{
    path::Path,
    sync::{
        Mutex, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Transport SQLite schema version checked by other owners of the shared database.
pub const VERSION: u32 = 10;
/// Compatible cache namespace used by callers when naming shared cache files.
pub const CACHE_NAMESPACE_VERSION: u32 = 1;
const OWNER: &str = "biomcp-fetch";
/// Retain expired replies for stale and offline fallback before automatic pruning.
pub const STALE_GRACE_SECONDS: i64 = 30 * 24 * 60 * 60;
/// Default reply cache ceiling (1001). 2 GiB: about 560 typical 3.6 MiB openFDA label pages
/// (median of twelve common names, 2026-11-16; 0.3 to 8.5 MiB), a tenth of a 20 GiB container disk.
pub(crate) const REPLY_CACHE_MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Bytes each stored reply counts beyond its body and URL, so empty rows count too.
const ROW_OVERHEAD: usize = 64;
/// How long a cache open waits for another process when its caller gives no command budget.
pub(crate) const OPEN_WAIT: Duration = Duration::from_secs(5);
/// How long a question's save waits while this process's other writes go first. A question's
/// sources save side by side, and at a second a save the longest queue took 8 seconds (1664).
const TURN_WAIT: Duration = Duration::from_secs(10);
/// How long it then waits for another program's write. Most take far less, and one that puts in a
/// large copy takes many seconds, which a question should not wait out (1664).
const STORE_WAIT: Duration = Duration::from_secs(3);
/// The wait to save a source's reply while this process puts in a stored copy, which can hold the
/// store for many seconds. The question is then answered without saving (1664).
const REPLY_WAIT: Duration = Duration::from_millis(250);
/// The same for the pages behind a link, which the answer then does not give.
pub(crate) const PAGE_WAIT: Duration = Duration::from_millis(750);
/// The wait once a save has given up, until one succeeds, so that one question's many saves do
/// not each wait their full time.
const HELD_WAIT: Duration = Duration::from_millis(10);

// Readers share the first connection. Its lock covers only SQLite work, and nothing that can wait
// for a writer runs under it: writers take the second one, which is also this process's turn to
// write (1664). Callers decode and check owned bytes after the guard has been released.
#[derive(Debug)]
#[expect(
    clippy::disallowed_types,
    reason = "Serialize only SQL on the connection shared by transport legs"
)]
pub(crate) struct Cache(
    Mutex<Connection>,
    pub(crate) std::path::PathBuf,
    pub(crate) std::path::PathBuf,
    Mutex<Connection>,
    RwLock<()>,
    u64,
    /// The last save gave up because the store was held.
    AtomicBool,
    /// This process is putting in a stored copy.
    AtomicBool,
);

#[derive(Debug, serde::Serialize)]
pub(crate) struct Entry {
    pub(crate) status: u16,
    #[serde(skip)] // Containment scans raw and decoded body bytes directly.
    pub(crate) body: Vec<u8>,
    pub(crate) content_type: Option<String>,
    pub(crate) content_range: Option<String>,
    pub(crate) pagination: Option<crate::Pagination>,
    pub(crate) fresh_until: i64,
    pub(crate) fetched_at: i64,
}

impl Entry {
    pub(crate) fn new(status: u16, body: Vec<u8>, seconds: u64, content_type: &str) -> Self {
        let fetched_at = now();
        let fresh_until = fetched_at.saturating_add(i64::try_from(seconds).unwrap_or(i64::MAX));
        Self {
            status,
            body,
            content_range: None,
            pagination: None,
            content_type: (status != 404).then(|| content_type.to_owned()),
            fetched_at,
            fresh_until,
        }
    }
}

impl Cache {
    pub(crate) fn owned_connection(&self) -> Result<Connection, CacheError> {
        let connection = Connection::open_with_flags(
            &self.2,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_URI,
        )
        .map_err(|error| db_error(error))?;
        let version = connection
            .query_row("SELECT version FROM meta WHERE owner=?1", [OWNER], |row| {
                row.get::<_, u32>(0)
            })
            .optional()
            .map_err(|error| db_error(error))?;
        if version != Some(VERSION) {
            return Err(CacheError::Version);
        }
        Ok(connection)
    }
    pub(crate) fn open_with_owners(
        path: &Path,
        owners: &[SchemaOwner],
    ) -> Result<Self, CacheError> {
        Self::open_with_wait(path, owners, OPEN_WAIT).map(|(cache, _)| cache)
    }

    /// Open, waiting at most `wait` for another process that holds the cache or is setting it
    /// up. Also return how long this open waited before it could start its own setup (1504).
    pub(crate) fn open_with_wait(
        path: &Path,
        owners: &[SchemaOwner],
        wait: Duration,
    ) -> Result<(Self, Duration), CacheError> {
        let started = std::time::Instant::now();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
            {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => return Err(CacheError::Filesystem),
            }
        }
        let (cache, setup) = Self::open_within(path, owners, Deadline::start(wait, None))?;
        Ok((cache, setup.saturating_duration_since(started)))
    }

    // One deadline bounds the waits for the setup lock and every step. Setup is
    // serialized across processes, so waiting openers never hold up the one doing setup.
    // Also return when the setup lock was held, which ends the wait for another process.
    #[expect(
        clippy::disallowed_types,
        reason = "Serialize only SQL on the connection shared by transport legs"
    )]
    fn open_within(
        path: &Path,
        owners: &[SchemaOwner],
        deadline: Deadline<'_>,
    ) -> Result<(Self, std::time::Instant), CacheError> {
        let mut connection = Connection::open(path).map_err(|error| db_error(error))?;
        let _setup = setup_lock(path, deadline)?;
        let setup = std::time::Instant::now();
        step("initialize", &mut connection, deadline, |connection| {
            Self::initialize(connection, owners, deadline)
        })?;
        // Ownership is validated before changing the file's journal mode.
        retry_wal(&connection, deadline, || enable_wal(&connection, deadline))?;
        let writer = Connection::open(path).map_err(|error| db_error(error))?;
        let cache = Self(
            Mutex::new(connection),
            path.with_extension("parts"),
            path.to_owned(),
            Mutex::new(writer),
            RwLock::new(()),
            u64::MAX,
            AtomicBool::new(false),
            AtomicBool::new(false),
        );
        Ok((cache, setup))
    }

    /// Keep stored reply bodies at or under `bytes`, enforced when a reply is written.
    pub(crate) fn with_ceiling(mut self, bytes: u64) -> Self {
        self.5 = bytes;
        self
    }

    // try_lock avoids an unbounded Rust mutex wait. SQLite's own busy handler
    // uses the remaining deadline after acquiring the connection.
    pub(crate) fn sql<T>(
        &self,
        deadline: Deadline<'_>,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        let connection = wait_mutex(&self.0, deadline, &deadline.local(), None)?;
        sql_deadline(&connection, deadline)?;
        operation(&connection)
    }

    // Other schema owners read on the same connection, under the same guard.
    // Optional transport reads may bypass this hold so network work can progress.
    pub(crate) fn admit<T>(
        &self,
        deadline: Deadline<'_>,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        let connection = wait_mutex(&self.0, deadline, &deadline.local(), None)?;
        sql_deadline(&connection, deadline)?;
        let _owner = admission::Owner::enter(&self.4, &connection, deadline)?;
        operation(&connection)
    }

    /// Run a write that its caller cannot do without, waiting its turn until the deadline.
    pub(crate) fn write_sql<T>(
        &self,
        deadline: Deadline<'_>,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        let connection = wait_mutex(&self.3, deadline, &deadline.local(), None)?;
        sql_deadline(&connection, deadline)?;
        operation(&connection)
    }

    /// How long a save may wait now: briefly while this process puts in a copy or after a save
    /// has given up, and otherwise the `usual` time.
    fn patience(&self, during_copy: Duration, usual: Duration) -> Duration {
        if self.6.load(Ordering::Acquire) {
            HELD_WAIT
        } else if self.7.load(Ordering::Acquire) {
            during_copy
        } else {
            usual
        }
    }

    /// Run a save that a question can answer without. It waits for its turn, then for another
    /// program's write, only as long as `patience` allows, and then reports Busy (1664).
    pub(crate) fn save_sql<T>(
        &self,
        during_copy: Duration,
        deadline: Deadline<'_>,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        let result = self
            .save_turn(during_copy, deadline)
            .and_then(|connection| {
                let wait = self.patience(during_copy, STORE_WAIT);
                connection
                    .busy_timeout(wait.min(deadline.remaining()))
                    .map_err(|error| db_error(error))?;
                operation(&connection)
            });
        match &result {
            Ok(_) => self.6.store(false, Ordering::Release),
            Err(CacheError::Busy) => self.6.store(true, Ordering::Release),
            Err(_) => {}
        }
        result
    }

    fn save_turn(
        &self,
        during_copy: Duration,
        deadline: Deadline<'_>,
    ) -> Result<std::sync::MutexGuard<'_, Connection>, CacheError> {
        let started = std::time::Instant::now();
        loop {
            if deadline.expired() {
                return Err(CacheError::Busy);
            }
            match try_mutex(&self.3) {
                // Asked on every try: a copy can start, or another save give up, meanwhile.
                Err(CacheError::Busy)
                    if started.elapsed() < self.patience(during_copy, TURN_WAIT) =>
                {
                    std::thread::park_timeout(Duration::from_millis(1));
                }
                result => return result,
            }
        }
    }

    // Publishers borrow only the turn to write; their rows are staged on their own connection.
    pub(crate) fn publish_sql<T>(
        &self,
        deadline: Deadline<'_>,
        operation: impl FnOnce() -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        let _writer = wait_mutex(&self.3, deadline, &deadline.local(), None)?;
        self.7.store(true, Ordering::Release);
        let result = operation();
        self.7.store(false, Ordering::Release);
        result
    }

    pub(crate) fn read(
        &self,
        key: &[u8; 32],
        max_body: u64,
        deadline: Deadline<'_>,
        opportunistic: bool,
    ) -> Result<Option<Entry>, CacheError> {
        let limit = i64::try_from(max_body).unwrap_or(i64::MAX);
        let operation = |connection: &Connection| {
            let entry = connection
                .query_row(
                    "SELECT status, CASE WHEN length(body)<=?2 THEN body ELSE NULL END, fresh_until, fetched_at, \
                    content_type, content_range, pagination, length(body)>?2 FROM reply WHERE key=?1",
                    params![key, limit],
                    |row| {
                        Ok((
                            row.get::<_, u16>(0)?,
                            row.get::<_, Option<Vec<u8>>>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                            row.get::<_, Option<String>>(4)?,
                            row.get::<_, Option<String>>(5)?,
                            row.get::<_, Option<String>>(6)?,
                            row.get::<_, bool>(7)?,
                        ))
                    },
                )
                .optional()
                .map_err(|error| db_error(error))?;
            match entry {
                Some((
                    status,
                    body,
                    fresh_until,
                    fetched_at,
                    content_type,
                    content_range,
                    pagination,
                    oversized,
                )) if (200..300).contains(&status)
                    || status == 404 && body.as_ref().is_some_and(Vec::is_empty) =>
                {
                    let pagination = pagination
                        .map(|p| serde_json::from_str::<crate::Pagination>(&p))
                        .transpose();
                    match pagination {
                        Ok(pagination)
                            if pagination.as_ref().is_none_or(crate::Pagination::valid) =>
                        {
                            if body.is_none() && !oversized {
                                self.remove_now(key)?;
                            }
                            Ok(body.map(|body| Entry {
                                status,
                                body,
                                fresh_until,
                                fetched_at,
                                content_type,
                                content_range,
                                pagination,
                            }))
                        }
                        _ => {
                            self.remove_now(key)?;
                            Ok(None)
                        }
                    }
                }
                Some(_) => {
                    self.remove_now(key)?;
                    Ok(None)
                }
                None => Ok(None),
            }
        };
        if opportunistic {
            self.try_sql(deadline, operation)
        } else {
            self.sql(deadline, operation)
        }
    }

    /// Read the newest fresh 200 reply body cached for `source` under `base_url` (either exact
    /// URL or with query parameters). Used to recover a dataset date without an extra request.
    pub(crate) fn latest_fresh_body(
        &self,
        source: biomcp_types::Source,
        base_url: &str,
        max_body: u64,
        deadline: Deadline<'_>,
    ) -> Result<Option<Vec<u8>>, CacheError> {
        let limit = i64::try_from(max_body).unwrap_or(i64::MAX);
        let escaped = base_url
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let query_prefix = format!("{escaped}?%");
        let source_name = source.to_string();
        let at = now();
        self.try_sql(deadline, |connection| {
            connection
                .query_row(
                    "SELECT body FROM reply \
                     WHERE source=?1 AND status=200 \
                     AND (url=?2 OR url LIKE ?3 ESCAPE '\\') \
                     AND fresh_until>?4 AND length(body)<=?5 \
                     ORDER BY fetched_at DESC, rowid DESC LIMIT 1",
                    params![source_name, base_url, query_prefix, at, limit],
                    |row| row.get::<_, Vec<u8>>(0),
                )
                .optional()
                .map_err(|error| db_error(error))
        })
    }

    // Sibling legs share this connection. Wait for their local SQL work within
    // the command budget; external SQLite contention still falls through at once.
    fn try_sql<T>(
        &self,
        deadline: Deadline<'_>,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        if deadline.expired() {
            return Err(CacheError::Busy);
        }
        let connection = wait_mutex(&self.0, deadline, &deadline.local(), Some(&self.4))?;
        connection
            .busy_timeout(Duration::ZERO)
            .map_err(|error| db_error(error))?;
        operation(&connection)
    }

    /// Remove an entry that this question found it cannot use. It waits its turn, but not for
    /// another program: the question goes on without the entry either way.
    pub(crate) fn remove(&self, key: &[u8; 32], deadline: Deadline<'_>) -> Result<(), CacheError> {
        let connection = self.save_turn(REPLY_WAIT, deadline)?;
        delete(&connection, key)
    }

    // A read may not wait, so it removes an entry it cannot use only when the turn is free.
    fn remove_now(&self, key: &[u8; 32]) -> Result<(), CacheError> {
        let connection = try_mutex(&self.3)?;
        delete(&connection, key)
    }

    pub(crate) fn write(
        &self,
        key: &[u8; 32],
        source: biomcp_types::Source,
        url: &str,
        entry: &Entry,
        deadline: Deadline<'_>,
    ) -> Result<(), CacheError> {
        self.save_sql(REPLY_WAIT, deadline, |connection| {
            let tx = rusqlite::Transaction::new_unchecked(connection, rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| db_error(error))?;
            let at = now();
            tx.execute("DELETE FROM reply WHERE fresh_until<=?1", [at.saturating_sub(STALE_GRACE_SECONDS)]).map_err(|error| db_error(error))?;
            // A row counts its body, its URL and 64 bytes of overhead, as the reply_bytes
            // triggers do. Rust counts URL bytes and SQLite length() counts characters, so the
            // stored total may be a few bytes under for non-ASCII URLs. A reply larger than the
            // whole ceiling is served but never stored.
            let ceiling = i64::try_from(self.5).unwrap_or(i64::MAX);
            let size = entry.body.len().saturating_add(url.len()).saturating_add(ROW_OVERHEAD);
            if i64::try_from(size).unwrap_or(i64::MAX) > ceiling {
                tx.execute("DELETE FROM reply WHERE key=?1", [key]).map_err(|error| db_error(error))?;
                return tx.commit().map_err(|error| db_error(error));
            }
            tx.execute(
                "INSERT INTO reply(key,source,url,status,content_type,body,fetched_at,fresh_until,content_range,pagination) \
        VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
                ON CONFLICT(key) DO UPDATE SET \
        source=excluded.source,url=excluded.url,status=excluded.status,content_type=excluded.content_type,body=excluded.body,\
                    fetched_at=excluded.fetched_at,fresh_until=excluded.fresh_until,content_range=excluded.content_range,pagination=excluded.pagination",
                params![
                    key,
                    source.to_string(),
                    url,
                    entry.status,
                    entry.content_type,
                    entry.body,
                    entry.fetched_at,
                    entry.fresh_until,
                    entry.content_range,
                    entry
                        .pagination
                        .as_ref()
                        .map(serde_json::to_string)
                        .transpose()
                        .map_err(|_| CacheError::Encoding)?
                ],
            )
            .map_err(|error| db_error(error))?;
            // The triggers keep the running total, so a write under the ceiling scans nothing.
            let total: i64 = tx
                .query_row("SELECT total FROM reply_bytes", [], |row| row.get(0))
                .map_err(|error| db_error(error))?;
            if total > ceiling {
                // Remove expired rows first, then the oldest, down to nine tenths of the
                // ceiling, so the next writes need no removal. The row just written stays.
                let excess = total.saturating_sub(ceiling.saturating_sub(ceiling / 10));
                tx.execute(
                    "DELETE FROM reply WHERE key IN (SELECT key FROM (SELECT key, \
                    sum(length(body)+length(url)+64) OVER (ORDER BY fresh_until>?2, fetched_at, key \
                    ROWS UNBOUNDED PRECEDING) - (length(body)+length(url)+64) AS before \
                    FROM reply WHERE key<>?1) WHERE before < ?3)",
                    params![key, at, excess],
                )
                .map_err(|error| db_error(error))?;
                // This path already scans, so reset the total from the rows to heal any drift.
                tx.execute(
                    "UPDATE reply_bytes SET total=(SELECT coalesce(sum(length(body)+length(url)+64),0) FROM reply)",
                    [],
                )
                .map_err(|error| db_error(error))?;
            }
            tx.commit().map_err(|error| db_error(error))
        })
    }
}

// Never waits for another program.
fn delete(connection: &Connection, key: &[u8; 32]) -> Result<(), CacheError> {
    connection
        .busy_timeout(Duration::ZERO)
        .and_then(|()| connection.execute("DELETE FROM reply WHERE key=?1", [key]))
        .map(drop)
        .map_err(|error| db_error(error))
}

// Hold the sibling lock only while the file is set up. A file system without
// locks proceeds unlocked, and SQLite's own wait then applies.
fn setup_lock(path: &Path, deadline: Deadline<'_>) -> Result<Option<std::fs::File>, CacheError> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let Ok(file) = options.open(path.with_extension("open-lock")) else {
        return Ok(None);
    };
    let started = std::time::Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) if !deadline.expired() => {
                std::thread::park_timeout(Duration::from_millis(1).min(deadline.remaining()));
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                crate::observe::record_open_failure("lock", 0, started);
                return Err(CacheError::Busy);
            }
            Err(std::fs::TryLockError::Error(_)) => return Ok(None),
        }
    }
}

// Run one open step under the shared deadline; a Busy result is noted for proof runs.
fn step(
    name: &str,
    connection: &mut Connection,
    deadline: Deadline<'_>,
    operation: impl FnOnce(&mut Connection) -> Result<(), CacheError>,
) -> Result<(), CacheError> {
    let started = std::time::Instant::now();
    open_wait(connection, deadline)?;
    let result = operation(connection);
    if result == Err(CacheError::Busy) {
        crate::observe::record_open_failure(name, 0, started);
    }
    result
}

// WAL upgrades may return Busy without invoking SQLite's busy handler.
// Only this idempotent operation may be repeated, under the shared open deadline.
fn retry_wal(
    connection: &Connection,
    deadline: Deadline<'_>,
    mut operation: impl FnMut() -> Result<(), CacheError>,
) -> Result<(), CacheError> {
    let started = std::time::Instant::now();
    let mut attempts = 0_u32;
    loop {
        let result = open_wait(connection, deadline).and_then(|()| {
            attempts = attempts.saturating_add(1);
            operation()
        });
        match result {
            Err(CacheError::Busy) if !deadline.expired() => {
                std::thread::park_timeout(Duration::from_millis(1).min(deadline.remaining()));
            }
            Err(CacheError::Busy) => {
                crate::observe::record_open_failure("wal", attempts.saturating_sub(1), started);
                return Err(CacheError::Busy);
            }
            result => return result,
        }
    }
}

fn enable_wal(connection: &Connection, deadline: Deadline<'_>) -> Result<(), CacheError> {
    let journal: String = connection
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .map_err(|error| db_error(error))?;
    if !journal.eq_ignore_ascii_case("wal") {
        open_wait(connection, deadline)?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(|error| db_error(error))?;
    }
    Ok(())
}

// An open step waits for another holder only within the open deadline. Once the
// deadline is spent, often by the open's own disk writes on a slow machine, a step
// still tries once without waiting, so Busy means a lock really outlasted the wait.
fn open_wait(connection: &Connection, deadline: Deadline<'_>) -> Result<(), CacheError> {
    connection
        .busy_timeout(deadline.remaining())
        .map_err(|error| db_error(error))
}

// Required writers reserve admission before reading a snapshot they will mutate.
// BEGIN IMMEDIATE from no transaction is where SQLite asks its busy handler while
// another connection, such as a reader saving its search snapshot, holds the write
// lock. Replay waits here too, within the remaining budget and without advancing
// replay time, as it does for the in-process writer mutex; its other SQL still
// refuses at once.
pub(crate) fn write_transaction<'c>(
    connection: &'c Connection,
    deadline: Deadline<'_>,
) -> Result<rusqlite::Transaction<'c>, CacheError> {
    if deadline.expired() {
        return Err(CacheError::Busy);
    }
    connection
        .busy_timeout(deadline.remaining())
        .map_err(|error| db_error(error))?;
    rusqlite::Transaction::new_unchecked(connection, rusqlite::TransactionBehavior::Immediate)
        .map_err(|error| db_error(error))
}

/// Configure SQLite's lock wait from the deadline; replay clocks never wait on OS locks.
pub fn sql_deadline(connection: &Connection, deadline: Deadline<'_>) -> Result<(), CacheError> {
    if deadline.expired() {
        return Err(CacheError::Busy);
    }
    connection
        .busy_timeout(if deadline.virtual_time() {
            Duration::ZERO
        } else {
            deadline.remaining()
        })
        .map_err(|error| db_error(error))
}
#[expect(
    clippy::disallowed_types,
    reason = "Serialize only SQL on the connection shared by transport legs"
)]
fn try_mutex<T>(mutex: &Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>, CacheError> {
    mutex.try_lock().map_err(|error| match error {
        std::sync::TryLockError::WouldBlock => CacheError::Busy,
        std::sync::TryLockError::Poisoned(_) => CacheError::Internal,
    })
}
#[expect(
    clippy::disallowed_types,
    reason = "Serialize only SQL on the connection shared by transport legs"
)]
fn wait_mutex<'a, T>(
    mutex: &'a Mutex<T>,
    deadline: Deadline<'_>,
    wall_bound: &crate::LocalDeadline,
    admission: Option<&RwLock<()>>,
) -> Result<std::sync::MutexGuard<'a, T>, CacheError> {
    loop {
        if deadline.expired() || wall_bound.expired() {
            return Err(CacheError::Busy);
        }
        match try_mutex(mutex) {
            Err(CacheError::Busy) => {
                if let Some(owner) = admission {
                    match owner.try_read() {
                        Ok(probe) => drop(probe),
                        Err(std::sync::TryLockError::WouldBlock) => return Err(CacheError::Busy),
                        Err(std::sync::TryLockError::Poisoned(_)) => {
                            return Err(CacheError::Internal);
                        }
                    }
                }
                std::thread::park_timeout(Duration::from_millis(1).min(deadline.remaining()))
            }
            result => return result,
        }
    }
}

pub(crate) fn now() -> i64 {
    timestamp().unwrap_or_default()
}

pub(crate) fn timestamp() -> Option<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
}
