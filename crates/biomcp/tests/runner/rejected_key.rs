//! A publisher's refusal of the caller's key is named in an ordinary reply, over the wire.
use super::super::{http::Server, launch::Environment, network_stub::Stub, request_keys};
use crate::runner::transcript::trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check<T = ()> = Result<T, String>;
/// Made up. No publisher issued it.
const MADE_UP: &str = "made-up-4c1d9e7b20f84a6395d2c7e1b08f";
/// Also made up, for the environment variable.
const MADE_UP_VARIABLE: &str = "made-up-e52a7c0946bd4f18a3f6d90b7c21";

struct Publisher {
    source: &'static str,
    config: &'static str,
    variable: &'static str,
    hosts: &'static [&'static str],
    args: &'static [&'static str],
    status: u16,
    /// The publisher's reply; `{sent}` stands for the key it repeats.
    refusal: &'static str,
    local: &'static str,
    /// The local text for a key from the environment.
    environment: &'static str,
    hosted: &'static str,
    /// The source's reason when the same refusal answers a call that sent no key.
    keyless: &'static str,
}

const PUBMED: Publisher = Publisher {
    source: "pubmed",
    config: "ncbi_api_key",
    variable: "NCBI_API_KEY",
    hosts: &["eutils.ncbi.nlm.nih.gov"],
    args: &[
        "search",
        "article",
        "KRAS",
        "--exact-term",
        "--source",
        "pubmed",
        "--limit",
        "1",
    ],
    status: 400,
    refusal: r#"{"error":"API key invalid","api-key":"{sent}","type":"invalid","status":"unknown"}"#,
    local: "NCBI rejected your saved API key. Check it with `biomcp key check ncbi`, or delete it with `biomcp key remove ncbi`.",
    environment: "NCBI rejected the API key in NCBI_API_KEY. Check it with `biomcp key check ncbi`, or correct or unset that variable.",
    hosted: "NCBI rejected your saved API key. Check or delete it in your account settings.",
    keyless: "rejected",
};
const PUBLISHERS: &[Publisher] = &[
    PUBMED,
    // NCBI's words for a key of the wrong shape, as a mistyped one often is.
    Publisher {
        refusal: r#"{"error":"API key not wellformed","api-key":"{sent}","type":"api-key-fake","status":"unknown"}"#,
        ..PUBMED
    },
    Publisher {
        source: "openfda-label",
        config: "openfda_api_key",
        variable: "OPENFDA_API_KEY",
        hosts: &["api.fda.gov", "dailymed.nlm.nih.gov", "mychem.info"],
        args: &["get", "drug", "imatinib", "label"],
        status: 403,
        refusal: r#"{"error":{"code":"API_KEY_INVALID","message":"An invalid api_key was supplied."}}"#,
        local: "openFDA rejected your saved API key. Check it with `biomcp key check openfda`, or delete it with `biomcp key remove openfda`.",
        environment: "openFDA rejected the API key in OPENFDA_API_KEY. Check it with `biomcp key check openfda`, or correct or unset that variable.",
        hosted: "openFDA rejected your saved API key. Check or delete it in your account settings.",
        keyless: "rejected",
    },
    Publisher {
        source: "nci",
        config: "nci_api_key",
        variable: "NCI_API_KEY",
        hosts: &["clinicaltrialsapi.cancer.gov"],
        args: &[
            "search",
            "trial",
            "--condition",
            "C3224",
            "--source",
            "nci",
            "--limit",
            "1",
        ],
        status: 401,
        refusal: r#"{"message":"Forbidden"}"#,
        local: "NCI rejected your saved API key. Check it with `biomcp key check nci`, or delete it with `biomcp key remove nci`.",
        environment: "NCI rejected the API key in NCI_API_KEY. Check it with `biomcp key check nci`, or correct or unset that variable.",
        hosted: "NCI rejected your saved API key. Check or delete it in your account settings.",
        keyless: "no-key",
    },
    Publisher {
        source: "semantic-scholar",
        config: "semantic_scholar_api_key",
        variable: "S2_API_KEY",
        hosts: &["api.semanticscholar.org"],
        args: &["get", "author", "semantic-scholar:123"],
        status: 403,
        refusal: r#"{"message":"Forbidden"}"#,
        local: "Semantic Scholar rejected your saved API key. Check it with `biomcp key check semantic-scholar`, or delete it with `biomcp key remove semantic-scholar`.",
        environment: "Semantic Scholar rejected the API key in S2_API_KEY. Check it with `biomcp key check semantic-scholar`, or correct or unset that variable.",
        hosted: "Semantic Scholar rejected your saved API key. Check or delete it in your account settings.",
        keyless: "rejected",
    },
];

pub(super) fn trials() -> Vec<Trial> {
    let mut trials: Vec<_> = PUBLISHERS
        .iter()
        .enumerate()
        .flat_map(|(index, publisher)| {
            let name = |surface| {
                format!(
                    "source-key-check/rejected-in-reply/{}-{index}-{surface}",
                    publisher.source
                )
            };
            [
                trial(name("local"), || local(publisher).map_err(Into::into)),
                trial(name("environment"), || {
                    environment(publisher).map_err(Into::into)
                }),
                trial(name("both"), || both(publisher).map_err(Into::into)),
                trial(name("hosted"), || hosted(publisher).map_err(Into::into)),
            ]
        })
        .collect();
    trials.push(trial(
        "source-key-check/rejected-in-reply/other-ncbi-refusal",
        || other_refusal().map_err(Into::into),
    ));
    trials.push(trial(
        "source-key-check/rejected-in-reply/shared-page",
        || shared_page().map_err(Into::into),
    ));
    trials
}

fn local(publisher: &'static Publisher) -> Check {
    let reply = cli(publisher, MADE_UP, "")?;
    named(&reply, publisher, "rejected", Some(publisher.local))?;
    let reply = cli(publisher, "", "")?;
    keyless(&reply, publisher)
}

fn environment(publisher: &'static Publisher) -> Check {
    let reply = cli(publisher, "", MADE_UP_VARIABLE)?;
    named(&reply, publisher, "rejected", Some(publisher.environment))
}

/// The settings win, so the text is about the saved key.
fn both(publisher: &'static Publisher) -> Check {
    let reply = cli(publisher, MADE_UP, MADE_UP_VARIABLE)?;
    named(&reply, publisher, "rejected", Some(publisher.local))
}

fn hosted(publisher: &'static Publisher) -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let (_stub, config) = refusing(publisher, &env)?;
    let config = |key: &str| config_with(&config, publisher, key);
    let header = format!(
        "x-biomcp-key-{}: {MADE_UP}\r\n",
        publisher.config.replace('_', "-")
    );
    let mut server = hosted_server(config(""), None)?;
    named(
        &call(&server, publisher, &header)?,
        publisher,
        "rejected",
        Some(publisher.hosted),
    )?;
    keyless(&call(&server, publisher, "")?, publisher)?;
    server.stop()?;

    // The caller saved nothing here: the refused key is the server's own.
    let variable = (publisher.variable, MADE_UP_VARIABLE);
    for (saved, variable) in [(MADE_UP, None), ("", Some(variable))] {
        let mut server = hosted_server(config(saved), variable)?;
        named(&call(&server, publisher, "")?, publisher, "rejected", None)?;
        server.stop()?;
    }
    Ok(())
}

/// A call that sent no key keeps its reply. Hosted NCI asks for a key before it asks the source.
fn keyless(reply: &Value, publisher: &Publisher) -> Check {
    if reply.pointer("/error/message")
        == Some(&json!("add the source key in your account settings"))
    {
        return Ok(());
    }
    named(reply, publisher, publisher.keyless, None)
}

/// NCBI repeats the key in other errors too. Those say nothing about the key.
fn other_refusal() -> Check {
    const OTHER: Publisher = Publisher {
        refusal: r#"{"error":"Invalid request","api-key":"{sent}","type":"client"}"#,
        ..PUBMED
    };
    named(&cli(&OTHER, MADE_UP, "")?, &OTHER, "bad-reply", None)
}

/// Hosted callers share saved search pages. One caller's refused key is never named to another.
fn shared_page() -> Check {
    let keyed = |request: &str| request.contains(MADE_UP);
    let stub = Stub::with_headers(
        PUBMED.hosts,
        |_| "application/json",
        move |request| {
            Ok(if keyed(request) {
                PUBMED.refusal.replace("{sent}", MADE_UP)
            } else if request.contains("/esummary.fcgi") {
                let title = |id: &str| {
                    json!({"uid": id, "title": "Synthetic title", "pubdate": "2026 Jan",
                        "fulljournalname": "Synthetic Journal", "authors": [{"name": "Test A"}],
                        "articleids": [{"idtype": "pubmed", "value": id}]})
                };
                let id = if request.contains("id=222") {
                    "222"
                } else {
                    "111"
                };
                json!({"result": {"uids": [id], id: title(id)}}).to_string()
            } else {
                json!({"esearchresult": {"count": "2", "retmax": "9999", "retstart": "0",
                    "idlist": ["111", "222"]}})
                .to_string()
            })
        },
        |_, bytes| bytes,
        move |request| if keyed(request) { 400 } else { 200 },
        |_| String::new(),
    )?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    let ca = env.root().join("ca.pem");
    std::fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let config = config_with(&(format!("http://{}", stub.address), ca), &PUBMED, "");
    let mut server = hosted_server(config, None)?;
    stub.retain(server.environment().shared_root());
    let search = |word: &str, more: &[&str], headers: &str| {
        let mut args = vec!["search", "article", word];
        args.extend(["--exact-term", "--source", "pubmed", "--limit", "1"]);
        args.extend(more);
        let reply = request_keys::call(&server, &args, headers, false)?;
        reply
            .pointer("/result/structuredContent")
            .cloned()
            .ok_or_else(|| format!("missing hosted content: {reply}"))
    };
    // Another search saves the second paper's summary, which then goes out of date.
    search("BRAF", &["--offset", "1"], "")?;
    let first = search("KRAS", &[], "")?;
    let pool = first
        .pointer("/page/pool/id")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("no saved search: {first}"))?;
    age_replies(server.environment().root())?;
    let header = format!("x-biomcp-key-ncbi-api-key: {MADE_UP}\r\n");
    let refused = search("KRAS", &["--offset", "1"], &header)?;
    if refused.pointer("/page/pool/id") != Some(&json!(pool)) {
        return Err(format!(
            "the callers did not share one saved search: {refused}"
        ));
    }
    named(&refused, &PUBMED, "rejected", Some(PUBMED.hosted))?;
    let other = search("KRAS", &["--offset", "1", "--pool", pool], "")?;
    if other.to_string().contains("rejected your saved API key") {
        return Err(format!("another caller was told of the key: {other}"));
    }
    server.stop()
}

/// Make every saved source reply out of date.
fn age_replies(root: &std::path::Path) -> Check {
    let mut folders = vec![root.to_path_buf()];
    let mut aged = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|kind| kind == "sqlite") {
                aged += rusqlite::Connection::open(&path)
                    .and_then(|db| {
                        db.execute("UPDATE reply SET fresh_until = unixepoch() - 60", [])
                    })
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    if aged == 0 {
        return Err("no saved reply to age".into());
    }
    Ok(())
}

/// The proxy address and certificate file of a stub that answers with the publisher's refusal.
fn refusing(
    publisher: &'static Publisher,
    env: &Environment,
) -> Check<(Stub, (String, std::path::PathBuf))> {
    let stub = Stub::with_headers(
        publisher.hosts,
        |_| "application/json",
        |request| {
            let sent = [MADE_UP, MADE_UP_VARIABLE]
                .into_iter()
                .find(|key| request.contains(key))
                .unwrap_or_default();
            Ok(publisher.refusal.replace("{sent}", sent))
        },
        |_, bytes| bytes,
        |_| publisher.status,
        |_| String::new(),
    )?;
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    std::fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let proxy = format!("http://{}", stub.address);
    Ok((stub, (proxy, ca)))
}

fn config_with(
    (proxy, ca): &(String, std::path::PathBuf),
    publisher: &Publisher,
    key: &str,
) -> Value {
    json!({"proxy": proxy, "ca_bundle": ca, "keys": {publisher.config: key}})
}

/// Run the command with these keys in the settings and the variable. An empty key counts as none.
fn cli(publisher: &'static Publisher, saved: &str, variable: &str) -> Check<Value> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let (stub, config) = refusing(publisher, &env)?;
    env.config(&config_with(&config, publisher, saved))
        .map_err(|e| e.to_string())?;
    let args: Vec<_> = publisher.args.iter().map(|arg| (*arg).into()).collect();
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .env(publisher.variable, variable)
        .output()
        .map_err(|e| e.to_string())?;
    for stream in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(stream);
        if [MADE_UP, MADE_UP_VARIABLE]
            .iter()
            .any(|key| text.contains(key))
        {
            return Err("the key escaped in command output".into());
        }
    }
    let requests = stub.finish()?;
    let sent =
        |key: &str| !key.is_empty() && requests.iter().any(|(_, request)| request.contains(key));
    if sent(saved) == saved.is_empty()
        || sent(variable) != (saved.is_empty() && !variable.is_empty())
    {
        return Err("the publisher was sent the wrong key".into());
    }
    serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
}

/// Start a hosted server, with its own key in a variable when one is given.
fn hosted_server(config: Value, variable: Option<(&str, &str)>) -> Check<Server> {
    Server::configured_globals(
        "127.0.0.1:0",
        Some(config),
        None,
        variable,
        None,
        &["--hosted".into()],
    )
}

fn call(server: &Server, publisher: &Publisher, headers: &str) -> Check<Value> {
    // Semantic Scholar answers hosted callers only for academic use.
    let headers = format!("{headers}x-biomcp-use: academic\r\n");
    let reply = request_keys::call(server, publisher.args, &headers, false)?;
    let text = reply.to_string();
    if text.contains(MADE_UP) || text.contains(MADE_UP_VARIABLE) {
        return Err("the key escaped in a hosted reply".into());
    }
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or_else(|| format!("missing hosted content: {reply}"))
}

/// The source's entry gives this reason, and one key notice or none.
fn named(reply: &Value, publisher: &Publisher, reason: &str, notice: Option<&str>) -> Check {
    let Some(row) = reply
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row["source"] == publisher.source))
    else {
        return Err(format!("no {} entry: {reply}", publisher.source));
    };
    let notices: Vec<_> = row
        .get("notices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|notice| notice["message"].as_str())
        .filter(|message| message.contains("API key"))
        .collect();
    if row["reason"] != reason || notices != notice.into_iter().collect::<Vec<_>>() {
        return Err(format!(
            "expected reason {reason} and key notice {notice:?}: {row}"
        ));
    }
    Ok(())
}
