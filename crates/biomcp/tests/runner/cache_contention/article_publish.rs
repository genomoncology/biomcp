//! Feature article-search: a writer arriving during fetch cannot erase checked items.
use super::super::{
    launch::Environment,
    mcp::{exchange_hosted, exchange_with_globals, request},
    network_stub::Stub,
};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{fs, sync::mpsc, time::Instant};

use super::release;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("article-search/late-store-lock-keeps-fetched-items", || {
            check().map_err(Into::into)
        }),
        transcript_trial(
            "article-search/late-store-lock-names-the-typed-search-again",
            || again(false, true).map_err(Into::into),
        ),
        transcript_trial(
            "article-search/late-store-lock-names-the-hosted-typed-search-again",
            || again(true, true).map_err(Into::into),
        ),
        transcript_trial(
            "article-search/late-store-lock-names-the-hosted-search-again",
            || again(true, false).map_err(Into::into),
        ),
        transcript_trial(
            "article-search/failed-pool-store-keeps-pubmed-titles",
            || {
                pubmed_titles(
                "esearch.fcgi",
                "CREATE TRIGGER refuse BEFORE INSERT ON pool BEGIN SELECT RAISE(ABORT,'refused'); END",
            )
            .map_err(Into::into)
            },
        ),
        transcript_trial(
            "article-search/failed-title-store-keeps-pubmed-titles",
            || {
                pubmed_titles(
                "esummary.fcgi",
                "CREATE TRIGGER refuse BEFORE UPDATE ON pool_item BEGIN SELECT RAISE(ABORT,'refused'); END",
            )
            .map_err(Into::into)
            },
        ),
    ]
}

type Held = mpsc::Receiver<(rusqlite::Connection, Instant)>;

/// An article source whose reply arrives just after another writer has taken the store.
fn held_during_fetch() -> Result<(Environment, Stub, Held), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let path = env.root().join(format!(
        "cache/biomcp/cache-{}-{}.sqlite",
        biomcp_fetch::CACHE_NAMESPACE_VERSION,
        biomcp_query::store::CACHE_NAMESPACE_VERSION
    ));
    let (writer, held) = mpsc::channel();
    let stub = Stub::for_source(
        "api.semanticscholar.org",
        "application/json",
        move |request| {
            if !request.contains("/graph/v1/paper/search") {
                return Err(format!("unexpected article request: {request}"));
            }
            let db = rusqlite::Connection::open(&path).map_err(|e| e.to_string())?;
            db.execute_batch("BEGIN IMMEDIATE")
                .map_err(|e| e.to_string())?;
            writer
                .send((db, Instant::now()))
                .map_err(|e| e.to_string())?;
            Ok(json!({"total":2,"offset":0,"data":[{
                "paperId":"0123456789abcdef0123456789abcdef01234567",
                "title":"Synthetic fetched article","externalIds":{},"year":2026
            }]})
            .to_string())
        },
    )?;
    stub.retain(env.shared_root());
    let ca = env.root().join("source-ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"proxy":format!("http://{}",stub.address),"ca_bundle":ca}))
        .map_err(|e| e.to_string())?;
    Ok((env, stub, held))
}

/// A typed tool and a hosted server refuse `--fresh`, so an unsaved answer names the same search
/// again (1664).
fn again(hosted: bool, typed: bool) -> Result<(), String> {
    let (env, stub, held) = held_during_fetch()?;
    let (call, mode) = if typed {
        let search = json!({"query":"synthetic fetched","source":["semantic-scholar"],"limit":1,"exact_term":true});
        let arguments = json!({"action":"search","search":search});
        (json!({"name":"article","arguments":arguments}), "typed")
    } else {
        let words = json!({"args":SEARCH});
        (json!({"name":"biomcp","arguments":words}), "single")
    };
    let frame = [request(json!(1), "tools/call", call.clone())];
    let globals = ["--tool-mode".into(), mode.into()];
    let replies = if hosted {
        exchange_hosted(&env, &frame, &globals, "x-biomcp-use: academic\r\n")?
    } else {
        exchange_with_globals(&env, &frame, &globals)?
    };
    release(&held).map_err(|error| format!("{error}: {replies:?}"))?;
    stub.finish()?;
    let answer = replies
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("search failed: {replies:?}"))?;
    let steps = answer
        .get("next")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("an unsaved search names no way on: {answer}"))?;
    let same = |step: &Value| {
        let at = |path| step.pointer(path) == call.pointer(path);
        step.get("kind") == Some(&json!("restart"))
            && if typed {
                step.get("name") == call.get("name")
                    && at("/arguments/search/query")
                    && at("/arguments/search/source")
            } else {
                step.get("args")
                    .and_then(Value::as_array)
                    .is_some_and(|args| {
                        args.contains(&json!(SEARCH[2])) && !args.contains(&json!("--fresh"))
                    })
            }
    };
    if answer.pointer("/sources/0/notices/0/reason") != Some(&json!("busy"))
        || !matches!(steps.as_slice(), [step] if same(step))
    {
        return Err(format!("an unsaved search names the wrong step: {answer}"));
    }
    Ok(())
}

const SEARCH: [&str; 8] = [
    "search",
    "article",
    "synthetic fetched",
    "--source",
    "semantic-scholar",
    "--limit",
    "1",
    "--exact-term",
];

fn check() -> Result<(), String> {
    let (env, stub, held) = held_during_fetch()?;
    let args = SEARCH.map(str::to_owned);
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|e| e.to_string())?;
    release(&held)?;
    let requests = stub.finish()?;
    let answer: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    if requests.len() != 1
        || answer.pointer("/result/items/0/title").is_none()
            && answer.pointer("/result/items/0/header/title").is_none()
        || answer.pointer("/page/pool").is_some_and(|p| !p.is_null())
        || !answer
            .get("sources")
            .and_then(Value::as_array)
            .is_some_and(|sources| {
                sources.iter().any(|s| {
                    s.get("notices").and_then(Value::as_array).is_some_and(|n| {
                        n.iter()
                            .any(|n| n.get("kind") == Some(&json!("cache-problem")))
                    })
                })
            })
        || !answer
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(|next| {
                next.iter().any(|n| {
                    n.get("kind") == Some(&json!("restart"))
                        || n.get("kind") == Some(&json!("retry"))
                })
            })
    {
        return Err(format!(
            "late store contention erased fetched article or continuation safety: exit={:?}; reply={answer}",
            output.status.code()
        ));
    }
    Ok(())
}

/// PubMed rows arrive without titles, so a store that refuses them must not cost the titles.
/// During the `failing_on` request, `trigger` makes the store refuse the write that follows.
fn pubmed_titles(failing_on: &'static str, trigger: &'static str) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let path = env.root().join(format!(
        "cache/biomcp/cache-{}-{}.sqlite",
        biomcp_fetch::CACHE_NAMESPACE_VERSION,
        biomcp_query::store::CACHE_NAMESPACE_VERSION
    ));
    let stub = Stub::for_source(
        "eutils.ncbi.nlm.nih.gov",
        "application/json",
        move |request| {
            if request.contains(failing_on) {
                rusqlite::Connection::open(&path)
                    .and_then(|db| db.execute_batch(trigger))
                    .map_err(|e| e.to_string())?;
            }
            Ok(if request.contains("esearch.fcgi") {
                json!({"esearchresult":{"count":"1","idlist":["99000001"]}})
            } else {
                json!({"result":{"uids":["99000001"],"99000001":{
                    "uid":"99000001","title":"Synthetic stored title","fulljournalname":"Synthetic journal",
                    "pubdate":"2026","authors":[],"pubtype":["Journal Article"],"articleids":[]
                }}})
            }
            .to_string())
        },
    )?;
    stub.retain(env.shared_root());
    let ca = env.root().join("source-ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    // The stub serves PubMed only, so the page's Europe PMC access lookup (1046) stays off.
    env.config(&json!({"proxy":format!("http://{}",stub.address),"ca_bundle":ca,"disable_sources":["europepmc"]}))
        .map_err(|e| e.to_string())?;
    let args = ["search", "article", "synthetic stored", "--exact-term"].map(str::to_owned);
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|e| e.to_string())?;
    stub.finish()?;
    let answer: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    if answer.pointer("/result/items/0/header/title") != Some(&json!("Synthetic stored title"))
        || answer.get("status") != Some(&json!("complete"))
        || answer.pointer("/sources/0/notices/0/kind") != Some(&json!("cache-problem"))
    {
        return Err(format!("store failure cost the PubMed title: {answer}"));
    }
    Ok(())
}
