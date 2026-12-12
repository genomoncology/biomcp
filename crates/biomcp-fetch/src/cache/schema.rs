//! Validate SQLite owners before initializing the transport schema.
use super::{Cache, CacheError, OWNER, VERSION};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};
/// Metadata owned by another schema sharing the active cache.
#[derive(Clone, Copy, Debug)]
pub struct SchemaOwner {
    /// Stable schema owner name.
    pub name: &'static str,
    /// Expected schema version.
    pub version: u32,
    /// Tables that must not exist without this owner's metadata.
    pub tables: &'static [&'static str],
}
/// Validate declared owners in one snapshot without changing journal mode or tables.
/// Existing transactions remain owned by the caller.
pub fn check_owners(connection: &Connection, owners: &[SchemaOwner]) -> Result<(), CacheError> {
    check_owners_at(connection, "main", owners.iter().copied(), false).map(|_| ())
}
fn check_owners_at(
    connection: &Connection,
    schema: &str,
    owners: impl Iterator<Item = SchemaOwner>,
    allow_older: bool,
) -> Result<bool, CacheError> {
    let validate = |connection: &Connection| {
        let mut older = false;
        for (owner, version) in owner_versions(connection, schema, owners)? {
            if let Some(version) = version {
                if version > owner.version || (!allow_older && version < owner.version) {
                    return Err(CacheError::Version);
                }
                older |= version < owner.version;
            }
        }
        Ok(older)
    };
    if !connection.is_autocommit() {
        return validate(connection);
    }
    let transaction = Transaction::new_unchecked(connection, TransactionBehavior::Deferred)
        .map_err(|error| db_error(error))?;
    let older = validate(&transaction)?;
    transaction.commit().map_err(|error| db_error(error))?;
    Ok(older)
}

fn owner_versions(
    connection: &Connection,
    schema: &str,
    owners: impl Iterator<Item = SchemaOwner>,
) -> Result<Vec<(SchemaOwner, Option<u32>)>, CacheError> {
    let has_meta: bool = connection
        .query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {schema}.sqlite_master WHERE name='meta')"),
            [],
            |r| r.get(0),
        )
        .map_err(|error| db_error(error))?;
    owners
        .map(|owner| {
            let version: Option<u32> = if has_meta {
                connection
                    .query_row(
                        &format!("SELECT version FROM {schema}.meta WHERE owner=?1"),
                        [owner.name],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(|error| version_error(error))?
            } else {
                None
            };
            if version.is_none() {
                let indexes: &[_] = if owner.name == OWNER {
                    &["reply_fresh", "bundle_key_find"]
                } else {
                    &[]
                };
                for name in owner.tables.iter().chain(indexes) {
                    let orphan: bool = connection
                        .query_row(
                            &format!(
                                "SELECT EXISTS(SELECT 1 FROM {schema}.sqlite_master WHERE name=?1)"
                            ),
                            [name],
                            |r| r.get(0),
                        )
                        .map_err(|error| db_error(error))?;
                    if orphan {
                        return Err(CacheError::Version);
                    }
                }
            }
            Ok((owner, version))
        })
        .collect()
}
#[track_caller]
fn version_error(error: rusqlite::Error) -> CacheError {
    match error {
        rusqlite::Error::FromSqlConversionFailure(..)
        | rusqlite::Error::IntegralValueOutOfRange(..)
        | rusqlite::Error::InvalidColumnType(..) => CacheError::Version,
        _ => db_error(error),
    }
}

const TRANSPORT_OWNER: SchemaOwner = SchemaOwner {
    name: OWNER,
    version: VERSION,
    tables: &[
        "reply",
        "reply_bytes",
        "bundle",
        "bundle_sync",
        "bundle_first_read",
        "bundle_row",
        "bundle_key",
        "bundle_words",
        "bundle_content",
        "bundle_rejection",
    ],
};
fn with_transport(owners: &[SchemaOwner]) -> impl Iterator<Item = SchemaOwner> + '_ {
    owners.iter().copied().chain([TRANSPORT_OWNER])
}

pub(crate) fn check_current_owners(
    connection: &Connection,
    owners: &[SchemaOwner],
) -> Result<(), CacheError> {
    check_owners_at(connection, "main", with_transport(owners), false).map(|_| ())
}

pub(crate) fn predecessor_is_current(
    connection: &Connection,
    owners: &[SchemaOwner],
) -> Result<bool, CacheError> {
    // Only transport tables are copied. An older query schema does not make
    // a current transport schema unreadable.
    check_owners_at(connection, "predecessor", owners.iter().copied(), true)?;
    check_owners_at(
        connection,
        "predecessor",
        [TRANSPORT_OWNER].into_iter(),
        true,
    )
    .map(|older| !older)
}

impl Cache {
    pub(super) fn initialize(
        connection: &mut Connection,
        owners: &[SchemaOwner],
        deadline: crate::Deadline<'_>,
    ) -> Result<(), CacheError> {
        let read = connection.transaction().map_err(db_error)?;
        let versions = owner_versions(&read, "main", with_transport(owners))?;
        read.commit().map_err(db_error)?;
        if !needs_setup(&versions)? {
            return Ok(());
        }
        // The read may have waited; the write waits only for what is left (1504).
        super::open_wait(connection, deadline)?;
        let tx = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let versions = owner_versions(&tx, "main", with_transport(owners))?;
        if !needs_setup(&versions)? {
            return Ok(());
        }
        let transport_needs_schema = versions
            .iter()
            .any(|(owner, version)| owner.name == OWNER && *version != Some(VERSION));
        let mut rebuilt = Vec::new();
        for (owner, version) in versions {
            if version.is_some_and(|version| version < owner.version) {
                clear_owner(&tx, owner)?;
                rebuilt.push(owner.name);
            }
        }
        if transport_needs_schema {
            create_transport_schema(&tx)?;
        }
        tx.commit().map_err(db_error)?;
        for owner in rebuilt {
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr().lock(),
                "biomcp: cleared outdated {owner} cache tables; they will be rebuilt as needed"
            );
        }
        Ok(())
    }
}

fn needs_setup(versions: &[(SchemaOwner, Option<u32>)]) -> Result<bool, CacheError> {
    let mut needed = false;
    for &(owner, version) in versions {
        if version.is_some_and(|version| version > owner.version) {
            return Err(CacheError::Version);
        }
        needed |= version.is_some_and(|version| version < owner.version)
            || (owner.name == OWNER && version.is_none());
    }
    Ok(needed)
}

fn clear_owner(tx: &Transaction<'_>, owner: SchemaOwner) -> Result<(), CacheError> {
    for table in owner.tables.iter().rev() {
        tx.execute_batch(&format!("DROP TABLE IF EXISTS {table}"))
            .map_err(db_error)?;
    }
    tx.execute("DELETE FROM meta WHERE owner=?1", [owner.name])
        .map_err(db_error)?;
    Ok(())
}

fn create_transport_schema(tx: &Transaction<'_>) -> Result<(), CacheError> {
    create_reply_schema(tx)?;
    crate::bundle::store::initialize(tx)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS bundle_first_read(
            name TEXT PRIMARY KEY, until INTEGER NOT NULL, failure TEXT,
            publisher_status INTEGER, publisher_until INTEGER, first_limit INTEGER, reason TEXT);
         CREATE TRIGGER IF NOT EXISTS first_read_published AFTER INSERT ON bundle BEGIN
             DELETE FROM bundle_first_read WHERE name=NEW.name;
         END;",
    )
    .map_err(db_error)?;
    tx.execute(
        "INSERT INTO meta(owner,version) VALUES (?1,?2)",
        (OWNER, VERSION),
    )
    .map_err(db_error)?;
    Ok(())
}

fn create_reply_schema(tx: &Transaction<'_>) -> Result<(), CacheError> {
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (owner TEXT PRIMARY KEY, version INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS reply (
                key BLOB PRIMARY KEY, source TEXT NOT NULL, url TEXT NOT NULL,
                status INTEGER NOT NULL, content_type TEXT, content_range TEXT, pagination TEXT, body BLOB NOT NULL,
                fetched_at INTEGER NOT NULL, fresh_until INTEGER NOT NULL);
            CREATE INDEX IF NOT EXISTS reply_fresh ON reply (fresh_until);",
    )
    .map_err(|error| db_error(error))?;
    // Each row counts length(body)+length(url)+64, matching ROW_OVERHEAD. Writes to reply must
    // use insert-or-update or delete, never INSERT OR REPLACE: with recursive triggers off,
    // the rows it replaces fire no delete trigger.
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS reply_bytes (id INTEGER PRIMARY KEY CHECK (id=0), total INTEGER NOT NULL);
        INSERT INTO reply_bytes VALUES (0, 0);
        CREATE TRIGGER IF NOT EXISTS reply_bytes_insert AFTER INSERT ON reply BEGIN
            UPDATE reply_bytes SET total=total+length(NEW.body)+length(NEW.url)+64; END;
        CREATE TRIGGER IF NOT EXISTS reply_bytes_delete AFTER DELETE ON reply BEGIN
            UPDATE reply_bytes SET total=total-length(OLD.body)-length(OLD.url)-64; END;
        CREATE TRIGGER IF NOT EXISTS reply_bytes_update AFTER UPDATE OF body,url ON reply BEGIN
            UPDATE reply_bytes SET total=total-length(OLD.body)-length(OLD.url)+length(NEW.body)+length(NEW.url); END;",
    )
    .map_err(|error| db_error(error))?;
    Ok(())
}

#[track_caller]
pub(crate) fn db_error(error: rusqlite::Error) -> CacheError {
    crate::record_sqlite_error("fetch", &error);
    use rusqlite::ErrorCode;
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => CacheError::Busy,
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => CacheError::Corrupt,
        _ => CacheError::Database,
    }
}
