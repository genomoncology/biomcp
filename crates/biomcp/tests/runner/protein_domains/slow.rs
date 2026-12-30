//! A slow InterPro: a stored older reply answers soon, and other card sections are not held up.
use super::super::{
    configuration::invoke,
    launch::{Environment, fixtures},
    mcp,
};
use serde_json::{Value, json};
use std::path::Path;

/// Copy a recording with every InterPro reply slowed to `delay` milliseconds.
fn slowed(replay: &str, to: &Path, delay: u64) -> Result<(), String> {
    let error = |e: std::io::Error| e.to_string();
    for source in std::fs::read_dir(fixtures().join("replies").join(replay)).map_err(error)? {
        let source = source.map_err(error)?;
        if !source.path().is_dir() {
            continue;
        }
        let target = to.join(source.file_name());
        std::fs::create_dir_all(&target).map_err(error)?;
        for file in std::fs::read_dir(source.path()).map_err(error)? {
            let file = file.map_err(error)?;
            let mut text = std::fs::read_to_string(file.path()).map_err(error)?;
            if source.file_name() == "interpro" {
                let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                *value
                    .pointer_mut("/exchanges/0/delay_ms")
                    .ok_or("recorded delay")? = json!(delay);
                text = value.to_string();
            }
            std::fs::write(target.join(file.file_name()), text).map_err(error)?;
        }
    }
    Ok(())
}

fn call(env: &Environment, args: &[&str], replay: &Path) -> Result<Value, String> {
    let mut words: Vec<String> = args.iter().map(|word| (*word).to_owned()).collect();
    words.extend(env.globals(Some(replay), false));
    invoke(env, words, 0)
}

fn expect(value: &Value, wanted: &[(&str, Value)]) -> Result<(), String> {
    for (at, wanted) in wanted {
        if value.pointer(at) != Some(wanted) {
            return Err(format!("{at} is not {wanted}: {value}"));
        }
    }
    Ok(())
}

/// Both pages of a 26-entry protein come from the store, on the command line and hosted.
pub(super) fn stored() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let args = ["protein", "domains", "P27708"];
    store(&env, &args)?;
    store_sql(&env, "DELETE FROM pool_current")?;
    let slow = env.root().join("slow");
    slowed("protein/interpro-reach", &slow, 20_000)?;
    let words = args.map(str::to_owned);
    let hosted = mcp::call_text_hosted(&env, &words, false, &env.globals(Some(&slow), false))?.0;
    for reply in [call(&env, &args, &slow)?, hosted] {
        expect(
            &reply,
            &[
                ("/status", json!("partial")),
                ("/page/total", json!(26)),
                ("/sources/0/state", json!("stale")),
                ("/sources/0/reason", json!("deadline-exceeded")),
            ],
        )?;
        says(
            &reply,
            "InterPro gave no new reply within 3 s, so this is BioMCP's stored copy from 2026-11-28.",
        )?;
    }
    Ok(())
}

/// Ask once while InterPro is quick, then let its replies pass their day.
fn store(env: &Environment, args: &[&str]) -> Result<(), String> {
    let quick = fixtures().join("replies/protein/interpro-reach");
    expect(&call(env, args, &quick)?, &[("/status", json!("complete"))])?;
    store_sql(env, "UPDATE reply SET fresh_until=0")
}

fn store_sql(env: &Environment, sql: &str) -> Result<(), String> {
    rusqlite::Connection::open(env.root().join("case-cache/replay.sqlite"))
        .and_then(|db| db.execute_batch(sql))
        .map_err(|e| e.to_string())
}

fn says(reply: &Value, message: &str) -> Result<(), String> {
    let source = reply.pointer("/sources/0").ok_or("source")?.to_string();
    if source.contains(message) {
        return Ok(());
    }
    Err(format!("the source does not say {message:?}: {source}"))
}

/// The day shown is always the stored reply's own: offline, after a failed fresh read, and in a
/// filtered answer built from it. When part of the answer is missing, no copy is claimed.
pub(super) fn day() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let args = ["protein", "domains", "P27708"];
    let family = [&args[..], &["--type", "family"]].concat();
    let silent = env.root().join("silent");
    slowed("protein/interpro-reach", &silent, 60_000)?;
    let quick = fixtures().join("replies/protein/interpro-reach");
    expect(
        &call(&env, &args, &quick)?,
        &[("/status", json!("complete"))],
    )?;
    // Built from the stored replies while they are current. Once they pass their day, so has it.
    store(&env, &family)?;
    let stale = [
        ("/status", json!("partial")),
        ("/sources/0/state", json!("stale")),
    ];
    let filtered = call(&env, &family, &silent)?;
    expect(&filtered, &stale)?;
    says(
        &filtered,
        "within 3 s, so this is BioMCP's stored copy from 2026-11-28.",
    )?;

    let fresh = call(&env, &[&args[..], &["--fresh"]].concat(), &silent)?;
    expect(&fresh, &stale)?;
    says(
        &fresh,
        "InterPro gave no new reply, so this is BioMCP's stored copy from 2026-11-28.",
    )?;

    store_sql(&env, "DELETE FROM pool_current")?;
    let mut words: Vec<String> = args.map(str::to_owned).into();
    words.extend(env.globals(None, true));
    let offline = invoke(&env, words, 0)?;
    expect(&offline, &stale)?;
    says(&offline, "This is BioMCP's stored copy from 2026-11-28.")?;

    store_sql(
        &env,
        "DELETE FROM pool_current; DELETE FROM reply WHERE url LIKE '%cursor=%'",
    )?;
    let mut words: Vec<String> = args.map(str::to_owned).into();
    words.extend(env.globals(Some(&silent), false));
    let part = invoke(&env, words, 4)?;
    expect(
        &part,
        &[
            ("/status", json!("failed")),
            ("/sources/0/state", json!("failed")),
            ("/sources/0/reason", json!("deadline-exceeded")),
        ],
    )?;
    if part.to_string().contains("stored copy") {
        return Err(format!("a missing answer is called a stored copy: {part}"));
    }
    Ok(())
}

/// The recording of P10721, a refusal and then its 15 entries, with its exchanges changed by `edit`.
fn recorded(to: &Path, edit: impl FnOnce(&mut Vec<Value>)) -> Result<(), String> {
    slowed("protein/slow-domains", to, 718)?;
    for file in std::fs::read_dir(to.join("interpro")).map_err(|e| e.to_string())? {
        let path = file.map_err(|e| e.to_string())?.path();
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if let Some(exchanges) = value.get_mut("exchanges").and_then(Value::as_array_mut)
            && exchanges.len() == 2
        {
            edit(exchanges);
            return std::fs::write(&path, value.to_string()).map_err(|e| e.to_string());
        }
    }
    Err("no recorded refusal".into())
}

fn change(exchange: Option<&mut Value>, fields: &[(&str, Value)]) {
    if let Some(exchange) = exchange.and_then(Value::as_object_mut) {
        exchange.extend(
            fields
                .iter()
                .map(|(name, v)| ((*name).to_owned(), v.clone())),
        );
    }
}

/// Refuse first with `status`, asking for a wait of `seconds`, then answer.
fn refused(to: &Path, status: u16, seconds: Option<u64>) -> Result<(), String> {
    let wait = seconds.map(|seconds| seconds * 1_000);
    recorded(to, |exchanges| {
        let fields = [("status", json!(status)), ("retry_after_ms", json!(wait))];
        change(exchanges.first_mut(), &fields);
    })
}

const P10721: [&str; 3] = ["protein", "domains", "P10721"];
const P10721_FRESH: [&str; 4] = ["protein", "domains", "P10721", "--fresh"];

/// A refusal is asked once more after a wait of at most 3 s; a longer one is passed on at once.
pub(super) fn retry_after() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = env.root().join("refusing");
    for (status, seconds) in [(429, Some(1)), (503, Some(3)), (503, None)] {
        refused(&replay, status, seconds)?;
        whole(&call(&env, &P10721_FRESH, &replay)?)?;
    }
    let env = Environment::new().map_err(|e| e.to_string())?;
    for (status, seconds, reason) in [
        (503, 4, "unavailable"),
        (503, 600, "unavailable"),
        (429, 30, "rate-limited"),
    ] {
        refused(&replay, status, Some(seconds))?;
        let mut words: Vec<String> = P10721.map(str::to_owned).into();
        words.extend(env.globals(Some(&replay), false));
        expect(
            &invoke(&env, words, 4)?,
            &[
                ("/sources/0/reason", json!(reason)),
                ("/sources/0/notices/0/retry_after_seconds", json!(seconds)),
            ],
        )?;
    }
    Ok(())
}

fn whole(reply: &Value) -> Result<(), String> {
    expect(
        reply,
        &[
            ("/sources/0/state", json!("ok")),
            ("/page/total", json!(15)),
        ],
    )
}

/// Store P10721's 15 entries, and leave a recording that gives them after 0.7 s.
fn stored_entries(env: &Environment, replay: &Path) -> Result<(), String> {
    recorded(replay, |exchanges| {
        drop(exchanges.remove(0));
        change(exchanges.first_mut(), &[("delay_ms", json!(718))]);
    })?;
    whole(&call(env, &P10721, replay)?)
}

/// A stored copy served after a refusal still says when InterPro asked to be asked again.
pub(super) fn refused_copy() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = env.root().join("refusing");
    stored_entries(&env, &replay)?;
    store_sql(
        &env,
        "UPDATE reply SET fresh_until=0; DELETE FROM pool_current",
    )?;
    refused(&replay, 503, Some(600))?;
    for args in [&P10721_FRESH[..], &P10721] {
        let reply = call(&env, args, &replay)?;
        expect(
            &reply,
            &[
                ("/page/total", json!(15)),
                ("/sources/0/state", json!("stale")),
                ("/sources/0/reason", json!("unavailable")),
                ("/sources/0/notices/0/retry_after_seconds", json!(600)),
            ],
        )?;
        says(
            &reply,
            "InterPro gave no new reply, so this is BioMCP's stored copy from 2026-12-28.",
        )?;
    }
    Ok(())
}

/// With a 1 s limit of the user's own, a fresh read still asks InterPro and takes its new answer.
pub(super) fn short_limit() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = env.root().join("quick");
    stored_entries(&env, &replay)?;
    env.config(&json!({"source_timeout_seconds":{"interpro":1}}))
        .map_err(|e| e.to_string())?;
    whole(&call(&env, &P10721_FRESH, &replay)?)
}

/// InterPro's 204 means no domains, also without a media type, and replaces the stored ones.
pub(super) fn nothing() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = env.root().join("nothing");
    stored_entries(&env, &replay)?;
    recorded(&replay, |exchanges| {
        let fields = [
            ("status", json!(204)),
            ("content_type", json!("")),
            ("body", json!({"kind":"text", "value":""})),
        ];
        change(exchanges.first_mut(), &fields);
    })?;
    for args in [&P10721_FRESH[..], &P10721] {
        expect(
            &call(&env, args, &replay)?,
            &[
                ("/status", json!("complete")),
                ("/sources/0/state", json!("ok")),
                ("/page/total", json!(0)),
                ("/result/items", json!([])),
            ],
        )?;
    }
    Ok(())
}

/// A hosted server with two places, whose only way to InterPro is `proxy`.
#[cfg(unix)]
fn two_places(
    certs: &Environment,
    proxy: std::net::SocketAddr,
    certificate: String,
) -> Result<super::super::http::Server, String> {
    let pem = certs.root().join("source.pem");
    std::fs::write(&pem, certificate).map_err(|e| e.to_string())?;
    let config = json!({"proxy":format!("http://{proxy}"), "ca_bundle":pem, "http_max_calls":2,
        "mcp_queue_wait_seconds":30});
    super::super::http::Server::configured_globals(
        "127.0.0.1:0",
        Some(config),
        None,
        None,
        None,
        &["--hosted".into()],
    )
}

#[cfg(unix)]
fn question(id: u64, args: &[&str]) -> String {
    let call = json!({"name":"biomcp", "arguments":{"args":args}});
    mcp::request(json!(id), "tools/call", call).to_string()
}

/// Read a hosted reply that must come within `seconds` and say every one of `parts`.
#[cfg(unix)]
fn hears(mut reply: std::net::TcpStream, seconds: u64, parts: &[&str]) -> Result<(), String> {
    use std::io::Read;
    let mut text = String::new();
    reply
        .set_read_timeout(Some(std::time::Duration::from_secs(seconds)))
        .and_then(|()| reply.read_to_string(&mut text))
        .map_err(|e| format!("the question kept its place: {e}"))?;
    match parts.iter().find(|part| !text.contains(**part)) {
        Some(part) => Err(format!("the reply does not say {part}: {text}")),
        None => Ok(()),
    }
}

#[cfg(unix)]
fn third(server: &super::super::http::Server) -> Result<(), String> {
    let (status, reply) = server.request("POST", "/mcp", &question(3, &["help"]))?;
    if status != 200 || reply.pointer("/result/isError") != Some(&json!(false)) {
        return Err(format!("no place was left for another question: {reply}"));
    }
    Ok(())
}

/// While one question waits for a silent InterPro, a second one gives up its turn soon, so a
/// hosted server with two places still answers everybody else.
#[cfg(unix)]
pub(super) fn turn() -> Result<(), String> {
    let certs = Environment::new().map_err(|e| e.to_string())?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let proxy = listener.local_addr().map_err(|e| e.to_string())?;
    let (certificate, _) = super::super::network_stub::identity(&["www.ebi.ac.uk"])?;
    let server = two_places(&certs, proxy, certificate)?;
    let send =
        |id, args: &[&str]| super::super::call_queue::send(server.address, &question(id, args));
    let first = send(1, &["protein", "domains", "P04637"])?;
    let held = super::super::hosted_cancel::accept(&listener)?;
    let second = send(2, &["protein", "domains", "P15056"])?;
    hears(
        second,
        30,
        &[
            "local-quota",
            "InterPro is busy",
            "Ask again in about half a minute",
        ],
    )?;
    third(&server)?;
    drop((held, first));
    Ok(())
}

/// Two questions that InterPro refuses, asking for 30 s, are both answered at once: neither sleeps
/// in one of the server's two places, and InterPro is asked once for each.
#[cfg(unix)]
pub(super) fn refused_places() -> Result<(), String> {
    let certs = Environment::new().map_err(|e| e.to_string())?;
    let stub = super::super::network_stub::Stub::with_headers(
        &["www.ebi.ac.uk"],
        |_| "application/json",
        |_| Ok(r#"{"detail":"Timed out waiting for a free Elasticsearch slot"}"#.into()),
        |_, bytes| bytes,
        |_| 503,
        |_| "Retry-After: 30\r\n".into(),
    )?;
    let server = two_places(&certs, stub.address, stub.certificate.clone())?;
    let questions = [(1, "P36888"), (2, "P10721")].map(|(id, protein)| {
        let body = question(id, &["protein", "domains", protein]);
        super::super::call_queue::send(server.address, &body)
    });
    for reply in questions {
        let parts = ["InterPro refused this request", "retry_after_seconds"];
        hears(reply?, 20, &parts)?;
    }
    third(&server)?;
    match stub.finish()?.len() {
        2 => Ok(()),
        asked => Err(format!(
            "InterPro was asked {asked} times for two questions"
        )),
    }
}

/// Beside other sections InterPro stops at its 8 s; alone it is waited for.
pub(super) fn sections() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let slow = env.root().join("slow");
    slowed("protein/native-sections", &slow, 20_000)?;
    let args = [
        "get",
        "protein",
        "P00533",
        "domains",
        "complexes",
        "interactions",
    ];
    let card = call(&env, &args, &slow)?;
    expect(
        &card,
        &[
            ("/status", json!("partial")),
            (
                "/result/items/0/sections/domains/state",
                json!("unavailable"),
            ),
            ("/result/items/0/sections/complexes/state", json!("empty")),
            ("/result/items/0/sections/interactions/state", json!("data")),
            ("/next/0/args", json!(["protein", "domains", "P00533"])),
        ],
    )?;
    if !card.to_string().contains("at its 8 s limit") {
        return Err(format!("InterPro held up the other sections: {card}"));
    }
    let alone = call(&env, &["get", "protein", "P00533", "domains"], &slow)?;
    expect(
        &alone,
        &[
            ("/status", json!("complete")),
            ("/result/items/0/sections/domains/data/total", json!(15)),
        ],
    )
}
