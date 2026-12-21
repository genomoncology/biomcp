//! Approved retries and deadline distinctions through the public transport API.
#![expect(
    clippy::disallowed_methods,
    reason = "Scoped callers exercise shared public transport state against controlled local HTTP peers"
)]
use biomcp_fetch::{Input, Read};
use biomcp_test_support::wait::machine_wait;

use crate::early;
use crate::support;
use crate::timing;
use biomcp_fetch::{Fetch, FetchConfig, KeyUse, Quota, Rate, SourceKey};
use biomcp_types::Reason;
use std::{
    sync::mpsc,
    thread,
    time::{Duration, SystemTime},
};
use support::Answer;
use timing::Server;

fn quota() -> &'static Quota {
    Box::leak(Box::new(Quota::new(
        SourceKey::declare("retry"),
        Rate::per_second(1000),
        None,
        1,
    )))
}

#[test]
fn only_approved_get_statuses_retry_and_exhaust_after_three_attempts() {
    for (status, attempts, reason) in [
        (429, 3, Reason::RateLimited),
        (500, 3, Reason::Unavailable),
        (502, 3, Reason::Unavailable),
        (503, 3, Reason::Unavailable),
        (504, 3, Reason::Unavailable),
        (501, 1, Reason::Unavailable),
        (505, 1, Reason::Unavailable),
        (408, 1, Reason::Rejected),
        (400, 1, Reason::Rejected),
        (404, 1, Reason::NotFound),
    ] {
        let server = Server::new();
        let spec = server.spec(quota(), KeyUse::None);
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                    .call(
                        &spec.get("/answer"),
                        Input::Params(&[]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
            });
            for _ in 0..attempts {
                server
                    .next()
                    .respond(status, "Retry-After: 0\r\n", "untrusted provider text");
            }
            let error = worker.join().unwrap().unwrap_err();
            let biomcp_fetch::RequestError::Source(error) = error else {
                panic!("expected provider failure: {error}");
            };
            assert_eq!((error.reason, error.status), (reason, Some(status)));
            assert!(server.requests.try_recv().is_err());
        });
    }
}

#[test]
fn retry_after_seconds_dates_and_malformed_fallback_replace_backoff() {
    let future = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(2));
    for (value, minimum) in [
        ("1".to_owned(), 950),
        (future, 0),
        ("0".to_owned(), 245),
        ("Sun, 06 Nov 1994 08:49:37 GMT".to_owned(), 245),
        ("bad date".to_owned(), 245),
    ] {
        let server = Server::new();
        let spec = server.spec(quota(), KeyUse::None);
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                    .call(
                        &spec.get("/answer"),
                        Input::Params(&[]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
            });
            let first = server.next();
            let started = first.started;
            first.respond(429, &format!("Retry-After: {value}\r\n"), "");
            let retry = server.next();
            assert!(retry.started.duration_since(started) >= Duration::from_millis(minimum));
            retry.ok();
            assert!(worker.join().unwrap().unwrap().answer);
            assert!(server.requests.try_recv().is_err());
        });
    }
}

#[test]
fn throttle_waits_outlast_three_attempts_only_where_declared() {
    for wait_throttle in [true, false] {
        let server = Server::new();
        let spec = server.spec(quota(), KeyUse::None);
        let endpoint = if wait_throttle {
            spec.get("/answer").wait_throttle()
        } else {
            spec.get("/answer")
        };
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(10))))
                    .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                    .map(|received| received.value)
            });
            let mut last = None;
            for _ in 0..if wait_throttle { 4 } else { 3 } {
                let request = server.next();
                if let Some(previous) = last {
                    // A zero retry time still waits the ordinary backoff.
                    assert!(request.started.duration_since(previous) >= Duration::from_millis(245));
                }
                last = Some(request.started);
                request.respond(429, "Retry-After: 0\r\n", "");
            }
            if wait_throttle {
                server.next().ok();
                assert!(worker.join().unwrap().unwrap().answer);
            } else {
                let error = worker.join().unwrap().unwrap_err();
                let biomcp_fetch::RequestError::Source(error) = error else {
                    panic!("expected provider failure: {error}");
                };
                assert_eq!(
                    (error.reason, error.status),
                    (Reason::RateLimited, Some(429))
                );
            }
            assert!(server.requests.try_recv().is_err());
        });
    }
}

#[test]
fn throttle_retry_sends_a_refused_post_once_more_and_names_its_wait() {
    // CDC WONDER answers 429 with no Retry-After and admits one request per two minutes locally.
    let wait = Duration::from_millis(400);
    for second in [200, 429] {
        let server = Server::new();
        let quota = Box::leak(Box::new(
            Quota::new(
                SourceKey::declare("retry"),
                Rate::every_seconds(120),
                None,
                1,
            )
            .refuse_wait(),
        ));
        let spec = server.spec(quota, KeyUse::None);
        let endpoint = spec.post_form("/answer").throttle_retry(wait);
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(10))))
                    .call(&endpoint, Input::Params(&[]), Read::<Answer>::json())
                    .map(|received| received.value)
            });
            let first = server.next();
            let started = first.started;
            first.respond(429, "", "Request rate exceeded.");
            let retry = server.next();
            assert!(retry.started.duration_since(started) >= wait);
            if second == 200 {
                retry.ok();
                assert!(worker.join().unwrap().unwrap().answer);
            } else {
                retry.respond(429, "", "Request rate exceeded.");
                let error = worker.join().unwrap().unwrap_err();
                let biomcp_fetch::RequestError::Source(error) = error else {
                    panic!("expected provider failure: {error}");
                };
                assert_eq!(
                    (error.reason, error.status, error.retry_after),
                    (Reason::RateLimited, Some(429), Some(wait))
                );
            }
            assert!(server.requests.try_recv().is_err());
        });
    }
}

#[test]
fn a_post_without_throttle_retry_is_sent_once() {
    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.post_form("/answer"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        server.next().respond(429, "", "");
        let error = worker.join().unwrap().unwrap_err();
        let biomcp_fetch::RequestError::Source(error) = error else {
            panic!("expected provider failure: {error}");
        };
        assert_eq!(
            (error.reason, error.status, error.retry_after),
            (Reason::RateLimited, Some(429), None)
        );
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn provider_wait_beyond_budget_is_rate_limited_with_typed_duration() {
    for value in [
        "3600".to_owned(),
        httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(3600)),
    ] {
        let server = Server::new();
        let spec = server.spec(quota(), KeyUse::None);
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(Duration::from_secs(5)))
                    .call(
                        &spec.get("/answer"),
                        Input::Params(&[]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
            });
            server
                .next()
                .respond(503, &format!("Retry-After: {value}\r\n"), "");
            let error = worker.join().unwrap().unwrap_err();
            let biomcp_fetch::RequestError::Source(error) = error else {
                panic!("expected provider failure: {error}");
            };
            assert_eq!(
                (error.reason, error.status),
                (Reason::RateLimited, Some(503))
            );
            assert!(error.retry_after.unwrap() > Duration::from_secs(3500));
            assert!(server.requests.try_recv().is_err());
        });
    }
}

#[test]
fn ordinary_backoff_expiry_is_deadline_exceeded_and_releases_permit() {
    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(Duration::from_millis(100)))
                .call(
                    &spec.get("/answer"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        // A budget spent before sending ends the same way as one spent in backoff.
        if let Some(request) = early::next_unless(&server, || worker.is_finished()) {
            request.respond(503, "Retry-After: malformed\r\n", "");
        }
        let error = worker.join().unwrap().unwrap_err();
        let biomcp_fetch::RequestError::Source(error) = error else {
            panic!("expected provider failure: {error}");
        };
        assert_eq!(error.reason, Reason::DeadlineExceeded);
        assert_eq!(error.retry_after, None);
        assert!(server.requests.try_recv().is_err());
        let next = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/next"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        server.next().ok();
        assert!(next.join().unwrap().unwrap().answer);
    });
}

#[test]
fn retry_backoff_releases_in_flight_permit_before_reacquiring() {
    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let retrying = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/retry"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        server.next().respond(503, "Retry-After: 1\r\n", "");
        let peer = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/peer"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let next = server.next();
        assert!(next.text.contains("/peer"));
        next.ok();
        assert!(peer.join().unwrap().unwrap().answer);
        let retry = server.next();
        assert!(retry.text.contains("/retry"));
        retry.ok();
        assert!(retrying.join().unwrap().unwrap().answer);
    });
}

#[test]
fn body_truncation_decode_and_check_failures_do_not_retry_and_release_permits() {
    for response in [
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 1\r\nConnection: close\r\n\r\n{",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 16\r\nConnection: close\r\n\r\n{\"answer\":false}",
    ] {
        let server = Server::new();
        let spec = server.spec(quota(), KeyUse::None);
        let fetch = Fetch::open(FetchConfig::default()).unwrap();
        thread::scope(|scope| {
            let worker = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                    .call(
                        &spec.get("/bad"),
                        Input::Params(&[]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
            });
            server.next().raw(response);
            assert_eq!(
                source(worker.join().unwrap().unwrap_err()).reason,
                Reason::BadReply
            );
            assert!(server.requests.try_recv().is_err());
            let peer = scope.spawn(|| {
                fetch
                    .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                    .call(
                        &spec.get("/peer"),
                        Input::Params(&[]),
                        Read::<Answer>::json(),
                    )
                    .map(|received| received.value)
            });
            server.next().ok();
            assert!(peer.join().unwrap().unwrap().answer);
        });
    }
}

/// A source that allows the kept first read and one more at the same time.
fn two_at_once() -> &'static Quota {
    Box::leak(Box::new(Quota::new(
        SourceKey::declare("stall"),
        Rate::per_second(1000),
        None,
        2,
    )))
}

/// Start a reply and never finish it: the connection stays open with half a body sent.
fn stall(request: support::Request<timing::Timing>) -> mpsc::Sender<Vec<u8>> {
    let (hold, continuation) = mpsc::channel();
    let _ = request.reply.send(support::Response {
        bytes:
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\n\r\n{\"ans"
                .to_vec(),
        continuation: Some(continuation),
    });
    hold
}

#[test]
fn a_stalled_first_try_gets_exactly_one_more_request() {
    let server = Server::new();
    let spec = server.spec(two_at_once(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/stall").stall_retry(Duration::from_millis(100)),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let _hold = stall(server.next());
        server.next().ok();
        assert!(worker.join().unwrap().unwrap().answer);
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn a_second_stall_ends_at_the_deadline_without_a_third_request() {
    let server = Server::new();
    let spec = server.spec(two_at_once(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(Duration::from_millis(400)))
                .call(
                    &spec.get("/stall").stall_retry(Duration::from_millis(100)),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let _first = stall(server.next());
        let _second = stall(server.next());
        assert_eq!(
            source(worker.join().unwrap().unwrap_err()).reason,
            Reason::DeadlineExceeded
        );
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn a_kept_first_try_can_still_win_while_the_second_stalls() {
    let server = Server::new();
    let spec = server.spec(two_at_once(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/stall").stall_retry(Duration::from_millis(100)),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let first = stall(server.next());
        let _second = stall(server.next());
        first.send(b"wer\":true}".to_vec()).unwrap();
        assert!(worker.join().unwrap().unwrap().answer);
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn a_full_source_gets_no_second_request_for_a_stalled_read() {
    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(Duration::from_millis(400)))
                .call(
                    &spec.get("/stall").stall_retry(Duration::from_millis(100)),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let _hold = stall(server.next());
        assert_eq!(
            source(worker.join().unwrap().unwrap_err()).reason,
            Reason::DeadlineExceeded
        );
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn a_silent_first_try_without_a_stall_limit_is_not_sent_again() {
    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(Duration::from_millis(200)))
                .call(
                    &spec.get("/stall"),
                    Input::Params(&[]),
                    Read::<Answer>::json(),
                )
                .map(|received| received.value)
        });
        let _hold = stall(server.next());
        assert_eq!(
            source(worker.join().unwrap().unwrap_err()).reason,
            Reason::DeadlineExceeded
        );
        assert!(server.requests.try_recv().is_err());
    });
}

#[test]
fn server_rejections_decode_accepted_500_without_retry_and_keep_outages_retryable() {
    #[derive(serde::Deserialize)]
    struct Reply500 {
        message: String,
    }
    impl biomcp_fetch::Reply for Reply500 {
        fn check_status(&self, status: u16) -> Result<(), biomcp_fetch::BadReply> {
            if (200..300).contains(&status)
                || status == 500 && self.message.starts_with("Unknown reference:")
            {
                Ok(())
            } else {
                Err(biomcp_fetch::BadReply)
            }
        }
        fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
            Ok(())
        }
    }

    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/allele").json_server_rejections(),
                    Input::Params(&[]),
                    Read::<Reply500>::json(),
                )
                .map(|received| received.value.message)
        });
        server.next().respond(
            500,
            "",
            r#"{"message":"Unknown reference: ENST00000397752.1"}"#,
        );
        assert_eq!(
            worker.join().unwrap().unwrap(),
            "Unknown reference: ENST00000397752.1"
        );
        assert!(server.requests.try_recv().is_err());
    });

    let server = Server::new();
    let spec = server.spec(quota(), KeyUse::None);
    let fetch = Fetch::open(FetchConfig::default()).unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            fetch
                .leg(spec, fetch.deadline(machine_wait(Duration::from_secs(5))))
                .call(
                    &spec.get("/allele").json_server_rejections(),
                    Input::Params(&[]),
                    Read::<Reply500>::json(),
                )
                .map(|received| received.value.message)
        });
        for _ in 0..3 {
            server
                .next()
                .respond(500, "", r#"{"message":"database offline"}"#);
        }
        let error = source(worker.join().unwrap().unwrap_err());
        assert_eq!(
            (error.reason, error.status),
            (Reason::Unavailable, Some(500))
        );
        assert!(server.requests.try_recv().is_err());
    });
}

#[expect(
    clippy::panic,
    reason = "A cache error must never satisfy a provider-failure assertion"
)]
fn source(error: biomcp_fetch::RequestError) -> biomcp_fetch::SourceError {
    let biomcp_fetch::RequestError::Source(error) = error else {
        panic!("expected provider failure: {error}");
    };
    error
}
