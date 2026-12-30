use super::*;
use biomcp_test_support::wait::machine_wait;

#[test]
fn legacy_recording_has_no_acquisition_time() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let spec = spec(&server);
    let capture = fetch(Mode::Record {
        dir: dir.path().to_owned(),
    });
    thread::scope(|scope| {
        let worker = scope.spawn(|| get(&capture, spec));
        server.next().ok();
        worker.join().unwrap().unwrap();
    });
    drop(capture);
    let path = file(dir.path());
    let mut recording: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    recording["exchanges"][0]
        .as_object_mut()
        .unwrap()
        .remove("fetched");
    std::fs::write(path, serde_json::to_vec(&recording).unwrap()).unwrap();
    let replay = fetch(Mode::Replay {
        dir: dir.path().to_owned(),
    });
    let leg = replay.leg(spec, replay.deadline(machine_wait(Duration::from_secs(10))));
    let (_, metadata) = leg
        .call(
            &spec.get("/answer"),
            Input::Params(&[]),
            Read::<Answer>::json(),
        )
        .map(|received| (received.value, received.meta))
        .unwrap();
    assert_eq!(
        metadata.fetched, None,
        "legacy recordings cannot establish acquisition time"
    );
}

#[derive(serde::Deserialize)]
#[serde(transparent)]
struct Refusal(Box<serde_json::value::RawValue>);

impl biomcp_fetch::Reply for Refusal {
    fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
        Ok(())
    }
}

fn recorded(body: &str, expected: &str) {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let spec = spec(&server);
    let capture = fetch(Mode::Record {
        dir: dir.path().to_owned(),
    });
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            capture
                .leg(spec, capture.deadline(machine_wait(CAPTURE_WAIT)))
                .call(
                    &spec.get("/answer"),
                    Input::Params(&[]),
                    Read::<Refusal>::json(),
                )
                .unwrap()
                .value
        });
        server.next().respond(200, "", body);
        assert!(
            worker.join().unwrap().0.get() == body,
            "recording changed the live reply"
        );
    });
    let stored = std::fs::read_to_string(file(dir.path())).unwrap();
    assert!(stored.contains(expected), "unexpected saved refusal");
}

fn refusal(caller: &str, saved: &str) {
    let body = format!(
        r#"{{"error":"API rate limit exceeded","api-key":"{caller}","count":"4","limit":"3"}}"#
    );
    recorded(&body, &body.replace(caller, saved));
}

fn invented_ipv6() -> String {
    std::net::Ipv6Addr::new(0x2abc, 0x1234, 0, 0, 0, 0, 0, 57).to_string()
}

#[test]
fn ipv6_refusal_changes_only_on_disk() {
    refusal(&invented_ipv6(), "2001:db8::1");
}

#[test]
fn ipv4_refusal_changes_only_on_disk() {
    refusal(&format!("45.67.89.{}", 57), "192.0.2.1");
}

#[test]
fn nonpublic_callers_survive() {
    for caller in ["10.0.0.1", "127.0.0.1", "fe80::2", "2001:db8::5"] {
        refusal(caller, caller);
    }
}

#[test]
fn text_lines_keep_their_boundaries_in_saved_json() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::new();
    let body = format!("refusal\n{}\nClient_IP: 45.67.89.{}\n", invented_ipv6(), 57);
    capture(&server, spec(&server), dir.path(), &[(200, "", &body)]);
    let stored = std::fs::read_to_string(file(dir.path())).unwrap();
    assert!(
        stored.contains(r"refusal\n2001:db8::1\nClient_IP: 192.0.2.1\n"),
        "escaped line boundaries hid caller addresses"
    );
}

#[test]
fn caller_field_spellings_preserve_other_values() {
    let v4 = format!("45.67.89.{}", 57);
    let fields = [
        "api-key",
        "api_key",
        "apiKey",
        "ip",
        "clientIp",
        "client_ip",
        "remote_addr",
        "X-Forwarded-For",
        "X-Real-IP",
        "CF-Connecting-IP",
        "X_real-iP_",
    ];
    let reply = |value: &str| {
        let keys = fields
            .map(|name| format!(r#""{name}": "{value}""#))
            .join(", ");
        format!(r#"{{{keys}, "zip":"{v4}", "version":"{v4}", "description":"{v4}"}}"#)
    };
    recorded(&reply(&v4), &reply("192.0.2.1"));
}

#[test]
fn caller_ipv6_colons_preserve_punctuation() {
    let v6 = invented_ipv6();
    let body = format!(r#"{{"log":"X-Forwarded-For:{v6}\nrequests from {v6}: slow down"}}"#);
    recorded(&body, &body.replace(&v6, "2001:db8::1"));
}

#[test]
fn caller_tabs_and_nested_quotes_preserve_escapes() {
    let v4 = format!("45.67.89.{}", 57);
    let inner = format!(r#"{{"api-key":"{v4}"}}"#);
    let nested = serde_json::json!({"body": inner}).to_string();
    let body = serde_json::json!({"log": format!("X-Forwarded-For:\t{v4}\n{nested}")}).to_string();
    recorded(&body, &body.replace(&v4, "192.0.2.1"));
}
