//! Per-command SQLite owner for fixed search snapshots.
#![expect(
    clippy::disallowed_methods,
    reason = "Keep wall time and SQLite state inside the reviewed store boundary"
)]
mod cleanup;
pub use cleanup::{clean, clean_without_active};
mod evidence;
mod trial;
pub(crate) use evidence::EvidenceState;
mod ownership;
pub(crate) use ownership::snapshot_scope;
pub(crate) use trial::SNAPSHOT_VALIDITY_SECONDS;
mod pool;
pub mod saved;
use biomcp_fetch::{CacheAccess, CacheError, Deadline, SchemaOwner};
pub(crate) use pool::{Pool, StoredItem};
use rusqlite::{Connection, OptionalExtension, params};
#[expect(
    clippy::disallowed_types,
    reason = "Use wall time for snapshot creation and expiry"
)]
use std::time::{SystemTime, UNIX_EPOCH};
/// Query schema version, independent of the cache filename.
pub(crate) const VERSION: u32 = 7;
/// Version 7 keys pool rows by BioData's `ArticleIdentity`; pools stored by an older version
/// hold rows under the earlier key, so opening the store drops them.
const POOL_KEY_VERSION: u32 = 7;
/// Stable shared-file generation, independent of the query schema version.
pub const CACHE_NAMESPACE_VERSION: u32 = 5;
/// Supported file generations retained until a separate transfer verifies their contents.
pub const CACHE_NAMESPACES: &[u32] = &[CACHE_NAMESPACE_VERSION, 4];
/// Query-owned metadata checked by transport before any journal or schema mutation.
pub const OWNER: SchemaOwner = SchemaOwner {
    name: "biomcp-query",
    version: VERSION,
    tables: &[
        "pool",
        "pool_current",
        "pool_item",
        "citation_evidence",
        "trial_snapshot",
    ],
};
/// One command's store, retaining the replay directory capability.
#[derive(Debug)]
pub(crate) struct Store<'a> {
    deadline: Deadline<'a>,
    _access: CacheAccess,
}
impl<'a> Store<'a> {
    /// Open for a request that needs the store, waiting until the deadline to set up a new one.
    pub(crate) fn open(access: CacheAccess, deadline: Deadline<'a>) -> Result<Self, CacheError> {
        Self::open_with(access, deadline, |access| access.write(deadline, set_up))
    }
    /// Open only to save. Setting up a new store then waits no longer than the save may (1664).
    pub(crate) fn open_to_save(
        access: CacheAccess,
        deadline: Deadline<'a>,
    ) -> Result<Self, CacheError> {
        Self::open_with(access, deadline, |access| access.save(deadline, set_up))
    }
    fn open_with(
        access: CacheAccess,
        deadline: Deadline<'a>,
        create: impl FnOnce(&CacheAccess) -> Result<(), CacheError>,
    ) -> Result<Self, CacheError> {
        if deadline.expired() {
            return Err(CacheError::Busy);
        }
        let current = access.admit(deadline, |connection| {
            biomcp_fetch::check_owners(
                connection,
                &[
                    SchemaOwner {
                        name: "biomcp-fetch",
                        version: biomcp_fetch::VERSION,
                        tables: &["reply", "bundle"],
                    },
                    OWNER,
                ],
            )?;
            Ok(version(connection)? == Some(VERSION))
        })?;
        if !current {
            create(&access)?;
        }
        Ok(Self {
            deadline,
            _access: access,
        })
    }
    pub(super) fn read<T>(
        &self,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        self._access.admit(self.deadline(), |connection| {
            if !self._access.is_hosted() {
                return operation(connection);
            }
            let tx = connection
                .unchecked_transaction()
                .map_err(|error| db(error))?;
            let result = operation(&tx)?;
            tx.commit().map_err(|error| db(error))?;
            Ok(result)
        })
    }
    /// Save what a later request can ask for. Busy after a limited wait: the reply must then
    /// answer without naming it (1664).
    pub(super) fn write<T>(
        &mut self,
        operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        self._access.save(self.deadline(), |connection| {
            transact(connection, operation)
        })
    }
    /// Run a change that the user asked for, waiting for its turn until the deadline.
    pub(super) fn write_when_free<T>(
        &mut self,
        operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        self._access.write(self.deadline(), |connection| {
            transact(connection, operation)
        })
    }
    pub(crate) fn set_deadline(&mut self, deadline: Deadline<'a>) {
        self.deadline = deadline;
    }
    /// Live deadlines already use wall time. In replay, keep the command clock across
    /// page reads. Cache admission bounds its own waits and SQLite refuses locks immediately.
    pub(crate) fn deadline(&self) -> Deadline<'a> {
        self.deadline
    }
    #[expect(
        clippy::disallowed_types,
        reason = "Use wall time for snapshot creation and expiry"
    )]
    pub(crate) fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|t| i64::try_from(t.as_secs()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }
}
fn version(connection: &Connection) -> Result<Option<u32>, CacheError> {
    connection
        .query_row(
            "SELECT version FROM meta WHERE owner=?1",
            [OWNER.name],
            |r| r.get(0),
        )
        .optional()
        .map_err(|error| db(error))
}
/// Create this owner's tables, or bring an older version's up to date.
fn set_up(connection: &Connection) -> Result<(), CacheError> {
    transact(connection, |tx| {
        biomcp_fetch::check_owners(tx, &[OWNER])?;
        // Another command can finish this while the write waits its turn.
        let version = version(tx)?;
        if version == Some(VERSION) {
            return Ok(());
        }
        tx.execute_batch(include_str!("schema.sql"))
            .map_err(|error| db(error))?;
        if version.is_some_and(|stored| stored < POOL_KEY_VERSION) {
            tx.execute_batch("DELETE FROM pool_current; DELETE FROM pool_item; DELETE FROM pool;")
                .map_err(|error| db(error))?;
        }
        tx.execute(
            "INSERT INTO meta(owner,version) VALUES (?1,?2) ON CONFLICT(owner) DO UPDATE SET version=excluded.version",
            params![OWNER.name, VERSION],
        )
        .map(drop)
        .map_err(|error| db(error))
    })?;
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .map_err(|error| db(error))
}
fn transact<T>(
    connection: &Connection,
    operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, CacheError>,
) -> Result<T, CacheError> {
    let tx =
        rusqlite::Transaction::new_unchecked(connection, rusqlite::TransactionBehavior::Immediate)
            .map_err(|error| db(error))?;
    let result = operation(&tx)?;
    tx.commit().map_err(|error| db(error))?;
    Ok(result)
}
#[track_caller]
fn db(error: rusqlite::Error) -> CacheError {
    biomcp_fetch::record_sqlite_error("query.store", &error);
    if matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
    ) {
        CacheError::Busy
    } else {
        CacheError::Database
    }
}

/// Validate and open the owned query store without making a source request. It reads on its own
/// connection, so it waits for neither the readers nor the writer of this process (1664).
pub fn health(fetch: &biomcp_fetch::Fetch, budget: std::time::Duration) -> Result<(), CacheError> {
    let connection = fetch.cache_access()?.connect_read_only()?;
    biomcp_fetch::configure_sqlite_deadline(&connection, fetch.deadline(budget))?;
    biomcp_fetch::check_owners(&connection, &[OWNER])
}
/// Create the query tables before a server starts to replace stored copies, so that its first
/// question does not have to wait for that (1664).
pub fn prepare(fetch: &biomcp_fetch::Fetch, budget: std::time::Duration) -> Result<(), CacheError> {
    Store::open(fetch.cache_access()?, fetch.deadline(budget)).map(drop)
}

#[cfg(test)]
mod privacy_tests;

pub(crate) mod labels;
