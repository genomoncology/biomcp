//! Stage checked rows in bounded transactions on an independently owned connection.
use super::{
    Bundle, Row,
    parse::Parsed,
    store::{Meta, kind},
};
use crate::{
    CacheError, Deadline,
    cache::{Cache, db_error, sql_deadline, write_transaction},
};
use rusqlite::{Connection, params};
use std::time::{Duration, Instant};

pub(super) const BATCH_ROWS: usize = 256;
/// The longest wait for earlier readers before SQLite's log is left to a later save.
const LOG_WAIT: Duration = Duration::from_secs(5);
const TABLES: [&str; 3] = ["bundle_row", "bundle_key", "bundle_words"];
const STAGING: &str = "CREATE TEMP TABLE stage_row(bundle TEXT,n INTEGER,row TEXT);
CREATE TEMP TABLE stage_key(bundle TEXT,kind INTEGER,key TEXT,n INTEGER);
CREATE TEMP TABLE stage_words(bundle TEXT,n INTEGER,words TEXT);";
// Keys copied in index order fill the index from one end. In row order they would rewrite pages
// all over it, and other programs cannot save for that much longer (1664).
const SORT_KEYS: &str = "CREATE TEMP TABLE stage_sorted AS SELECT bundle,kind,key,n FROM temp.stage_key ORDER BY kind,key,n;
DROP TABLE temp.stage_key;
ALTER TABLE temp.stage_sorted RENAME TO stage_key;";

/// Checked rows in this connection's temporary tables, kept on disk until they are published.
pub(super) struct Staged {
    connection: Connection,
    pub(super) rows: u64,
}
impl Staged {
    /// Add rows after those already staged, in order.
    pub(super) fn add(
        &mut self,
        name: &str,
        rows: &[Parsed],
        deadline: Deadline<'_>,
    ) -> Result<(), CacheError> {
        for chunk in rows.chunks(BATCH_ROWS) {
            sql_deadline(&self.connection, deadline)?;
            let tx = self
                .connection
                .unchecked_transaction()
                .map_err(|error| db_error(error))?;
            insert(&tx, name, self.rows as usize, chunk)?;
            tx.commit().map_err(|error| db_error(error))?;
            self.rows += chunk.len() as u64;
        }
        Ok(())
    }
}

/// What must still hold when a publication replaces the stored copy.
pub(super) struct Claim<'a> {
    pub holder: Option<&'a str>,
    pub newer_than_stored: Option<&'a str>,
}

impl Cache {
    pub(super) fn stage(&self) -> Result<Staged, CacheError> {
        let connection = self.owned_connection()?;
        connection
            .execute_batch(STAGING)
            .map_err(|error| db_error(error))?;
        Ok(Staged {
            connection,
            rows: 0,
        })
    }

    pub(super) fn publish<R: Row>(
        &self,
        bundle: &Bundle<R>,
        holder: Option<&str>,
        meta: &Meta,
        rows: Option<&[Parsed]>,
        deadline: Deadline<'_>,
    ) -> Result<bool, CacheError> {
        self.publish_if_newer(bundle, holder, meta, rows, deadline, None)
    }

    pub(super) fn publish_if_newer<R: Row>(
        &self,
        bundle: &Bundle<R>,
        holder: Option<&str>,
        meta: &Meta,
        rows: Option<&[Parsed]>,
        deadline: Deadline<'_>,
        newer_than_stored: Option<&str>,
    ) -> Result<bool, CacheError> {
        let claim = Claim {
            holder,
            newer_than_stored,
        };
        let Some(rows) = rows else {
            let connection = self.owned_connection()?;
            return self.replace(bundle, &claim, meta, &connection, false, deadline);
        };
        let mut staged = self.stage()?;
        staged.add(bundle.name, rows, deadline)?;
        self.publish_staged(bundle, &claim, meta, staged, deadline)
    }

    /// Replace the stored copy with the staged rows, in one transaction: a reader sees the whole
    /// old copy or the whole new one, and a stop leaves the old one and nothing else.
    pub(super) fn publish_staged<R: Row>(
        &self,
        bundle: &Bundle<R>,
        claim: &Claim<'_>,
        meta: &Meta,
        staged: Staged,
        deadline: Deadline<'_>,
    ) -> Result<bool, CacheError> {
        sql_deadline(&staged.connection, deadline)?;
        staged
            .connection
            .execute_batch(SORT_KEYS)
            .map_err(|error| db_error(error))?;
        self.replace(bundle, claim, meta, &staged.connection, true, deadline)
    }

    fn replace<R: Row>(
        &self,
        bundle: &Bundle<R>,
        claim: &Claim<'_>,
        meta: &Meta,
        connection: &Connection,
        rows: bool,
        deadline: Deadline<'_>,
    ) -> Result<bool, CacheError> {
        // Reserve the writer before reading ownership. A deferred read snapshot
        // cannot upgrade after a concurrent query owner commits a new WAL frame.
        self.publish_sql(deadline, || {
            let tx = write_transaction(connection, deadline)?;
            if !claim.holds(&tx, bundle)? {
                return Ok(false);
            }
            if rows {
                for table in TABLES {
                    tx.execute(
                        &format!("DELETE FROM {table} WHERE bundle=?1"),
                        [bundle.name],
                    )
                    .map_err(|error| db_error(error))?;
                    let stage = table.replacen("bundle_", "stage_", 1);
                    tx.execute(
                        &format!("INSERT INTO {table} SELECT * FROM temp.{stage}"),
                        [],
                    )
                    .map_err(|error| db_error(error))?;
                }
            }
            metadata(&tx, bundle.name, claim.holder, meta)?;
            tx.commit().map_err(|error| db_error(error))?;
            empty_log(connection);
            Ok(true)
        })
    }
}

/// Move the published rows from SQLite's log into the store while this process's turn to write is
/// still held. Otherwise its next save does that, and a question waits for it (1664). Readers that
/// began before the publication keep part of the log in use until they finish.
fn empty_log(connection: &Connection) {
    let end = Instant::now() + LOG_WAIT;
    loop {
        let left = connection.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |row| {
            Ok(row.get::<_, bool>(0)? || row.get::<_, i64>(2)? < row.get::<_, i64>(1)?)
        });
        // The copy is published either way, and a later save can still empty the log.
        if left != Ok(true) || Instant::now() >= end {
            return;
        }
        std::thread::park_timeout(Duration::from_millis(10));
    }
}

impl Claim<'_> {
    fn holds<R: Row>(&self, tx: &Connection, bundle: &Bundle<R>) -> Result<bool, CacheError> {
        if let Some(holder) = self.holder {
            let owned: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM bundle_sync WHERE name=?1 AND holder=?2)",
                    params![bundle.name, holder],
                    |row| row.get(0),
                )
                .map_err(|error| db_error(error))?;
            if !owned {
                return Ok(false);
            }
        }
        if let Some(date) = self.newer_than_stored
            && let Some(stored) = super::store::first_row(tx, bundle.name)?
        {
            let stored: R = serde_json::from_str(&stored).map_err(|_| CacheError::Encoding)?;
            if stored.data_date().ok_or(CacheError::Encoding)? >= date {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn insert(
    connection: &Connection,
    name: &str,
    start: usize,
    rows: &[Parsed],
) -> Result<(), CacheError> {
    for (index, row) in rows.iter().enumerate() {
        let index = (start + index) as i64;
        connection
            .execute(
                "INSERT INTO temp.stage_row VALUES(?1,?2,?3)",
                params![name, index, row.row],
            )
            .map_err(|error| db_error(error))?;
        for (key, value) in &row.keys.exact {
            connection
                .execute(
                    "INSERT INTO temp.stage_key VALUES(?1,?2,?3,?4)",
                    params![name, kind(*key), value.to_ascii_lowercase(), index],
                )
                .map_err(|error| db_error(error))?;
        }
        connection
            .execute(
                "INSERT INTO temp.stage_words(bundle,n,words) VALUES(?1,?2,?3)",
                params![name, index, row.keys.words.join(" ")],
            )
            .map_err(|error| db_error(error))?;
    }
    Ok(())
}

fn metadata(
    connection: &Connection,
    name: &str,
    holder: Option<&str>,
    meta: &Meta,
) -> Result<(), CacheError> {
    connection
        .execute(
            "INSERT INTO bundle VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(name) DO UPDATE SET \
        bytes=excluded.bytes,rows=excluded.rows,fresh_until=excluded.fresh_until,etag=excluded.etag,modified\
        =excluded.modified",
            params![name, meta.bytes as i64, meta.rows as i64, meta.fresh_until, meta.etag, meta.modified],
        )
        .map_err(|error| db_error(error))?;
    let rejections = serde_json::to_string(&meta.rejections).map_err(|_| CacheError::Encoding)?;
    connection.execute(
        "INSERT INTO bundle_rejection VALUES(?1,?2) ON CONFLICT(name) DO UPDATE SET rejections=excluded.rejections",
        params![name, rejections],
    ).map_err(|error| db_error(error))?;
    if let (Some(revision), Some(retrieved)) = (&meta.content_revision, meta.retrieved_at) {
        connection
            .execute(
                "INSERT INTO bundle_content VALUES(?1,?2,?3)",
                params![name, revision, retrieved],
            )
            .map_err(|error| db_error(error))?;
    }
    if let Some(holder) = holder {
        connection
            .execute(
                "DELETE FROM bundle_sync WHERE name=?1 AND holder=?2",
                params![name, holder],
            )
            .map_err(|error| db_error(error))?;
    }
    Ok(())
}
