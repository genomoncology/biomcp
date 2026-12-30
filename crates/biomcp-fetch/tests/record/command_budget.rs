//! A slow source's declared command budget outlasts the caller's shorter one; a caller's limit still wins.
//! A hosted call's whole-call deadline grows to the declared budget; cancel still ends it.
use super::*;

/// The default command budget a caller passes.
const CALLER: Duration = Duration::from_secs(20);

fn slow(original: &'static SourceSpec, command_budget: Option<Duration>) -> &'static SourceSpec {
    Box::leak(Box::new(SourceSpec {
        deadline: Duration::from_secs(60),
        command_budget,
        ..*original
    }))
}

/// Run one command that calls `spec` and report the command time left after its reply.
fn command(fetch: &Fetch, spec: &'static SourceSpec) -> Result<Duration, RequestError> {
    let command = fetch.source_command_deadline(spec, CALLER);
    let deadline = command.deadline();
    let leg = fetch.leg(spec, deadline);
    let reply = leg.call(
        &spec.get("/answer"),
        Input::Params(&[]),
        Read::<Answer>::json(),
    );
    let remaining = leg.remaining();
    command.finish(remaining);
    reply.map(|received| {
        assert!(received.value.answer, "replayed answer");
        remaining
    })
}

fn timed_out(result: Result<Duration, RequestError>) -> bool {
    matches!(result, Err(RequestError::Source(e)) if e.reason == biomcp_types::Reason::DeadlineExceeded)
}

#[test]
fn declared_command_budget_outlasts_the_caller_budget_but_not_the_caller_limit() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let original = spec(&server);
    capture(
        &server,
        original,
        dir.path(),
        &[(200, "", r#"{"answer":true}"#)],
    );
    // The provider took 25 s, beyond the 20 s caller budget.
    change(dir.path(), |v| {
        v["exchanges"][0]["delay_ms"] = 25_000.into()
    });
    let replay = || {
        fetch(Mode::Replay {
            dir: dir.path().to_owned(),
        })
    };
    let declared = slow(original, Some(Duration::from_secs(60)));
    assert_eq!(
        declared.budget_for(CALLER),
        Duration::from_secs(60),
        "a declared budget above the caller's wins"
    );
    assert_eq!(
        declared.budget_for(Duration::from_secs(90)),
        Duration::from_secs(90),
        "a caller budget above the declared one wins"
    );
    assert_eq!(
        command(&replay(), declared).unwrap(),
        Duration::from_secs(35),
        "a 25 s reply inside a 60 s command budget succeeds"
    );

    let undeclared = slow(original, None);
    assert_eq!(
        undeclared.budget_for(CALLER),
        CALLER,
        "no declaration keeps the caller's budget"
    );
    assert!(
        timed_out(command(&replay(), undeclared)),
        "a 25 s reply fails a 20 s command budget"
    );

    let limited = replay()
        .with_cancellation(&biomcp_fetch::Cancellation::with_budget(
            Duration::from_secs(5),
        ))
        .unwrap();
    assert!(
        timed_out(command(&limited, declared)),
        "a 5 s caller limit caps the declared 60 s budget"
    );
    assert!(
        server.requests.try_recv().is_err(),
        "replay never reaches the provider"
    );
}

#[test]
fn hosted_call_grows_to_a_declared_budget_and_cancel_still_wins() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let original = spec(&server);
    capture(
        &server,
        original,
        dir.path(),
        &[(200, "", r#"{"answer":true}"#)],
    );
    change(dir.path(), |v| {
        v["exchanges"][0]["delay_ms"] = 25_000.into()
    });
    let hosted = |scope: &biomcp_fetch::Cancellation| {
        fetch(Mode::Replay {
            dir: dir.path().to_owned(),
        })
        .with_cancellation(scope)
        .unwrap()
    };
    let declared = slow(original, Some(Duration::from_secs(60)));
    let scope = biomcp_fetch::Cancellation::hosted(CALLER);
    assert!(
        command(&hosted(&scope), declared).is_ok(),
        "a hosted 25 s reply inside the declared 60 s budget succeeds"
    );
    assert!(
        scope.remaining() > CALLER,
        "the hosted whole-call deadline grows to the declared budget"
    );

    let undeclared = slow(original, None);
    let scope = biomcp_fetch::Cancellation::hosted(CALLER);
    assert!(
        timed_out(command(&hosted(&scope), undeclared)),
        "a hosted call to a source with no declared budget still ends at the operator's 20 s"
    );
    assert!(
        scope.remaining() <= CALLER,
        "no declaration leaves the hosted deadline alone"
    );

    let scope = biomcp_fetch::Cancellation::hosted(CALLER);
    let fetch = hosted(&scope);
    scope.cancel();
    assert!(
        command(&fetch, declared).is_err(),
        "a cancelled hosted call fails although its source declares 60 s"
    );
    assert_eq!(scope.remaining(), Duration::ZERO, "cancel ends the call");
    assert!(
        server.requests.try_recv().is_err(),
        "replay never reaches the provider"
    );
}

/// Legs a command uses one after another add their replay time, as they did live, even when
/// both were opened first; legs on side-by-side workers share a start. The command's own
/// deadline sees that time, so a finish that passes it charges every leg (1035).
#[test]
fn command_legs_charge_their_replay_time_one_after_another() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let spec = spec(&server);
    let answer = (200, "", r#"{"answer":true}"#);
    capture(&server, spec, dir.path(), &[answer; 4]);
    change(dir.path(), |v| {
        for exchange in v["exchanges"].as_array_mut().unwrap() {
            exchange["delay_ms"] = 3_000.into();
        }
    });
    let fetch = fetch(Mode::Replay {
        dir: dir.path().to_owned(),
    });
    let read = |leg: &biomcp_fetch::Leg<'_>| {
        leg.call(
            &spec.get("/answer"),
            Input::Params(&[]),
            Read::<Answer>::json(),
        )
        .unwrap();
    };
    let reply = Duration::from_secs(3);

    let command = fetch.command_deadline(CALLER);
    let deadline = command.deadline();
    let first = fetch.leg(spec, deadline);
    let second = fetch.leg(spec, deadline);
    read(&first);
    read(&second);
    let spent = CALLER.saturating_sub(deadline.remaining());
    assert!(
        spent >= 2 * reply && spent < 3 * reply,
        "two 3 s replies read one after another take about 6 s, took {spent:?}"
    );
    assert_eq!(
        second.command_remaining(),
        deadline.remaining(),
        "the last leg ends where the command is"
    );
    command.finish(deadline.remaining());

    let command = fetch.command_deadline(CALLER);
    let deadline = command.deadline();
    thread::scope(|scope| {
        let workers: Vec<_> = (0..2)
            .map(|_| scope.spawn(|| read(&fetch.leg(spec, deadline))))
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
    });
    let spent = CALLER.saturating_sub(deadline.remaining());
    assert!(
        spent >= reply && spent < 2 * reply,
        "two 3 s replies read side by side take about 3 s, took {spent:?}"
    );
    command.finish(deadline.remaining());

    assert!(
        server.requests.try_recv().is_err(),
        "replay never reaches the provider"
    );
}

/// A metadata dependency keeps its source's own limit when the user sets it below the caller's
/// cap: a 2 s PubMed reply fails a 1 s PubMed limit inside a 10 s cap, and its time is charged
/// back to the calling leg (1038).
#[test]
fn dependency_honours_a_configured_source_limit_below_its_cap() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let pubmed = spec(&server);
    capture(
        &server,
        pubmed,
        dir.path(),
        &[(200, "", r#"{"answer":true}"#)],
    );
    change(dir.path(), |v| v["exchanges"][0]["delay_ms"] = 2_000.into());
    let replay = |limit: Duration| {
        Fetch::open(FetchConfig {
            mode: Mode::Replay {
                dir: dir.path().to_owned(),
            },
            source_deadlines: [(biomcp_types::Source::PubMed, limit)].into(),
            ..FetchConfig::default()
        })
        .unwrap()
    };
    let caller: &'static SourceSpec = Box::leak(Box::new(SourceSpec {
        source: biomcp_types::Source::Hgnc,
        deadline: Duration::from_secs(60),
        ..*pubmed
    }));
    let lookup = |fetch: &Fetch| {
        let leg = fetch.leg(caller, fetch.deadline(CALLER));
        let reply = leg.dependency(pubmed, Duration::from_secs(10), |dependency| {
            dependency.call(
                &pubmed.get("/answer"),
                Input::Params(&[]),
                Read::<Answer>::json(),
            )
        });
        (reply.map(|received| received.value.answer), leg.remaining())
    };
    let (reply, remaining) = lookup(&replay(Duration::from_secs(1)));
    assert!(
        timed_out(reply.map(|_| Duration::ZERO)),
        "a 2 s reply fails the user's 1 s PubMed limit although the cap is 10 s"
    );
    assert!(
        remaining <= CALLER.saturating_sub(Duration::from_secs(1)),
        "the 1 s the dependency spent is charged to its caller, left {remaining:?}"
    );
    let (reply, remaining) = lookup(&replay(Duration::from_secs(5)));
    assert!(reply.unwrap(), "a 2 s reply passes a 5 s limit");
    assert_eq!(
        remaining,
        CALLER.saturating_sub(Duration::from_secs(2)),
        "the 2 s reply is charged to its caller"
    );
    assert!(
        server.requests.try_recv().is_err(),
        "replay never reaches the provider"
    );
}

/// Two legs read one after another inside each worker add up, while the two workers run side
/// by side; a command dropped off its own thread still charges every worker's time (1038).
#[test]
fn worker_legs_one_after_another_add_up() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let spec = spec(&server);
    let answer = (200, "", r#"{"answer":true}"#);
    capture(&server, spec, dir.path(), &[answer; 4]);
    change(dir.path(), |v| {
        for exchange in v["exchanges"].as_array_mut().unwrap() {
            exchange["delay_ms"] = 3_000.into();
        }
    });
    let fetch = fetch(Mode::Replay {
        dir: dir.path().to_owned(),
    });
    let read = |leg: &biomcp_fetch::Leg<'_>| {
        leg.call(
            &spec.get("/answer"),
            Input::Params(&[]),
            Read::<Answer>::json(),
        )
        .unwrap();
    };
    let reply = Duration::from_secs(3);
    let command = fetch.command_deadline(CALLER);
    let deadline = command.deadline();
    let shared = fetch.deadline(CALLER);
    // The second worker runs only after the first has finished, the order that once made it
    // wait for the first worker's later admission; on their own clocks both start together.
    thread::scope(|scope| {
        for _ in 0..2 {
            scope
                .spawn(|| {
                    read(&fetch.leg(spec, deadline));
                    read(&fetch.leg(spec, deadline));
                })
                .join()
                .unwrap();
        }
    });
    // Dropped off its own thread, before that thread reads the clock again.
    thread::scope(|scope| scope.spawn(move || drop(command)).join().unwrap());
    let spent = CALLER.saturating_sub(shared.remaining());
    assert!(
        spent >= 2 * reply && spent < 3 * reply,
        "two workers each reading two 3 s replies in turn take about 6 s, took {spent:?}"
    );
    assert!(
        server.requests.try_recv().is_err(),
        "replay never reaches the provider"
    );
}

/// An endpoint that asks for a short wait beside a stored copy serves the copy after that wait,
/// charges only that wait, and still takes the source's whole limit when nothing is stored (1683).
#[test]
fn a_stored_copy_answers_after_the_short_wait_and_a_missing_one_waits_in_full() {
    let dir = tempfile::tempdir().unwrap();
    let store = tempfile::tempdir().unwrap();
    let case = store.path().join("case");
    let stored = biomcp_fetch::ReplayCache::create_case_with_owners(&case, &[]).unwrap();
    let server = Server::new();
    let original = spec(&server);
    capture(
        &server,
        original,
        dir.path(),
        &[(200, "", r#"{"answer":true}"#); 2],
    );
    change(dir.path(), |v| {
        for exchange in v["exchanges"].as_array_mut().unwrap() {
            exchange["delay_ms"] = 25_000.into();
        }
    });
    let slow = slow(original, Some(Duration::from_secs(60)));
    let wait = Duration::from_secs(3);
    let endpoint = slow
        .get("/answer")
        .fresh(biomcp_fetch::Freshness::Hours(1))
        .saved_after(wait);
    let read = |fresh: bool, times: usize| {
        let fetch = Fetch::open(FetchConfig {
            mode: Mode::Replay {
                dir: dir.path().to_owned(),
            },
            replay_cache: Some(stored.clone()),
            ..FetchConfig::default()
        })
        .unwrap();
        let leg = fetch
            .leg(slow, fetch.deadline(Duration::from_secs(60)))
            .fresh(fresh);
        for _ in 0..times {
            let reply = leg
                .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                .unwrap();
            assert!(reply.value.answer, "replayed or stored answer");
        }
        let spent = Duration::from_secs(60).saturating_sub(leg.remaining());
        (spent, leg.finish())
    };
    let (spent, report) = read(false, 1);
    assert_eq!(
        spent,
        Duration::from_secs(25),
        "with nothing stored the slow reply is awaited"
    );
    assert!(!report.stale && report.saved_after.is_none());
    rusqlite::Connection::open(case.join(biomcp_fetch::ReplayCache::DATABASE_FILE))
        .unwrap()
        .execute("UPDATE reply SET fresh_until=0", [])
        .unwrap();
    let (spent, report) = read(false, 2);
    assert_eq!(
        spent, wait,
        "two stored copies are served after one short wait"
    );
    assert!(report.stale, "the stored copy is marked stale");
    assert_eq!(report.saved_after, Some(wait));
    let (spent, report) = read(true, 1);
    assert_eq!(
        spent,
        Duration::from_secs(25),
        "a fresh read waits for the source although a copy is stored"
    );
    assert!(!report.stale);
}

/// A source that declares its refusals is asked once more after the wait it names, or after 1 s, and
/// not at all when it asks for more than 3 s (1683).
#[test]
fn a_refusal_is_asked_once_more_only_after_a_short_wait() {
    use biomcp_types::Reason;
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let original = spec(&server);
    capture(
        &server,
        original,
        dir.path(),
        &[(200, "", r#"{"answer":true}"#); 2],
    );
    let limit = Duration::from_secs(60);
    let slow = slow(original, Some(limit));
    let endpoint = slow.get("/answer").once().refusals(&[404]);
    for (status, asked, spent, refused) in [
        (503, None, 1_000, None),
        (503, Some(0), 1_000, None),
        (429, Some(1_000), 1_000, None),
        (404, Some(3_000), 3_000, None),
        (503, Some(3_001), 0, Some(Reason::Unavailable)),
        (429, Some(600_000), 0, Some(Reason::RateLimited)),
    ] {
        change(dir.path(), |v| {
            for exchange in v["exchanges"].as_array_mut().unwrap() {
                exchange["delay_ms"] = 0.into();
            }
            v["exchanges"][0]["status"] = status.into();
            v["exchanges"][0]["retry_after_ms"] = asked.into();
        });
        let fetch = fetch(Mode::Replay {
            dir: dir.path().to_owned(),
        });
        let leg = fetch.leg(slow, fetch.deadline(limit));
        let reply = leg.call(&endpoint, Input::Params(&[]), Read::<Answer>::json());
        assert_eq!(
            limit.saturating_sub(leg.remaining()),
            Duration::from_millis(spent),
            "{status} asking for {asked:?} ms"
        );
        match (reply, refused) {
            (Ok(reply), None) => assert!(reply.value.answer),
            (Err(RequestError::Source(error)), Some(reason)) => {
                assert_eq!(error.reason, reason);
                assert_eq!(error.retry_after, asked.map(Duration::from_millis));
            }
            (reply, _) => panic!("{status} asking for {asked:?} ms: {:?}", reply.err()),
        }
    }
}
