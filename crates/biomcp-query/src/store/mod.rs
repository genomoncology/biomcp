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
    pub(crate) fn open(access: CacheAccess, deadline: Deadline<'a>) -> Result<Self, CacheError> {
        if deadline.expired() {
            return Err(CacheError::Busy);
        }
        with_connection(&access, deadline, |connection| {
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
            let version: Option<u32> = connection
                .query_row(
                    "SELECT version FROM meta WHERE owner=?1",
                    [OWNER.name],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|error| db(error))?;
            if version == Some(VERSION) {
                return Ok(());
            }
            let tx = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| db(error))?;
            biomcp_fetch::check_owners(&tx, &[OWNER])?;
            tx.execute_batch(include_str!("schema.sql"))
                .map_err(|error| db(error))?;
            if version.is_some_and(|stored| stored < POOL_KEY_VERSION) {
                tx.execute_batch(
                    "DELETE FROM pool_current; DELETE FROM pool_item; DELETE FROM pool;",
                )
                .map_err(|error| db(error))?;
            }
            tx.execute(
                "INSERT INTO meta(owner,version) VALUES (?1,?2) ON CONFLICT(owner) DO UPDATE SET version=excluded.version",
                params![OWNER.name, VERSION],
            )
            .map_err(|error| db(error))?;
            tx.commit().map_err(|error| db(error))?;
            connection
                .pragma_update(None, "journal_mode", "WAL")
                .map_err(|error| db(error))?;
            Ok(())
        })?;
        Ok(Self {
            deadline,
            _access: access,
        })
    }
    pub(super) fn read<T>(
        &self,
        operation: impl FnOnce(&Connection) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        with_connection(&self._access, self.deadline(), |connection| {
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
    pub(super) fn write<T>(
        &mut self,
        operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, CacheError>,
    ) -> Result<T, CacheError> {
        with_connection(&self._access, self.deadline(), |connection| {
            let tx = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| db(error))?;
            let result = operation(&tx)?;
            tx.commit().map_err(|error| db(error))?;
            Ok(result)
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
// Opening and closing SQLite can acquire file locks too. Keep the entire local
// connection lifetime inside ordinary SQL admission, including error unwinding.
fn with_connection<T>(
    access: &CacheAccess,
    deadline: Deadline<'_>,
    operation: impl FnOnce(&mut Connection) -> Result<T, CacheError>,
) -> Result<T, CacheError> {
    access.admit(deadline, || {
        let mut connection = access.connect()?;
        biomcp_fetch::configure_sqlite_deadline(&connection, deadline)?;
        operation(&mut connection)
    })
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

/// Validate and open the owned query store without making a source request.
pub fn health(fetch: &biomcp_fetch::Fetch, budget: std::time::Duration) -> Result<(), CacheError> {
    let access = fetch.cache_access()?;
    let deadline = fetch.deadline(budget);
    access.admit(deadline, || {
        let connection = access.connect_read_only()?;
        biomcp_fetch::configure_sqlite_deadline(&connection, deadline)?;
        biomcp_fetch::check_owners(&connection, &[OWNER])
    })
}

#[cfg(test)]
mod privacy_tests;

pub(crate) mod labels;
