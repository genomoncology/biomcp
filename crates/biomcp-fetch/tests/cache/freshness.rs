use super::*;
use biomcp_fetch::{Input, Read};
use biomcp_test_support::wait::machine_wait;
const CACHE_WAIT: Duration = Duration::from_secs(10);
#[path = "absence.rs"]
mod absence;

#[test]
fn fresh_hits_skip_quota_and_stale_positives_survive_quota_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let quota = Box::leak(Box::new(Quota::new(
        SourceKey::declare("cache-blocked"),
        Rate::per_second(1000),
        None,
        1,
    )));
    let spec = server.spec(quota, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &endpoint, &[])
    })
    .unwrap();
    thread::scope(|scope| {
        let held =
            scope.spawn(|| get(&fetch, spec, &spec.get("/answer"), &[("hold", Arg::Num(1))]));
        let request = server.next();
        // This budget only guards a hang: a hit that waited for the quota would outlast it.
        let hit = fetch.leg(spec, fetch.deadline(Duration::from_secs(15)));
        assert!(
            hit.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                .map(|received| received.value)
                .unwrap()
                .answer
        );
        assert!(!hit.finish().stale);
        expire(&path);
        let leg = fetch.leg(spec, fetch.deadline(Duration::from_millis(100)));
        assert!(
            leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                .map(|received| received.value)
                .unwrap()
                .answer
        );
        let report = leg.finish();
        assert!(report.stale);
        assert_eq!(report.failures.len(), 1);
        assert_eq!(report.failures[0].reason, Reason::DeadlineExceeded);
        assert_eq!(report.failures[0].status, None);
        assert!(server.requests.try_recv().is_err());
        request.ok();
        held.join().unwrap().unwrap();
    });
}

#[test]
fn body_and_send_failures_can_use_only_a_checked_stale_positive() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &endpoint, &[])
    })
    .unwrap();
    expire(&path);
    let report = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let leg = fetch.leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)));
            assert!(
                leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                    .map(|received| received.value)
                    .unwrap()
                    .answer
            );
            leg.finish()
        });
        server
            .next()
            .raw("HTTP/1.1 200 Stub\r\nContent-Type: application/json\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{cut");
        worker.join().unwrap()
    });
    assert_eq!(report.failures[0].reason, Reason::BadReply);
    assert_eq!(report.failures[0].status, Some(200));
    drop(server);
    let leg = fetch.leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)));
    assert!(
        leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
            .map(|received| received.value)
            .unwrap()
            .answer
    );
    assert_eq!(leg.finish().failures[0].reason, Reason::Unavailable);
}

#[test]
fn local_write_busy_keeps_the_checked_live_reply_and_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &endpoint, &[])
    })
    .unwrap();
    expire(&path);
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("BEGIN IMMEDIATE").unwrap();
    // The save may take only a small part of this budget (1664).
    let budget = Duration::from_secs(10);
    let deadline = fetch.deadline(budget);
    let (reply, report) = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let leg = fetch.leg(spec, deadline);
            let reply = leg
                .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                .map(|received| received.value);
            (reply, leg.finish())
        });
        if let Some(request) = early::next_unless(&server, || worker.is_finished()) {
            request.respond(200, "", r#"{"answer":true}"#);
        }
        worker.join().unwrap()
    });
    match reply {
        // The budget ended before a live reply reached the cache write.
        Ok(_) if report.stale => {
            assert_eq!(report.failures[0].reason, Reason::DeadlineExceeded);
        }
        Err(error) => assert_eq!(source(error).reason, Reason::DeadlineExceeded),
        Ok(reply) => {
            assert!(reply.answer);
            assert_eq!(report.cache_problems, [CacheError::Busy]);
            assert!(
                deadline.remaining() > budget / 2,
                "the question waited for the held store"
            );
            assert!(report.failures.is_empty());
        }
    }
    connection.execute_batch("ROLLBACK").unwrap();
}

#[test]
fn per_leg_freshness_reaches_batch_children_without_leaking_to_siblings() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &endpoint, &[])
    })
    .unwrap();
    let fresh = fetch
        .leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)))
        .fresh(true);
    exchange(&server, 200, r#"{"answer":true,"fresh":true}"#, || {
        let results = fresh.batch(&[()], |leg, ()| {
            leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                .map(|received| received.value)
        });
        assert!(results.into_iter().all(|result| result.unwrap().answer));
    });
    assert!(get(&fetch, spec, &endpoint, &[]).unwrap().answer);
    assert!(server.requests.try_recv().is_err());
    expire(&path);
    let failure = exchange(&server, 400, "rejected", || {
        fresh
            .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
            .map(|received| received.value)
    })
    .unwrap_err();
    assert_eq!(source(failure).reason, Reason::Rejected);
    assert!(!fresh.finish().stale);
}

#[test]
fn concurrent_replay_legs_share_the_cache_without_spurious_local_busy_errors() {
    use sha2::{Digest, Sha256};
    let directory = tempfile::tempdir().unwrap();
    let records = directory.path().join("pubmed");
    std::fs::create_dir(&records).unwrap();
    let spec: &'static SourceSpec = Box::leak(Box::new(SourceSpec {
        destinations: biomcp_fetch::Destinations::Primary,
        user_agent: None,
        terms: biomcp_fetch::Terms {
            name: "Test terms",
            url: "https://example.test/terms",
            usage: biomcp_types::Use::Open,
        },
        source: biomcp_types::Source::PubMed,
        base: "https://example.invalid",
        key: KeyUse::None,
        quota: Box::leak(Box::new(Quota::new(
            SourceKey::declare("parallel-cache"),
            Rate::new(1000, 1000),
            None,
            8,
        ))),
        deadline: machine_wait(CACHE_WAIT),
        command_budget: None,
    }));
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    for index in 0..8 {
        let url = format!("https://example.invalid/answer?index={index}");
        let key = Sha256::digest(format!("GET\0{url}").as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let recording = serde_json::json!(
            {"method":"GET","source":"pubmed","url":url,"exchanges":[{"status":200,"content_type":"application/json","delay_ms":0,
            "retry_after_ms":null,"body":{"kind":"json","value":{"answer":true}}}]}
        );
        std::fs::write(
            records.join(format!("{key}.json")),
            serde_json::to_vec(&recording).unwrap(),
        )
        .unwrap();
    }
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().into(),
        },
        ..Default::default()
    })
    .unwrap();
    let start = std::sync::Barrier::new(8);
    thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|index| {
                let fetch = &fetch;
                let start = &start;
                let endpoint = &endpoint;
                scope.spawn(move || {
                    let leg = fetch.leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)));
                    start.wait();
                    leg.call(
                        endpoint,
                        Input::Params(&[("index", Arg::Num(index))]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
                })
            })
            .collect();
        for worker in workers {
            assert!(worker.join().unwrap().unwrap().answer);
        }
    });
}

#[test]
fn mixed_cached_and_live_replies_keep_their_own_fetch_times() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &endpoint, &[("id", Arg::Num(1))])
    })
    .unwrap();
    assert_eq!(
        Connection::open(&path)
            .unwrap()
            .execute("UPDATE reply SET fetched_at=1234567890", [])
            .unwrap(),
        1
    );
    let leg = fetch.leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)));
    let cached_ready = std::sync::Barrier::new(2);
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            leg.batch(&[1, 2], |child, id| {
                // Live cache reads are opportunistic; keep the live miss from
                // contending with the cached read whose timestamp this checks.
                if *id == 2 {
                    cached_ready.wait();
                }
                let reply = child.call(
                    &endpoint,
                    Input::Params(&[("id", Arg::Num(*id))]),
                    Read::<Answer>::json(),
                );
                if *id == 1 {
                    cached_ready.wait();
                }
                reply
            })
        });
        let request = server.next();
        assert!(request.text.contains("id=2"));
        request.ok();
        assert!(
            worker
                .join()
                .unwrap()
                .into_iter()
                .all(|row| row.unwrap().value.answer)
        );
    });
    let report = leg.finish();
    assert_eq!(report.replies.len(), 2);
    assert_ne!(report.replies[0].identity, report.replies[1].identity);
    assert_eq!(
        report
            .replies
            .iter()
            .filter(|r| r.fetched == Some(1234567890))
            .count(),
        1
    );
    assert_eq!(
        report
            .replies
            .iter()
            .filter(|r| r.fetched > Some(1234567890))
            .count(),
        1
    );
    let offline = Fetch::open(FetchConfig {
        mode: Mode::Offline,
        ..config(&path)
    })
    .unwrap();
    let leg = offline.leg(spec, offline.deadline(machine_wait(CACHE_WAIT)));
    leg.call(
        &endpoint,
        Input::Params(&[("id", Arg::Num(1))]),
        Read::<Answer>::json(),
    )
    .unwrap();
    assert_eq!(leg.finish().replies[0].fetched, Some(1234567890));
}

#[test]
fn native_search_headers_survive_record_replay_and_offline_cache() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("native.sqlite");
    let recordings = directory.path().join("recordings");
    let server = Server::new();
    let original = spec(&server, KeyUse::None);
    let spec = Box::leak(Box::new(SourceSpec {
        destinations: biomcp_fetch::Destinations::Primary,
        user_agent: None,
        source: biomcp_types::Source::UniProt,
        base: original.base,
        key: KeyUse::None,
        quota: original.quota,
        deadline: original.deadline,
        command_budget: None,
        terms: biomcp_fetch::Terms {
            name: "Synthetic",
            url: "https://example.test/terms",
            usage: biomcp_types::Use::Open,
        },
    }));
    let endpoint = spec.get("/uniprotkb/search").fresh(Freshness::Hours(1));
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Record {
            dir: recordings.clone(),
        },
        ..config(&path)
    })
    .unwrap();
    let run = |fetch: &Fetch| {
        let leg = fetch.leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)));
        let (reply, meta) = leg
            .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
            .map(|received| (received.value, received.meta))
            .unwrap();
        assert!(reply.answer);
        let page = meta.pagination.unwrap();
        assert_eq!(page.total, 17);
        assert_eq!(
            page.next.as_deref(),
            Some(
                "https://rest.uniprot.org/uniprotkb/search?fields=accession,id&cursor=native-cursor"
            )
        );
    };
    thread::scope(|scope| {
        let worker = scope.spawn(|| run(&fetch));
        server.next().respond(
            200,
            "X-Total-Results: 17\r\nLink: \
            <https://rest.uniprot.org/uniprotkb/search?fields=accession,id&cursor=native-cursor>; \
            rel=\"next\"\r\n",
            r#"{"answer":true}"#,
        );
        worker.join().unwrap();
    });
    drop(fetch);
    run(&Fetch::open(config(&path)).unwrap());
    run(&Fetch::open(FetchConfig {
        mode: Mode::Offline,
        ..config(&path)
    })
    .unwrap());
    run(&Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: recordings },
        ..FetchConfig::default()
    })
    .unwrap());
    assert!(server.requests.try_recv().is_err());
}

#[test]
fn endpoint_json_budget_rejects_oversize_live_replay_and_cached_replies() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("budget.sqlite");
    let recordings = directory.path().join("recordings");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let wide = spec.get("/answer").bytes(256).fresh(Freshness::Hours(1));
    let narrow = wide.clone().bytes(32);
    let body = r#"{"answer":true,"padding":"synthetic source body beyond the endpoint budget"}"#;
    assert!(body.len() > 32);
    let recorder = Fetch::open(FetchConfig {
        mode: Mode::Record {
            dir: recordings.clone(),
        },
        ..config(&path)
    })
    .unwrap();
    assert!(
        exchange(&server, 200, body, || get(&recorder, spec, &wide, &[]))
            .unwrap()
            .answer
    );
    drop(recorder);
    let offline = Fetch::open(FetchConfig {
        mode: Mode::Offline,
        ..config(&path)
    })
    .unwrap();
    assert!(
        get(&offline, spec, &narrow, &[]).is_err(),
        "cached bytes bypassed the smaller endpoint budget"
    );
    let live = Fetch::open(config(&path)).unwrap();
    let failure = exchange(&server, 200, body, || get(&live, spec, &narrow, &[]));
    assert_eq!(source(failure.unwrap_err()).reason, Reason::TooLarge);
    let replay = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: recordings },
        ..FetchConfig::default()
    })
    .unwrap();
    assert!(
        get(&replay, spec, &narrow, &[]).is_err(),
        "recorded bytes bypassed the endpoint budget"
    );
}

#[derive(serde::Deserialize)]
struct Absence {
    absent: bool,
}
impl Reply for Absence {
    fn check(&self) -> Result<(), BadReply> {
        if self.absent { Ok(()) } else { Err(BadReply) }
    }
    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        if status == 404 {
            self.check()
        } else {
            Err(BadReply)
        }
    }
}

#[test]
fn busy_read_is_a_miss_before_the_live_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
    let deadline = fetch.deadline(Duration::from_secs(5));
    let access = fetch.cache_access().unwrap();
    let report = thread::scope(|scope| {
        let worker = access
            .admit(deadline, |_| {
                let worker = scope.spawn(|| {
                    let leg = fetch.leg(spec, deadline);
                    assert!(
                        leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                            .map(|received| received.value)
                            .unwrap()
                            .answer
                    );
                    leg.finish()
                });
                // Observing HTTP while the cache is still held proves the read did
                // not spend the source budget waiting for the cache connection.
                server
                    .requests
                    .recv_timeout(machine_wait(CACHE_WAIT))
                    .unwrap()
                    .ok();
                Ok(worker)
            })
            .unwrap();
        worker.join().unwrap()
    });
    assert_eq!(report.cache_problems, [CacheError::Busy]);
    assert!(report.failures.is_empty());
    assert!(!report.stale);
}

#[test]
fn negative_admission_and_json_absence_removal_keep_the_source_answer() {
    for json_absence in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("cache.sqlite");
        let server = Server::new();
        let spec = spec(&server, KeyUse::None);
        let fetch = Fetch::open(config(&path)).unwrap();
        let mut endpoint = spec.get("/answer").fresh(Freshness::Hours(1));
        exchange(&server, 200, r#"{"answer":true}"#, || {
            get(&fetch, spec, &endpoint, &[])
        })
        .unwrap();
        if json_absence {
            endpoint = endpoint.json_absence();
        }
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch("BEGIN IMMEDIATE").unwrap();
        let (result, report) = exchange(&server, 404, r#"{"absent":true}"#, || {
            let leg = fetch
                .leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)))
                .fresh(true);
            let result = if json_absence {
                leg.call(&endpoint, Input::Params(&[]), Read::<Absence>::json())
                    .map(|received| received.value)
                    .map(|reply| reply.absent)
            } else {
                leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                    .map(|received| received.value)
                    .map(|reply| reply.answer)
            };
            (result, leg.finish())
        });
        if json_absence {
            assert!(result.unwrap());
        } else {
            assert_eq!(source(result.unwrap_err()).reason, Reason::NotFound);
        }
        assert_eq!(report.cache_problems, [CacheError::Busy]);
        assert!(report.failures.is_empty());
        assert!(!report.stale);
    }
    absence::legacy_json_absence_removes_a_positive();
}

#[test]
fn unchecked_json_404_skips_a_stale_positive() {
    absence::unchecked_json_404_cannot_fall_back_to_a_stale_positive();
}
#[test]
fn json_absence_skips_a_status_only_404_entry() {
    absence::status_only_404_entry_cannot_answer_a_json_absence_read();
}

/// A source that sends 404 when it is busy is refusing: the stored copy answers and stays stored,
/// where an ordinary 404 replaces it with an absence (1683).
#[test]
fn a_declared_refusal_status_never_replaces_the_stored_copy() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let ordinary = spec.get("/answer").fresh(Freshness::Hours(1)).once();
    let busy = ordinary.clone().refusals(&[404]);
    let wait = "Retry-After: 4\r\n";
    exchange(&server, 200, r#"{"answer":true}"#, || {
        get(&fetch, spec, &busy, &[])
    })
    .unwrap();
    for _ in 0..2 {
        expire(&path);
        let reply = exchange_with(&server, 404, wait, r#"{"Error":1040}"#, || {
            get(&fetch, spec, &busy, &[])
        });
        assert!(reply.unwrap().answer, "the stored copy survives a refusal");
    }
    expire(&path);
    let absent = exchange(&server, 404, "", || get(&fetch, spec, &ordinary, &[]));
    assert_eq!(source(absent.unwrap_err()).reason, Reason::NotFound);
    expire(&path);
    let refused = exchange_with(&server, 404, wait, r#"{"Error":1040}"#, || {
        get(&fetch, spec, &busy, &[])
    });
    assert_eq!(source(refused.unwrap_err()).reason, Reason::Unavailable);
}

/// A reply that may say no, unlike `Answer`.
#[derive(Debug, serde::Deserialize)]
struct Said {
    answer: bool,
}
impl biomcp_fetch::Reply for Said {
    fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
        Ok(())
    }
}

/// A source that confirms nothing with HTTP 204 is believed: its empty answer replaces the copy (1683).
#[test]
fn a_confirmed_nothing_replaces_the_stored_copy() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec
        .get("/answer")
        .fresh(Freshness::Hours(1))
        .saved_after(machine_wait(CACHE_WAIT))
        .no_content(r#"{"answer":false}"#);
    let read = || {
        fetch
            .leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)))
            .call(&endpoint, Input::Params(&[]), Read::<Said>::json())
            .unwrap()
            .value
            .answer
    };
    assert!(exchange(&server, 200, r#"{"answer":true}"#, read));
    expire(&path);
    assert!(!exchange(&server, 204, "", read), "nothing is the answer");
    assert!(!read(), "nothing is stored like any reply");
    assert!(server.requests.try_recv().is_err());
}

/// A read that must be new takes the stored copy only after the source failed (1683).
#[test]
fn a_failed_fresh_read_takes_a_declared_stored_copy() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite");
    let server = Server::new();
    let spec = spec(&server, KeyUse::None);
    let fetch = Fetch::open(config(&path)).unwrap();
    let endpoint = spec
        .get("/answer")
        .fresh(Freshness::Hours(1))
        .once()
        .saved_after(Duration::from_secs(3));
    let read = || {
        let leg = fetch
            .leg(spec, fetch.deadline(machine_wait(CACHE_WAIT)))
            .fresh(true);
        let reply = leg.call(&endpoint, Input::Params(&[]), Read::<Said>::json());
        (reply.map(|reply| reply.value.answer), leg.finish())
    };
    let (reply, report) = exchange(&server, 200, r#"{"answer":true}"#, read);
    assert!(reply.unwrap() && !report.stale);
    let (reply, report) = exchange(&server, 200, r#"{"answer":false}"#, read);
    assert!(!reply.unwrap() && !report.stale, "the new reply wins");
    let (reply, report) = exchange(&server, 503, "", read);
    assert!(!reply.unwrap() && report.stale, "the copy answers");
    assert_eq!(report.saved_after, Some(Duration::ZERO));
    assert_eq!(report.failures[0].reason, Reason::Unavailable);
}
