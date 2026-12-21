//! Public stored article searches retain snapshots, headers and local failures.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "Public store and concurrency contracts own isolated fixture I/O and abort on invalid fixture setup"
)]

use biomcp_fetch::{
    CacheError, Fetch, FetchConfig, Mode, PacingOverride, PacingRate, ReplayCache, RequestError,
    SourcePacing,
};
use biomcp_query::{Ctx, Outcome};
use biomcp_test_support::recordings as recording_support;
use biomcp_test_support::wait::machine_wait;
use biomcp_types::{ArticlePage, ArticleSearch, ReplyData, Request, Status};
use std::{path::PathBuf, time::Duration};
fn recordings(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies/article/search")
        .join(name)
}
fn fetch(name: &str, cache: ReplayCache) -> Fetch {
    fetch_paced(name, cache, SourcePacing::default())
}
fn fetch_paced(name: &str, cache: ReplayCache, source_pacing: SourcePacing) -> Fetch {
    Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: recordings(name),
        },
        replay_cache: Some(cache),
        source_pacing,
        cache_owners: vec![biomcp_query::store::OWNER],
        ..FetchConfig::default()
    })
    .unwrap()
}
/// NCBI paced at one request per `seconds`. Local SQLite work is bounded in wall time by what
/// remains of a replay budget, so budget tests scale replay time up to leave seconds, not
/// milliseconds, for it under gate load (1250).
fn ncbi_paced(seconds: u16) -> SourcePacing {
    let mut pacing = SourcePacing::default();
    pacing
        .insert(
            biomcp_adapters::pubmed::SPEC.quota,
            PacingOverride {
                rate: Some(PacingRate {
                    requests: 1,
                    seconds,
                }),
                ..PacingOverride::default()
            },
        )
        .unwrap();
    pacing
}
fn query(pool: Option<&str>, offset: u32) -> ArticleSearch {
    let query: ArticleSearch =
        serde_json::from_str(r#"{"text":"AKT1 E17K","exact_term":true,"limit":2}"#).unwrap();
    // These tests time snapshots and budgets; the NCBI open-access check would add one more
    // NCBI request per page and can push a two-second budget over under quota spacing (1072).
    query
        .page(offset, pool.map(|value| value.parse().unwrap()))
        .without_access_lookup()
}
fn run(fetch: &Fetch, query: ArticleSearch, fresh: bool) -> Outcome {
    run_within(fetch, query, fresh, machine_wait(Duration::from_secs(20)))
}
fn run_within(fetch: &Fetch, query: ArticleSearch, fresh: bool, budget: Duration) -> Outcome {
    biomcp_query::run(
        &Ctx {
            fetch,
            budget,
            fresh,
            ncbi_email: None,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
            label_bytes: biomcp_query::LABEL_BYTES,
            trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
        },
        &Request::SearchArticle(query),
    )
}
fn page(out: Outcome) -> (biomcp_types::PageInfo, ArticlePage) {
    assert_eq!(
        out.local, None,
        "Article pages must preserve their snapshot and paging contract"
    );
    assert_eq!(
        out.status(),
        Status::Complete,
        "Article pages must preserve their snapshot and paging contract: {:?}",
        out.sources
    );
    let ReplyData::ArticlePage {
        body: Some(page), ..
    } = out.body
    else {
        panic!("article page")
    };
    (out.page.unwrap(), page)
}
#[test]
fn expiring_one_snapshot_does_not_expire_its_replacement() {
    let cache = ReplayCache::temporary().unwrap();
    let fetch = fetch("synthetic-small", cache);
    let (first, _) = page(run(&fetch, query(None, 0), false));
    let old = first.pool.unwrap();
    let (second, _) = page(run(&fetch, query(None, 0), true));
    let new = second.pool.unwrap();
    let connection = fetch.cache_access().unwrap().connect().unwrap();
    connection
        .execute("UPDATE pool SET expires=0 WHERE id=?1", [old.id.as_str()])
        .unwrap();
    assert!(matches!(
        run(&fetch, query(Some(old.id.as_str()), 0), false).body,
        ReplyData::PoolError { mismatch: false }
    ));
    assert_eq!(
        page(run(&fetch, query(Some(new.id.as_str()), 0), false))
            .0
            .pool,
        Some(new)
    );
}
#[test]
fn store_corruption_and_exhausted_budget_remain_typed_local_failures() {
    let cache = ReplayCache::temporary().unwrap();
    let fetch = fetch("synthetic-small", cache);
    let (first, _) = page(run(&fetch, query(None, 0), false));
    let id = first.pool.unwrap().id;
    fetch
        .cache_access()
        .unwrap()
        .connect()
        .unwrap()
        .execute(
            "UPDATE pool SET outcomes='invalid' WHERE id=?1",
            [id.as_str()],
        )
        .unwrap();
    let out = run(&fetch, query(Some(id.as_str()), 0), false);
    assert_eq!(out.status(), Status::Failed);
    assert_eq!(out.local, Some(RequestError::Cache(CacheError::Encoding)));
    assert!(out.sources.is_empty());
    fetch
        .cache_access()
        .unwrap()
        .connect()
        .unwrap()
        .execute_batch("ALTER TABLE pool_current RENAME COLUMN request_key TO corrupt_key")
        .unwrap();
    let sql_failure = run(&fetch, query(None, 0), false);
    assert_eq!(
        sql_failure.local,
        Some(RequestError::Cache(CacheError::Database))
    );
    assert!(sql_failure.sources.is_empty());
    let out = biomcp_query::run(
        &Ctx {
            fetch: &fetch,
            budget: Duration::ZERO,
            fresh: false,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
            label_bytes: biomcp_query::LABEL_BYTES,
            trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
            ncbi_email: None,
        },
        &Request::SearchArticle(query(None, 0)),
    );
    assert_eq!(out.local, Some(RequestError::Cache(CacheError::Busy)));
}
#[test]
fn concurrent_commands_publish_distinct_complete_snapshots() {
    let cache = ReplayCache::temporary().unwrap();
    let fetch = fetch("synthetic-small", cache);
    page(run(&fetch, query(None, 0), false));
    let outcomes = std::thread::scope(|scope| {
        let one = scope.spawn(|| run(&fetch, query(None, 0), true));
        let two = scope.spawn(|| run(&fetch, query(None, 0), true));
        [one.join().unwrap(), two.join().unwrap()]
    });
    let mut ids = std::collections::BTreeSet::new();
    for outcome in outcomes {
        let (p, items) = page(outcome);
        let id = p.pool.unwrap().id;
        assert!(ids.insert(id.to_string()));
        assert_eq!(items.items.len(), 2);
        assert_ne!(items.items[0].pmid, items.items[1].pmid);
    }
    for id in ids {
        assert_eq!(
            page(run(&fetch, query(Some(&id), 0), false)).1.items.len(),
            2
        );
    }
}

#[test]
fn search_and_hydration_share_one_budget_while_pool_age_uses_wall_time() {
    let cache = ReplayCache::temporary().unwrap();
    let fetch = fetch("synthetic-deadline", cache);
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // The replay search takes 1 s and the title read 14 s, under PubMed's 15 s request limit, so
    // 14.5 s fits only the search. Local SQLite work is bounded in wall time by what remains
    // (1250), so 13.5 s remain for storing the pool, and the retry keeps 16 s after its read.
    let first = run_within(&fetch, query(None, 0), false, Duration::from_millis(14_500));
    assert_eq!(first.status(), Status::Failed);
    assert_eq!(first.local, None);
    assert_eq!(
        first.sources[0].reason,
        Some(biomcp_types::Reason::DeadlineExceeded)
    );
    let biomcp_types::StepKind::Fresh = first.next[0].0 else {
        panic!("fresh action")
    };
    let biomcp_query::Action::Run {
        request: Request::SearchArticle(retry),
        ..
    } = first.next[0].1.clone()
    else {
        panic!("retry retains pool")
    };
    assert!(retry.pool().is_some());
    let (p, _) = page(run_within(&fetch, retry, false, Duration::from_secs(30)));
    let pool = p.pool.unwrap();
    let after = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!((before..=after).contains(&pool.created));
    assert_eq!(pool.expires - pool.created, 86400);
}

#[test]
fn concurrent_hydration_retains_accepted_headers_and_snapshot_metadata() {
    let cache = ReplayCache::temporary().unwrap();
    let fetch = fetch("synthetic-retry", cache);
    let first = run(&fetch, query(None, 0), false);
    let info = first.page.unwrap().pool.unwrap();
    let ReplyData::ArticlePage {
        body: Some(before), ..
    } = first.body
    else {
        panic!("article page")
    };
    assert!(before.items[0].header.is_none());
    let outcomes = std::thread::scope(|scope| {
        let one = scope.spawn(|| run(&fetch, query(Some(info.id.as_str()), 0), true));
        let two = scope.spawn(|| run(&fetch, query(Some(info.id.as_str()), 0), true));
        [one.join().unwrap(), two.join().unwrap()]
    });
    for out in outcomes {
        let (page, items) = page(out);
        assert_eq!(page.pool, Some(info.clone()));
        assert!(items.items[0].header.is_some());
        assert_eq!(items.items[1], before.items[1]);
    }
    let (_, items) = page(run(&fetch, query(Some(info.id.as_str()), 0), false));
    assert!(items.items.iter().all(|i| i.header.is_some()));
}

#[test]
fn sequential_replay_commands_receive_new_budgets_after_provider_quota_waits() {
    let cache = ReplayCache::temporary().unwrap();
    // Each budget is five NCBI intervals, as 2 s was at the keyless 0.4 s spacing.
    let fetch = fetch_paced("synthetic-small", cache, ncbi_paced(7));
    for _ in 0..6 {
        page(run_within(
            &fetch,
            query(None, 0),
            true,
            Duration::from_secs(35),
        ));
    }
}
#[test]
fn replay_stages_count_elapsed_response_time_once_when_waiting_for_quota() {
    let directory = tempfile::tempdir().unwrap();
    let pubmed = directory.path().join("pubmed");
    std::fs::create_dir(&pubmed).unwrap();
    for entry in std::fs::read_dir(recordings("synthetic-small").join("pubmed")).unwrap() {
        let entry = entry.unwrap();
        let mut value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(entry.path()).unwrap()).unwrap();
        let delay = if value["method"] == "GET" { 14_000 } else { 0 };
        for exchange in value["exchanges"].as_array_mut().unwrap() {
            exchange["delay_ms"] = delay.into();
        }
        std::fs::write(
            pubmed.join(entry.file_name()),
            serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();
    }
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().to_owned(),
        },
        // The 14 s search overlaps the 28 s spacing; the search and the title read's 14 s wait
        // each stay under PubMed's 15 s request limit.
        source_pacing: ncbi_paced(28),
        cache_owners: vec![biomcp_query::store::OWNER],
        ..Default::default()
    })
    .unwrap();
    let out = biomcp_query::run(
        &Ctx {
            fetch: &fetch,
            // Counted once, the search and title read take 28 s; counted twice, 42 s. Local
            // SQLite work is bounded in wall time by what remains, here 13 s (1250).
            budget: Duration::from_secs(41),
            fresh: true,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
            label_bytes: biomcp_query::LABEL_BYTES,
            trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
            ncbi_email: None,
        },
        // The NCBI open-access lookup is a third NCBI request with its own spacing; this contract
        // counts the search and title read only.
        &Request::SearchArticle(query(None, 0).without_access_lookup()),
    );
    page(out);
}
#[test]
fn overlapping_replay_commands_complete_without_adding_each_others_spend() {
    let cache = ReplayCache::temporary().unwrap();
    // Each budget is five NCBI intervals, as 2 s was at the keyless 0.4 s spacing. Waits for a
    // slot behind the other command stay under PubMed's 15 s request limit.
    let fetch = fetch_paced("synthetic-small", cache, ncbi_paced(3));
    let budget = Duration::from_secs(15);
    for _ in 0..3 {
        let outcomes = std::thread::scope(|scope| {
            let one = scope.spawn(|| run_within(&fetch, query(None, 0), true, budget));
            let two = scope.spawn(|| run_within(&fetch, query(None, 0), true, budget));
            [one.join().unwrap(), two.join().unwrap()]
        });
        let ids = outcomes
            .into_iter()
            .map(|out| page(out).0.pool.unwrap().id.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids.len(), 2);
    }
}

fn current_rows(fetch: &Fetch, pool: &str) -> i64 {
    let connection = fetch.cache_access().unwrap().connect().unwrap();
    connection
        .query_row(
            "SELECT count(*) FROM pool_current WHERE pool=?1",
            [pool],
            |row| row.get(0),
        )
        .unwrap()
}
#[test]
fn stale_summary_fallback_stays_partial_when_its_page_is_read_offline() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("case");
    let cache = ReplayCache::create_case_with_owners(&path, &[]).unwrap();
    let recordings = directory.path().join("recordings");
    recording_support::copy_capture(
        &self::recordings("synthetic-small"),
        &recordings,
        |_, record| {
            recording_support::cache_acquisition(record, 42);
        },
    )
    .unwrap();
    let replay = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: recordings },
        replay_cache: Some(cache),
        cache_owners: vec![biomcp_query::store::OWNER],
        ..Default::default()
    })
    .unwrap();
    let (first, _) = page(run(&replay, query(None, 0), false));
    let id = first.pool.unwrap().id;
    assert_eq!(current_rows(&replay, id.as_str()), 1);
    let connection = replay.cache_access().unwrap().connect().unwrap();
    connection
        .execute_batch("UPDATE pool_item SET checked=0,header=NULL; UPDATE reply SET fresh_until=0")
        .unwrap();
    drop(connection);
    drop(replay);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let live = Fetch::open(FetchConfig {
        cache: Some(path.join("replay.sqlite")),
        proxy: Some(biomcp_fetch::Secret::new(format!("http://{address}"))),
        cache_owners: vec![biomcp_query::store::OWNER],
        ..Default::default()
    })
    .unwrap();
    let first = run(&live, query(Some(id.as_str()), 0), false);
    assert_eq!(first.local, None);
    assert_eq!(first.status(), Status::Partial);
    assert_eq!(first.sources[0].state, biomcp_types::SourceState::Stale);
    // A page that turned partial must stop answering new searches.
    assert_eq!(current_rows(&live, id.as_str()), 0);
    let biomcp_query::Action::Run {
        request: Request::SearchArticle(retry),
        fresh: true,
    } = first
        .next
        .iter()
        .find(|step| step.0 == biomcp_types::StepKind::Fresh)
        .unwrap()
        .1
        .clone()
    else {
        panic!("fresh replacement")
    };
    assert!(retry.pool().is_none());
    drop(live);
    let offline = Fetch::open(FetchConfig {
        cache: Some(path.join("replay.sqlite")),
        mode: Mode::Offline,
        cache_owners: vec![biomcp_query::store::OWNER],
        ..Default::default()
    })
    .unwrap();
    let repeated = run(&offline, query(Some(id.as_str()), 0), false);
    assert_eq!(repeated.local, None);
    assert_eq!(repeated.status(), Status::Partial);
    assert_eq!(repeated.sources, first.sources);
    let ReplyData::ArticlePage {
        body: Some(body), ..
    } = repeated.body
    else {
        panic!("article page")
    };
    assert!(body.items.iter().all(|i| i.header.is_some()));
}

fn delayed_litsense_recordings(root: &std::path::Path) -> PathBuf {
    let recordings = root.join("recordings");
    let source_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies/article/litsense/full-window");
    recording_support::copy_capture(&source_dir, &recordings, |_, record| {
        if record["url"]
            .as_str()
            .is_some_and(|url| url.contains("esummary"))
        {
            let exchanges = record["exchanges"].as_array_mut().unwrap();
            let first = exchanges.first_mut().unwrap();
            let retry_exchange = first.clone();
            first
                .as_object_mut()
                .unwrap()
                .insert("delay_ms".into(), 14_000.into());
            exchanges.push(retry_exchange);
        }
    })
    .unwrap();
    recordings
}

#[test]
fn litsense_preserves_hits_as_partial_when_pubmed_hydration_times_out() {
    let directory = tempfile::tempdir().unwrap();
    let recordings = delayed_litsense_recordings(directory.path());
    let cache = ReplayCache::temporary().unwrap();
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: recordings },
        replay_cache: Some(cache),
        cache_owners: vec![biomcp_query::store::OWNER],
        ..Default::default()
    })
    .unwrap();
    let query = serde_json::from_str::<ArticleSearch>(
        r#"{"text":"xqzvw zzyzxq kinase","exact_term":true,"source":["litsense"]}"#,
    )
    .unwrap()
    .without_access_lookup();
    let first = run_within(&fetch, query, false, Duration::from_secs(5));
    assert_eq!(first.local, None);
    assert_eq!(first.status(), Status::Partial);
    let page_info = first.page.as_ref().unwrap();
    assert_eq!((page_info.total, page_info.returned), (7, 7));
    let pool = page_info.pool.as_ref().unwrap();
    let ReplyData::ArticlePage {
        body: Some(body), ..
    } = &first.body
    else {
        panic!("article page: {:?}", first.body);
    };
    assert_eq!(body.items.len(), 7, "all matched LitSense hits survive");
    assert!(
        body.items
            .iter()
            .all(|item| item.pmid.is_some() && item.header.is_none())
    );
    let litsense = first
        .sources
        .iter()
        .find(|s| s.source == biomcp_types::Source::LitSense)
        .unwrap();
    assert_eq!(litsense.state, biomcp_types::SourceState::Ok);
    assert_eq!(litsense.retrieved_count, Some(7));
    let pubmed = first
        .sources
        .iter()
        .find(|s| s.source == biomcp_types::Source::PubMed)
        .unwrap();
    assert_eq!(pubmed.state, biomcp_types::SourceState::Failed);
    assert_eq!(pubmed.reason, Some(biomcp_types::Reason::DeadlineExceeded));
    assert!(pubmed.notices.iter().any(|notice| matches!(
        notice,
        biomcp_types::SourceNotice::RequestGuidance { message, .. }
            if message.contains("PubMed title hydration failed")
    )));
    let biomcp_query::Action::Run {
        request: Request::SearchArticle(retry),
        fresh: true,
    } = first
        .next
        .iter()
        .find(|step| step.0 == biomcp_types::StepKind::Fresh)
        .unwrap()
        .1
        .clone()
    else {
        panic!("fresh retry retains pool");
    };
    assert_eq!(retry.pool(), Some(&pool.id));
    let (hydrated_page, hydrated_body) =
        page(run_within(&fetch, retry, true, Duration::from_secs(30)));
    assert_eq!(hydrated_page.returned, 7);
    assert!(hydrated_body.items.iter().all(|item| item.header.is_some()));
}
