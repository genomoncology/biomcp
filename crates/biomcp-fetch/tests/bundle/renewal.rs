//! A server answers while it replaces a large copy, tries again after a failure and leaves nothing
//! behind when it is stopped (1664).
use super::*;
use biomcp_fetch::{BundlePart, BundleSet, CacheError, Input, Read};
use rusqlite::{Connection, OptionalExtension};
use std::{io::Write, path::Path, time::Instant};

const ROWS: usize = 6000;
const PLAIN: RowFormat = RowFormat::NativeTsv {
    gzip: false,
    max_decoded_bytes: 16 * 1024 * 1024,
};
static PARTS: &[BundlePart] = &[
    BundlePart {
        name: "first",
        path: "/first",
        format: None,
    },
    BundlePart {
        name: "second",
        path: "/second.gz",
        format: Some(RowFormat::NativeTsv {
            gzip: true,
            max_decoded_bytes: 16 * 1024 * 1024,
        }),
    },
];
fn set(server: &support::Server) -> BundleSet<Gene> {
    BundleSet {
        spec: server.spec(&QUOTA, KeyUse::None),
        name: "large",
        parts: PARTS,
        format: PLAIN,
        fresh: Freshness::Days(7),
        row: PhantomData,
    }
}
fn part(copy: &str) -> String {
    let mut text = String::from("symbol\tband\tname\n");
    for n in 0..ROWS / 2 {
        text += &format!("G{n}\t{copy}\t{copy} gene {n}\n");
    }
    text
}
fn gzip(text: &str) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap()
}
fn reply(server: &support::Server, body: &[u8]) {
    let mut bytes = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    server.next().bytes(bytes);
}
fn sync(fetch: &Fetch, set: &BundleSet<Gene>, server: &support::Server, copy: &str) {
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(set));
        reply(server, part(copy).as_bytes());
        reply(server, &gzip(&part(copy)));
        let rows = call.join().unwrap().unwrap().rows;
        assert_eq!(rows, ROWS as u64, "the {copy} copy is not whole");
    });
}
/// Every way a reader finds rows agrees that `copy` is whole and the other one is absent.
fn assert_whole(fetch: &Fetch, set: &BundleSet<Gene>, copy: &str) {
    let other = if copy == "OLD" { "NEW" } else { "OLD" };
    let count = |find| {
        let leg = fetch.leg(set.spec, fetch.deadline(machine_wait(BUNDLE_READ_WAIT)));
        let (rows, info) = leg.stored_set_rows(set, find).unwrap();
        assert_eq!(info.rows, ROWS as u64, "{copy} metadata");
        assert!(
            rows.iter().all(|row| row.value.band == copy),
            "a reader saw both copies"
        );
        rows.len()
    };
    for (find, expected) in [
        (Find::Exact(KeyKind::Band, copy), ROWS),
        (Find::Exact(KeyKind::Band, other), 0),
        (Find::Prefix(KeyKind::Symbol, "G17"), 2 * 111),
        (Find::AnyExact(KeyKind::Symbol, &["G1", "G2"]), 4),
        (Find::Words(copy), ROWS),
        (Find::Words(other), 0),
        (Find::ExactOrUnindexed(KeyKind::Alias, "none"), ROWS),
    ] {
        assert_eq!(count(find), expected, "{copy} rows for {find:?}");
    }
}
/// Every stored row, whether or not a reader would see it.
fn rows(db: &Connection) -> usize {
    let count: i64 = db
        .query_row("SELECT count(*) FROM bundle_row", [], |row| row.get(0))
        .unwrap();
    usize::try_from(count).unwrap()
}

/// A question whose reply cannot be saved, because a copy is being put in place, is answered at
/// once and says that it was not saved. Readers see the whole old copy until the new one is whole.
#[test]
fn questions_are_answered_while_a_large_copy_is_put_in_place() {
    let server = support::Server::new();
    let set = set(&server);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    sync(&fetch, &set, &server, "OLD");
    let answer = || {
        let leg = fetch.leg(set.spec, fetch.deadline(machine_wait(BUNDLE_READ_WAIT * 6)));
        let endpoint = set.spec.get("/answer").fresh(Freshness::Hours(1));
        let reply = leg.fresh(true);
        let answered = reply
            .call(
                &endpoint,
                Input::Params(&[]),
                Read::<support::Answer>::json(),
            )
            .unwrap()
            .value
            .answer;
        assert!(answered);
        reply.finish().cache_problems
    };
    // Each question runs beside readers of the copy that is being replaced.
    let ask = |copy: &str| {
        std::thread::scope(|scope| {
            let question = scope.spawn(answer);
            server.next().ok();
            while !question.is_finished() {
                assert_whole(&fetch, &set, copy);
            }
            question.join().unwrap()
        })
    };
    let db = Connection::open(&path).unwrap();
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(&set));
        reply(&server, part("NEW").as_bytes());
        let second = server.next();
        // The new copy is ready to go in, and cannot until this ends.
        db.execute_batch("BEGIN IMMEDIATE").unwrap();
        let mut bytes = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
        bytes.extend(gzip(&part("NEW")));
        second.bytes(bytes);
        let started = Instant::now();
        for _ in 0..5 {
            assert_eq!(
                ask("OLD"),
                [CacheError::Busy],
                "an unsaved reply must say so"
            );
        }
        // The first can reach the store before the copy does, and then waits 3 seconds for it.
        let waited = started.elapsed();
        assert!(
            waited < Duration::from_secs(20),
            "five questions waited {waited:?} for the new copy"
        );
        assert!(!call.is_finished());
        db.execute_batch("ROLLBACK").unwrap();
        call.join().unwrap().unwrap();
    });
    assert_whole(&fetch, &set, "NEW");
    assert_eq!(rows(&db), ROWS, "old rows stayed");
    assert_eq!(ask("NEW"), [], "replies must be saved again afterwards");
}

#[test]
fn a_part_that_fails_halfway_keeps_the_old_copy_and_no_file() {
    let server = support::Server::new();
    let set = set(&server);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    sync(&fetch, &set, &server, "OLD");
    let whole = gzip(&part("NEW"));
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(&set));
        reply(&server, part("NEW").as_bytes());
        // Complete as a download, but its text stops after thousands of good rows.
        reply(&server, &whole[..whole.len() * 3 / 4]);
        let error = call.join().unwrap().unwrap_err();
        assert!(
            matches!(&error, biomcp_fetch::RequestError::Source(error)
                if error.reason == biomcp_types::Reason::BadReply),
            "{error:?}"
        );
    });
    assert_whole(&fetch, &set, "OLD");
    let db = Connection::open(&path).unwrap();
    assert_eq!(rows(&db), ROWS);
    // The good first part is kept for the next try; the broken one is not.
    let kept: Vec<String> = db
        .prepare("SELECT name FROM bundle_sync WHERE holder IS NULL AND bytes=total")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(kept, ["large"]);
    assert_eq!(files(&path), 1);
}
fn files(store: &Path) -> usize {
    std::fs::read_dir(store.with_extension("parts"))
        .unwrap()
        .count()
}

/// A killed process leaves its downloads and their claims. The next start removes them, but not
/// a download that another process is writing.
#[test]
fn a_start_removes_the_downloads_a_killed_server_left() {
    let server = support::Server::with_reply_timeout(machine_wait(Duration::from_secs(60)));
    let set: &'static BundleSet<Gene> = Box::leak(Box::new(set(&server)));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    let db = Connection::open(&path).unwrap();
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(set));
        reply(&server, part("NEW").as_bytes());
        let held = server.next();
        // The first part is saved and the second is arriving. Leave the same two without an owner.
        let live: Vec<(String, String, String)> = db
            .prepare("SELECT name,url,part FROM bundle_sync WHERE holder IS NOT NULL ORDER BY name")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(live.len(), 2);
        for (n, (name, url, part)) in live.iter().enumerate() {
            let left = Path::new(part).with_file_name(format!(".tmpleft0{n}"));
            std::fs::copy(part, &left).unwrap();
            db.execute(
                "INSERT INTO bundle_sync VALUES(?1,'gone',?2,?3,?4,0,NULL,NULL)",
                rusqlite::params![
                    format!("killed/{name}"),
                    i64::MAX,
                    url,
                    left.to_str().unwrap()
                ],
            )
            .unwrap();
        }
        assert_eq!(files(&path), 4);
        let starting = cached(&path);
        let scheduled: &'static dyn ScheduledBundle = set;
        let _server = ScheduledRefresh::start(&starting, [scheduled].into_iter(), None).unwrap();
        let watchdog = Instant::now() + machine_wait(Duration::from_secs(30));
        while files(&path) > 2 {
            assert!(Instant::now() < watchdog, "a killed server's files stayed");
            std::thread::park_timeout(Duration::from_millis(5));
        }
        assert!(live.iter().all(|(_, _, part)| Path::new(part).exists()));
        let mut bytes = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
        bytes.extend(gzip(&part("NEW")));
        held.bytes(bytes);
        call.join().unwrap().unwrap();
    });
    assert_eq!(files(&path), 0, "a published set left a file");
    let claims: Option<String> = db
        .query_row("SELECT name FROM bundle_sync", [], |row| row.get(0))
        .optional()
        .unwrap();
    assert_eq!(claims, None);
}

#[test]
fn a_failed_refresh_is_tried_again_after_an_hour_or_when_the_source_says() {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    const HOUR: Duration = Duration::from_secs(60 * 60);
    let server = support::Server::new();
    let bundle = declared(&server);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    sync_reply(&fetch, &bundle, &server, 200, "", TSV).unwrap();
    let db = Connection::open(&path).unwrap();
    let refresh = |interval, status, headers: &str| {
        db.execute("UPDATE bundle SET fresh_until=0", []).unwrap();
        std::thread::scope(|scope| {
            let call = scope.spawn(|| bundle.refresh_if_due(&fetch, interval));
            server.next().respond(status, headers, TSV);
            call.join().unwrap()
        })
    };
    let (wait, result) = refresh(None, 403, "");
    assert!(result.is_err());
    assert_eq!(wait, HOUR);
    let (wait, result) = refresh(None, 429, "Retry-After: 7200\r\n");
    assert!(result.is_err());
    assert_eq!(wait, 2 * HOUR, "the source's own time was ignored");
    let (wait, result) = refresh(Some(Duration::from_secs(10)), 403, "");
    assert!(result.is_err());
    assert_eq!(
        wait,
        Duration::from_secs(10),
        "a shorter period still holds"
    );
    let (wait, result) = refresh(None, 200, "");
    assert!(result.unwrap().is_some());
    assert_eq!(wait, DAY, "a success must wait its full period");
}

#[test]
fn a_server_waits_before_its_first_refresh() {
    assert_eq!(
        FetchConfig::default()
            .hosted_bundle_start_delay_seconds
            .get(),
        300
    );
    let server = support::Server::new();
    let bundle: &'static Bundle<Gene> = Box::leak(Box::new(declared(&server)));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = Fetch::open(FetchConfig {
        cache: Some(path.clone()),
        hosted_bundle_start_delay_seconds: NonZeroU32::MIN,
        ..Default::default()
    })
    .unwrap();
    sync_reply(&fetch, bundle, &server, 200, "", TSV).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE bundle SET fresh_until=0", [])
        .unwrap();
    let started = Instant::now();
    let scheduled: &'static dyn ScheduledBundle = bundle;
    let _server = ScheduledRefresh::start(&fetch, [scheduled].into_iter(), None).unwrap();
    let request = server.next();
    assert!(started.elapsed() >= Duration::from_secs(1));
    request.respond(200, "", TSV);
}

/// BioMCP 1.0.1 shares this store. When a process has slept past its claim, 1.0.1 may take the
/// claim over and publish, and the late process must then change nothing.
#[test]
fn a_late_swap_spares_a_copy_that_another_program_published_since() {
    let server = support::Server::new();
    let set = set(&server);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    sync(&fetch, &set, &server, "OLD");
    let db = Connection::open(&path).unwrap();
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(&set));
        reply(&server, part("LATE").as_bytes());
        let second = server.next();
        // What 1.0.1 leaves once it has taken the claim, published and ended the claim.
        db.execute_batch(
            "BEGIN IMMEDIATE;
            UPDATE bundle_row SET row=replace(row,'OLD','NEW');
            UPDATE bundle_key SET key='new' WHERE key='old';
            UPDATE bundle_words SET words=replace(words,'OLD','NEW');
            DELETE FROM bundle_sync WHERE name='large';
            COMMIT;",
        )
        .unwrap();
        let mut bytes = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
        bytes.extend(gzip(&part("LATE")));
        second.bytes(bytes);
        let error = call.join().unwrap().unwrap_err();
        assert!(
            matches!(&error, biomcp_fetch::RequestError::Source(error)
                if error.reason == biomcp_types::Reason::Unavailable),
            "{error:?}"
        );
    });
    assert_whole(&fetch, &set, "NEW");
    assert_eq!(rows(&db), ROWS, "the late copy left rows");
}

/// The new copy ends its claim in the same moment it appears, before its downloads are removed.
/// A server killed between the two leaves a file that no claim names.
#[test]
fn a_start_removes_a_download_that_no_claim_names() {
    let server = support::Server::new();
    let set: &'static BundleSet<Gene> = Box::leak(Box::new(set(&server)));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    // A finished download that its owner kept for the next try is claimed by nobody either, but
    // it is named, and stays.
    let whole = gzip(&part("NEW"));
    std::thread::scope(|scope| {
        let call = scope.spawn(|| fetch.sync_set(set));
        reply(&server, part("NEW").as_bytes());
        reply(&server, &whole[..whole.len() / 2]);
        call.join().unwrap().unwrap_err();
    });
    assert_eq!(files(&path), 1);
    let parts = path.with_extension("parts");
    std::fs::write(parts.join(".tmpleft01"), "whole").unwrap();
    std::fs::write(parts.join("someone-elses"), "file").unwrap();
    // Another program locks its new file a moment before it claims it.
    let in_use = std::fs::File::create(parts.join(".tmpinuse1")).unwrap();
    in_use.try_lock().unwrap();
    let starting = cached(&path);
    let scheduled: &'static dyn ScheduledBundle = set;
    let _server = ScheduledRefresh::start(&starting, [scheduled].into_iter(), None).unwrap();
    let watchdog = Instant::now() + machine_wait(Duration::from_secs(10));
    while parts.join(".tmpleft01").exists() {
        assert!(Instant::now() < watchdog, "a killed server's file stayed");
        std::thread::park_timeout(Duration::from_millis(5));
    }
    // The start removes files inside one write, so this waits until it has looked at them all.
    let db = Connection::open(&path).unwrap();
    db.busy_timeout(machine_wait(Duration::from_secs(10)))
        .unwrap();
    db.execute_batch("BEGIN IMMEDIATE; ROLLBACK").unwrap();
    assert!(parts.join("someone-elses").exists());
    assert!(
        parts.join(".tmpinuse1").exists(),
        "a file in use was removed"
    );
    assert_eq!(files(&path), 3, "the kept download was removed");
}

/// A real kill in the middle of the transaction. The next start removes the download, and a source
/// that then answers "unchanged" brings no new copy, so nothing old may be left for one to clear.
#[test]
fn a_server_killed_while_it_puts_a_copy_in_place_leaves_the_old_copy_and_nothing_else() {
    let server = support::Server::new();
    let bundle: &'static Bundle<Gene> = Box::leak(Box::new(declared(&server)));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = cached(&path);
    let copy = |name: &str| {
        std::iter::once("symbol\tband\tname\n".to_owned())
            .chain((0..ROWS).map(|n| format!("G{n}\t{name}\t{name} gene {n}\n")))
            .collect::<String>()
    };
    let old = "ETag: \"old\"\r\n";
    sync_reply(&fetch, bundle, &server, 200, old, &copy("OLD")).unwrap();
    let whole = || {
        let reader = cached(&path).offline();
        let leg = reader.leg(bundle.spec, reader.deadline(machine_wait(BUNDLE_READ_WAIT)));
        let found = |find| leg.rows(bundle, find).unwrap().len();
        assert_eq!(found(Find::Exact(KeyKind::Band, "OLD")), ROWS);
        assert_eq!(found(Find::Words("OLD")), ROWS);
        assert_eq!(found(Find::Prefix(KeyKind::Symbol, "G")), ROWS);
    };
    let db = Connection::open(&path).unwrap();
    // The new copy's rows, keys and words are all written, and its last step never ends.
    db.execute_batch(
        "UPDATE bundle SET fresh_until=0;
        CREATE VIEW endless AS WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c) SELECT x FROM c;
        CREATE TRIGGER stall BEFORE UPDATE ON bundle
            BEGIN SELECT count(*) FROM endless; END;",
    )
    .unwrap();
    db.busy_timeout(Duration::ZERO).unwrap();
    let child = Child::start(&path, server.base, "killed");
    server
        .next()
        .respond(200, "ETag: \"new\"\r\n", &copy("NEW"));
    let watchdog = Instant::now() + machine_wait(Duration::from_secs(30));
    while db.execute_batch("BEGIN IMMEDIATE; ROLLBACK").is_ok() {
        assert!(Instant::now() < watchdog, "the copy was never put in place");
        std::thread::park_timeout(Duration::from_millis(5));
    }
    whole();
    drop(child);
    whole();
    assert_eq!(rows(&db), ROWS, "a killed server left rows");
    assert_eq!(files(&path), 1, "its download was there when it died");
    db.execute_batch("DROP TRIGGER stall; DROP VIEW endless")
        .unwrap();
    let scheduled: &'static dyn ScheduledBundle = bundle;
    let starting = cached(&path);
    let _server = ScheduledRefresh::start(&starting, [scheduled].into_iter(), None).unwrap();
    let watchdog = Instant::now() + machine_wait(Duration::from_secs(10));
    while files(&path) > 0 {
        assert!(Instant::now() < watchdog, "a killed server's file stayed");
        std::thread::park_timeout(Duration::from_millis(5));
    }
    sync_reply(&starting, bundle, &server, 304, old, "").unwrap();
    whole();
    assert_eq!(rows(&db), ROWS);
}

/// A swap that cannot finish, as on a full disk, leaves the old copy and no other row, whether it
/// stops among the rows or at the last step, after every table is written.
#[test]
fn a_swap_that_fails_leaves_no_new_rows() {
    for stop in ["INSERT ON bundle_row WHEN NEW.n>=3000", "UPDATE ON bundle"] {
        let server = support::Server::new();
        let set = set(&server);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("cache.sqlite");
        let fetch = cached(&path);
        sync(&fetch, &set, &server, "OLD");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(&format!(
            "CREATE TRIGGER full BEFORE {stop} BEGIN SELECT RAISE(ABORT,'full'); END;"
        ))
        .unwrap();
        std::thread::scope(|scope| {
            let call = scope.spawn(|| fetch.sync_set(&set));
            reply(&server, part("NEW").as_bytes());
            reply(&server, &gzip(&part("NEW")));
            call.join().unwrap().unwrap_err();
        });
        assert_whole(&fetch, &set, "OLD");
        assert_eq!(rows(&db), ROWS, "new rows stayed after a stop at {stop}");
    }
}

#[test]
fn a_source_that_asks_for_an_endless_wait_does_not_stop_the_other_refreshes() {
    let server = support::Server::new();
    let first: &'static Bundle<Gene> = Box::leak(Box::new(declared(&server)));
    let mut second = declared(&server);
    second.name = "second";
    let second: &'static Bundle<Gene> = Box::leak(Box::new(second));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let fetch = Fetch::open(FetchConfig {
        cache: Some(path.clone()),
        hosted_bundle_start_delay_seconds: NonZeroU32::MIN,
        ..Default::default()
    })
    .unwrap();
    sync_reply(&fetch, first, &server, 200, "", TSV).unwrap();
    sync_reply(&fetch, second, &server, 200, "", TSV).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE bundle SET fresh_until=0", [])
        .unwrap();
    let scheduled: [&'static dyn ScheduledBundle; 2] = [first, second];
    let _server = ScheduledRefresh::start(&fetch, scheduled.into_iter(), None).unwrap();
    let endless = format!("Retry-After: {}\r\n", u64::MAX);
    server.next().respond(429, &endless, TSV);
    server.next().respond(200, "", TSV);
}
