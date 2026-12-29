//! Synthetic native replies exercise provider syntax through the installed executable.
use super::{
    configuration::invoke,
    launch::Environment,
    network_stub::{self, Stub},
};
use crate::runner::transcript::trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = ["pubtator", "semantic-scholar", "litsense"]
        .into_iter()
        .map(|source| {
            trial(
                format!("article-search/native-{source}-gene-query"),
                move || article(source).map_err(Into::into),
            )
        })
        .collect::<Vec<_>>();
    trials.push(trial("article-search/litsense-empty-overlap-404", || {
        litsense_404(true).map_err(Into::into)
    }));
    trials.push(trial("article-search/litsense-generic-404-fails", || {
        litsense_404(false).map_err(Into::into)
    }));
    trials.push(trial(
        "article-search/litsense-pubmed-hydration-failure-preserves-hits",
        || litsense_hydration_failure().map_err(Into::into),
    ));
    trials.push(trial("article-search/boolean-query-skips-mychem", || {
        boolean_query_skips_mychem().map_err(Into::into)
    }));
    trials.push(trial(
        "article-search/strict-pubmed-boolean-disambiguate",
        || strict_pubmed_boolean_disambiguate().map_err(Into::into),
    ));
    trials.push(trial(
        "drug-native-sources/opentargets-native-mapped-boundaries",
        || opentargets().map_err(Into::into),
    ));
    trials
}
fn environment(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    stub.retain(env.shared_root());
    let cert = env.root().join("ca.pem");
    std::fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"ca_bundle":cert,"proxy":format!("http://{}",stub.address)}))
        .map_err(|e| e.to_string())?;
    Ok(env)
}
fn article_request(source: &str) -> &'static str {
    match source {
        "pubtator" => {
            "GET /research/pubtator3-api/search/?text=%40GENE_673%20AND%20synthetic%20words&page=1 HTTP/1.1"
        }
        "litsense" => {
            "GET /research/litsense2-api/api/sentences/?query=BRAF%20synthetic%20words&rerank=true HTTP/1.1"
        }
        _ => {
            concat!(
                "GET /graph/v1/paper/search?query=BRAF%20synthetic%20words&limit=100&fields=",
                "externalIds%2Ctitle%2Cvenue%2Cyear%2CpublicationDate%2Cauthors&year=2000-2020 HTTP/1.1"
            )
        }
    }
}
fn article(source: &'static str) -> Result<(), String> {
    let expected = article_request(source);
    let stub = Stub::for_sources(
        &[
            "storage.googleapis.com",
            "www.ncbi.nlm.nih.gov",
            "api.semanticscholar.org",
        ],
        |request| {
            if request.contains("hgnc/") {
                "text/tab-separated-values"
            } else {
                "application/json"
            }
        },
        move |request| {
            if request.contains("hgnc/") {
                return network_stub::body(request.contains("withdrawn.txt"));
            }
            if request.lines().next() != Some(expected) {
                return Err(format!("unexpected {source} query: {request}"));
            }
            Ok(match source {
                "pubtator" => {
                    r#"{"results":[],"count":0,"current":1,"total_pages":1,"page_size":100}"#
                }
                "litsense" => "[]",
                _ => r#"{"total":0,"data":[]}"#,
            }
            .into())
        },
    )?;
    let env = environment(&stub)?;
    let mut args = vec![
        "search",
        "article",
        "synthetic words",
        "--gene",
        "BRAF",
        "--source",
        source,
        "--exact-term",
    ];
    if source == "semantic-scholar" {
        args.extend(["--since", "2000", "--until", "2020"]);
    }
    let result = invoke(&env, args.into_iter().map(str::to_owned).collect(), 0);
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let value = result?;
    let term = if source == "pubtator" {
        "@GENE_673 AND synthetic words"
    } else {
        "BRAF synthetic words"
    };
    let outcome = value
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter()
                .find(|v| v.get("source") == Some(&json!(source)))
        })
        .ok_or("source outcome missing")?;
    if outcome.get("term") != Some(&json!(term))
        || value.pointer("/page/total") != Some(&json!(0))
        || value.get("status") != Some(&json!("complete"))
    {
        return Err(format!(
            "native query changed its public empty reply: {value}"
        ));
    }
    if requests
        .iter()
        .filter(|(_, request)| request.lines().next() == Some(expected))
        .count()
        != 1
    {
        return Err("provider query was not sent exactly once".into());
    }
    Ok(())
}
fn opentargets_reply(request: &str) -> Result<String, String> {
    if request.contains("drugsfda")
        || request.starts_with(
            "GET /drug/ndc.json?search=brand_name%3A%22synthetic%20words%22&limit=200 ",
        )
    {
        return Ok(
            json!({"meta":{"results":{"skip":0,"limit":10,"total":0}},"results":[]}).to_string(),
        );
    }
    if request.lines().next() != Some("POST /api/v4/graphql HTTP/1.1") {
        return Err(format!("unexpected Open Targets request: {request}"));
    }
    let body: Value = serde_json::from_str(request.split_once("\r\n\r\n").ok_or("missing body")?.1)
        .map_err(|e| e.to_string())?;
    if body.get("query") == Some(&json!("query DataVersion{meta{dataVersion{year month}}}")) {
        return Ok(json!({"data":{"meta":{"dataVersion":{"year":"26","month":"09"}}}}).to_string());
    }
    if body.get("variables") == Some(&json!({"q":"synthetic words"})) {
        if body.get("query")
            != Some(&json!(
                "query DrugSearch($q:String!){search(queryString:$q,entityNames:[\"drug\"],page:{index:0,size:10}){total hits{id name entity}}}"
            ))
        {
            return Err(format!("Open Targets search syntax changed: {body}"));
        }
        return Ok(json!({"data":{"search":{"total":1,"hits":[{"id":"CHEMBL1","name":"Synthetic drug","entity":"drug"}]}}}).to_string());
    }
    if body.get("variables") != Some(&json!({"id":"CHEMBL1"}))
        || body.get("query")
            != Some(&json!(concat!(
                "query Drug($id:String!){drug(chemblId:$id){id name indications{rows{maxClinicalStage disease{id ",
                "name}}} mechanismsOfAction{rows{mechanismOfAction actionType targets{id approvedSymbol ",
                "approvedName}}}}}"
            )))
    {
        return Err(format!("Open Targets detail syntax changed: {body}"));
    }
    Ok(json!({"data":{"drug":{
        "id":"CHEMBL1","name":"Synthetic drug",
        "indications":{"rows":[{"disease":{"id":"EFO_0001","name":"Synthetic condition"}}]},
        "mechanismsOfAction":{"rows":[{"targets":[{"id":"ENSG00000141510","approvedSymbol":"TP53"}]}]}
    }}}).to_string())
}
fn opentargets() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["api.platform.opentargets.org", "api.fda.gov"],
        |_| "application/json",
        opentargets_reply,
    )?;
    let env = environment(&stub)?;
    let search = invoke(
        &env,
        [
            "search",
            "drug",
            "synthetic words",
            "--source",
            "opentargets",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    if search.pointer("/result/items/0/id") != Some(&json!("CHEMBL1")) {
        return Err(format!(
            "Open Targets search lost native identity: {search}"
        ));
    }
    if search.pointer("/sources/0/notices/0/data_date") != Some(&json!("2026-09")) {
        return Err(format!("Open Targets search lost its data date: {search}"));
    }
    for section in [None, Some("targets"), Some("indications")] {
        let mut args = vec!["get", "drug", "CHEMBL1", "--source", "opentargets"];
        if let Some(section) = section {
            args.push(section);
        }
        let value = invoke(&env, args.into_iter().map(str::to_owned).collect(), 0)?;
        if value.get("status") != Some(&json!("complete"))
            || value.pointer("/sources/0/notices/0/data_date") != Some(&json!("2026-09"))
            || value
                .get("problems")
                .and_then(Value::as_array)
                .is_some_and(|p| !p.is_empty())
        {
            return Err(format!("Open Targets mapped boundary failed: {value}"));
        }
    }
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let reads = requests.iter().filter(|(_, r)| r.contains("/graphql"));
    if reads.count() != 3 {
        return Err("Open Targets search/detail/version cache reads changed".into());
    }
    Ok(())
}

fn litsense_404(empty_overlap: bool) -> Result<(), String> {
    let body = if empty_overlap {
        r#"{"detail":"No sentences share at least 30% of words with your query, or your sentence refers to a publication that was not yet added to our database.\nPlease try search passages."}"#
    } else {
        r#"{"detail":"Not found."}"#
    };
    let stub = Stub::for_source_status(
        "www.ncbi.nlm.nih.gov",
        "application/json",
        move |request| {
            if !request.starts_with(
                "GET /research/litsense2-api/api/sentences/?query=rare%20phrase&rerank=true HTTP/1.1",
            ) {
                return Err(format!("unexpected LitSense request: {request}"));
            }
            Ok(body.into())
        },
        |_| 404,
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "rare phrase",
        "--source",
        "litsense",
        "--exact-term",
    ]
    .map(str::to_owned)
    .to_vec();
    let expected_exit = if empty_overlap { 0 } else { 4 };
    let result = invoke(&env, args, expected_exit);
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let value = result?;
    let outcome = value
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter()
                .find(|v| v.get("source") == Some(&json!("litsense")))
        })
        .ok_or("litsense source outcome missing")?;
    if empty_overlap {
        let notices = outcome
            .get("notices")
            .and_then(Value::as_array)
            .ok_or("litsense notices missing")?;
        let has_guidance = notices.iter().any(|notice| {
            notice.get("kind") == Some(&json!("request-guidance"))
                && notice
                    .get("message")
                    .and_then(Value::as_str)
                    .is_some_and(|message| message.contains("30%"))
        });
        if value.get("status") != Some(&json!("complete"))
            || value.pointer("/page/total") != Some(&json!(0))
            || value.pointer("/result/items") != Some(&json!([]))
            || outcome.get("state") != Some(&json!("ok"))
            || outcome.get("count") != Some(&json!(0))
            || outcome.get("retrieved_count") != Some(&json!(0))
            || !has_guidance
        {
            return Err(format!(
                "LitSense empty-overlap 404 did not map cleanly to 0-hit ok + notice: {value}"
            ));
        }
    } else if value.get("status") != Some(&json!("failed"))
        || outcome.get("state") != Some(&json!("failed"))
        || outcome.get("reason") != Some(&json!("bad-reply"))
    {
        return Err(format!(
            "LitSense generic 404 did not fail as expected: {value}"
        ));
    }
    Ok(())
}

fn source_outcome<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|v| v.get("source") == Some(&json!(name))))
        .ok_or_else(|| format!("missing {name} source outcome"))
}

fn litsense_hydration_failure() -> Result<(), String> {
    let stub = Stub::with_headers(
        &["www.ncbi.nlm.nih.gov", "eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |request| {
            if request.contains("/research/litsense2-api/api/sentences/") {
                return Ok(json!([
                    {"pmid": 17611497, "section": "ABSTRACT", "text": "First synthetic LitSense sentence."},
                    {"pmid": 28944238, "section": "RESULTS", "text": "Second synthetic LitSense sentence."}
                ])
                .to_string());
            }
            if request.contains("esummary.fcgi") {
                return Ok(r#"{"error":"upstream timeout"}"#.into());
            }
            Err(format!("unexpected request: {request}"))
        },
        |_, bytes| bytes,
        |request| {
            if request.contains("esummary.fcgi") {
                503
            } else {
                200
            }
        },
        |_| String::new(),
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "rare phrase",
        "--source",
        "litsense",
        "--exact-term",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let value = result?;
    let items = value
        .pointer("/result/items")
        .and_then(Value::as_array)
        .ok_or("missing items")?;
    let pubmed = source_outcome(&value, "pubmed")?;
    let litsense = source_outcome(&value, "litsense")?;
    let has_incomplete_pubmed = value
        .get("incomplete")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("source") == Some(&json!("pubmed")))
        });
    if value.get("status") != Some(&json!("partial"))
        || items.len() != 2
        || items.first().and_then(|item| item.get("pmid")) != Some(&json!("17611497"))
        || items.get(1).and_then(|item| item.get("pmid")) != Some(&json!("28944238"))
        || items
            .first()
            .and_then(|item| item.pointer("/sentence/text"))
            != Some(&json!("First synthetic LitSense sentence."))
        || litsense.get("state") != Some(&json!("ok"))
        || pubmed.get("state") != Some(&json!("failed"))
        || !has_incomplete_pubmed
    {
        return Err(format!(
            "LitSense hits did not survive PubMed hydration failure cleanly: {value}"
        ));
    }
    Ok(())
}

fn boolean_query_skips_mychem() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov", "mychem.info"],
        |_| "application/json",
        |request| {
            if request.contains("/v1/query") || request.contains("/v1/chem") {
                return Err(format!(
                    "Boolean article query must not call mychem: {request}"
                ));
            }
            if request.contains("esearch.fcgi") {
                return Ok(
                    r#"{"header":{"type":"esearch","version":"0.3"},"esearchresult":{"count":"0","retmax":"0","retstart":"0","idlist":[],"translationset":[],"querytranslation":""}}"#
                        .into(),
                );
            }
            Err(format!("unexpected request: {request}"))
        },
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "--query",
        "(\"EGFR exon 20\" OR \"exon 20 insertion\") AND amivantamab",
        "--source",
        "pubmed",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let value = result?;
    if value.get("status") != Some(&json!("complete")) {
        return Err(format!("expected complete Boolean search: {value}"));
    }
    if requests.iter().any(|(host, _)| host == "mychem.info") {
        return Err(format!("mychem was called for Boolean query: {requests:?}"));
    }
    Ok(())
}

fn strict_pubmed_boolean_disambiguate() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov", "mychem.info"],
        |_| "application/json",
        |request| {
            if request.contains("esearch.fcgi") {
                return Ok(
                    r#"{"header":{"type":"esearch","version":"0.3"},"esearchresult":{"count":"0","retmax":"0","retstart":"0","idlist":[],"translationset":[],"querytranslation":"","warninglist":{"phrasesignored":["of"],"quotedphrasesnotfound":["\"EGFR exon 20\""]}}}"#
                        .into(),
                );
            }
            Err(format!("unexpected request: {request}"))
        },
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "--query",
        "(\"EGFR exon 20\" OR \"exon 20 insertion\") AND mechanisms of resistance",
        "--source",
        "pubmed",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let requests = stub.finish()?;
    record_requests(&requests)?;
    let value = result?;
    let next = value
        .pointer("/next/0")
        .ok_or_else(|| format!("missing disambiguate followup: {value}"))?;
    let expected = "(\"EGFR exon 20\"[Title/Abstract] OR \"exon 20 insertion\"[Title/Abstract]) AND mechanisms[Title/Abstract] AND resistance[Title/Abstract]";
    let args_json = next.get("args").and_then(Value::as_array);
    let has_expected = args_json.is_some_and(|list| list.contains(&json!(expected)));
    let serialized = next.to_string();
    if next.get("kind") != Some(&json!("disambiguate"))
        || !has_expected
        || serialized.contains("OR[Title/Abstract]")
        || serialized.contains("of[Title/Abstract]")
    {
        return Err(format!("corrupted strict_pubmed followup: {next}"));
    }
    Ok(())
}

fn record_requests(requests: &[(String, String)]) -> Result<(), String> {
    use std::io::Write;
    writeln!(
        std::io::stdout(),
        "native requests: {}",
        serde_json::to_string(requests).map_err(|e| e.to_string())?
    )
    .map_err(|e| e.to_string())
}
