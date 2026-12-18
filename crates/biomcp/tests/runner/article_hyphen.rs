//! Outside-in CLI checks for hyphenated name-plus-number article searches on PubMed and Europe PMC.
use super::{configuration::invoke, launch::Environment, network_stub::Stub};
use crate::runner::transcript::trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    vec![
        trial("article-search/hyphenated-pubmed-unmatched", || {
            pubmed_unmatched().map_err(Into::into)
        }),
        trial(
            "article-search/hyphenated-pubmed-with-drug-unmatched",
            || pubmed_with_drug_unmatched().map_err(Into::into),
        ),
        trial(
            "article-search/hyphenated-pubmed-dehyphenated-match",
            || pubmed_dehyphenated_match().map_err(Into::into),
        ),
        trial(
            "article-search/hyphenated-pubmed-working-and-quoted-unchanged",
            || pubmed_working_and_quoted().map_err(Into::into),
        ),
        trial("article-search/hyphenated-europepmc-phrase", || {
            europepmc_phrase().map_err(Into::into)
        }),
    ]
}

fn environment(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    stub.retain(env.shared_root());
    let cert = env.root().join("ca.pem");
    std::fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"ca_bundle": cert, "proxy": format!("http://{}", stub.address)}))
        .map_err(|e| e.to_string())?;
    Ok(env)
}

fn esearch_empty_tiab(phrases: &[&str]) -> String {
    json!({
        "esearchresult": {
            "count": "0",
            "retmax": "0",
            "retstart": "0",
            "idlist": [],
            "warninglist": {
                "phrasesignored": [],
                "quotedphrasesnotfound": phrases,
                "outputmessages": ["No items found."]
            }
        }
    })
    .to_string()
}

fn esearch_hits(ids: &[&str]) -> String {
    json!({
        "esearchresult": {
            "count": ids.len().to_string(),
            "retmax": "9999",
            "retstart": "0",
            "idlist": ids
        }
    })
    .to_string()
}

fn esummary(rows: &[(&str, &str)]) -> String {
    let mut result = serde_json::Map::new();
    result.insert(
        "uids".into(),
        Value::Array(rows.iter().map(|(id, _)| json!(id)).collect()),
    );
    for (id, title) in rows {
        result.insert(
            (*id).into(),
            json!({
                "uid": id,
                "title": title,
                "fulljournalname": "Synthetic Journal",
                "pubdate": "2026 Jan",
                "authors": [{"name": "Test A"}],
                "articleids": [{"idtype": "pubmed", "value": id}]
            }),
        );
    }
    json!({"result": result}).to_string()
}

fn notices_text(value: &Value) -> String {
    value
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|n| n.get("message").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn next_args(value: &Value) -> Vec<Vec<String>> {
    value
        .get("next")
        .and_then(Value::as_array)
        .map(|steps| {
            steps
                .iter()
                .filter_map(|s| s.get("args").and_then(Value::as_array))
                .map(|args| {
                    args.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default()
}

fn pubmed_unmatched() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |req| {
            if req.contains("term=SERENA-4&") {
                return Ok(esearch_hits(&["15488657"]));
            }
            if req.contains("SERENA-4%22%5BTitle%2FAbstract%5D")
                && req.contains("SERENA4%22%5BTitle%2FAbstract%5D")
            {
                return Ok(esearch_empty_tiab(&[
                    "\"SERENA-4\"[Title/Abstract]",
                    "\"SERENA4\"[Title/Abstract]",
                ]));
            }
            Err(format!("unexpected PubMed request: {req}"))
        },
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "SERENA-4",
        "--exact-term",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let _ = stub.finish()?;
    let value = result?;
    if value.pointer("/page/total") != Some(&json!(0)) {
        return Err(format!("expected 0 hits, got: {value}"));
    }
    let expected_term = "(\"SERENA-4\"[Title/Abstract] OR \"SERENA4\"[Title/Abstract])";
    if value.pointer("/sources/0/term") != Some(&json!(expected_term)) {
        return Err(format!("unexpected term: {value}"));
    }
    let notice = notices_text(&value);
    if !notice.contains("SERENA-4") || !notice.contains("SERENA4") || !notice.contains("Europe PMC")
    {
        return Err(format!("expected guidance notice, got: {value}"));
    }
    let steps = next_args(&value);
    let offers_epmc = steps
        .iter()
        .any(|s| s.iter().any(|a| a == "europepmc") && s.iter().any(|a| a == "SERENA-4"));
    let offers_strict = steps
        .iter()
        .any(|s| s.iter().any(|a| a.contains("[Title/Abstract]")));
    if !offers_epmc || offers_strict {
        return Err(format!("unexpected next steps: {steps:?}"));
    }
    Ok(())
}

fn pubmed_with_drug_unmatched() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |req| {
            if req.contains("term=SERENA-4%20camizestrant&") {
                return Ok(esearch_hits(&[]));
            }
            if req.contains("SERENA-4%22%5BTitle%2FAbstract%5D")
                && req.contains("SERENA4%22%5BTitle%2FAbstract%5D")
                && req.contains("camizestrant")
            {
                return Ok(esearch_empty_tiab(&[
                    "\"SERENA-4\"[Title/Abstract]",
                    "\"SERENA4\"[Title/Abstract]",
                ]));
            }
            Err(format!("unexpected PubMed request: {req}"))
        },
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "SERENA-4 camizestrant",
        "--exact-term",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let _ = stub.finish()?;
    let value = result?;
    if value.pointer("/page/total") != Some(&json!(0)) {
        return Err(format!("expected 0 hits, got: {value}"));
    }
    let expected_term =
        "(\"SERENA-4\"[Title/Abstract] OR \"SERENA4\"[Title/Abstract]) camizestrant";
    if value.pointer("/sources/0/term") != Some(&json!(expected_term)) {
        return Err(format!("unexpected term: {value}"));
    }
    let steps = next_args(&value);
    let offers_epmc = steps.iter().any(|s| s.iter().any(|a| a == "europepmc"));
    let offers_drop = steps.iter().any(|s| {
        s.iter().any(|a| a == "camizestrant") && !s.iter().any(|a| a.contains("SERENA-4"))
    });
    if !offers_epmc || !offers_drop {
        return Err(format!("expected europepmc and drop steps, got: {steps:?}"));
    }
    Ok(())
}

fn pubmed_dehyphenated_match() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |req| {
            if req.contains("term=ADAURA-2&") {
                return Ok(esearch_hits(&[]));
            }
            if req.contains("ADAURA-2%22%5BTitle%2FAbstract%5D")
                && req.contains("ADAURA2%22%5BTitle%2FAbstract%5D")
            {
                return Ok(esearch_hits(&["36872181"]));
            }
            if req.contains("esummary.fcgi") {
                return Ok(esummary(&[("36872181", "ADAURA2 phase 3 study design.")]));
            }
            Err(format!("unexpected PubMed request: {req}"))
        },
    )?;
    let env = environment(&stub)?;
    let args = [
        "search",
        "article",
        "ADAURA-2",
        "--exact-term",
        "--no-access-lookup",
    ]
    .map(str::to_owned)
    .to_vec();
    let result = invoke(&env, args, 0);
    let _ = stub.finish()?;
    let value = result?;
    if value.pointer("/page/total") != Some(&json!(1))
        || value.pointer("/result/items/0/key/pmid") != Some(&json!("36872181"))
    {
        return Err(format!("expected ADAURA2 hit, got: {value}"));
    }
    let notice = notices_text(&value);
    if !notice.contains("ADAURA-2") || !notice.contains("ADAURA2") {
        return Err(format!("expected searched-form disclosure, got: {value}"));
    }
    Ok(())
}

fn pubmed_working_and_quoted() -> Result<(), String> {
    let stub = Stub::for_sources(
        &["eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |req| {
            if req.contains("term=KEYNOTE-189&") {
                return Ok(esearch_hits(&["32150489", "36809080"]));
            }
            if req.contains("term=%22SERENA-4%22&") {
                return Ok(esearch_hits(&["15488657"]));
            }
            if req.contains("esummary.fcgi") {
                return Ok(esummary(&[
                    ("32150489", "KEYNOTE-189 primary results."),
                    ("36809080", "KEYNOTE-189 5-year outcomes."),
                    ("15488657", "On scrapie interference and artificial prions."),
                ]));
            }
            Err(format!("unexpected PubMed request: {req}"))
        },
    )?;
    let env = environment(&stub)?;
    let working = invoke(
        &env,
        [
            "search",
            "article",
            "KEYNOTE-189",
            "--exact-term",
            "--no-access-lookup",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    if working.pointer("/sources/0/term") != Some(&json!("KEYNOTE-189"))
        || working.pointer("/page/total") != Some(&json!(2))
        || !notices_text(&working).is_empty()
    {
        return Err(format!("working name must stay unchanged: {working}"));
    }
    let quoted = invoke(
        &env,
        [
            "search",
            "article",
            "\"SERENA-4\"",
            "--exact-term",
            "--no-access-lookup",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    let _ = stub.finish()?;
    if quoted.pointer("/sources/0/term") != Some(&json!("\"SERENA-4\""))
        || quoted.pointer("/page/total") != Some(&json!(1))
        || !notices_text(&quoted).is_empty()
    {
        return Err(format!("user-quoted text must stay exact: {quoted}"));
    }
    Ok(())
}

fn europepmc_reply(count: u64, pmid: &str, title: &str) -> String {
    json!({
        "hitCount": count,
        "resultList": {
            "result": [{
                "id": pmid,
                "source": "MED",
                "pmid": pmid,
                "title": title,
                "journalTitle": "Synthetic Journal",
                "firstPublicationDate": "2026-09-03",
                "authorString": "Test A",
                "isOpenAccess": "Y"
            }]
        }
    })
    .to_string()
}

fn europepmc_stub() -> Result<Stub, String> {
    Stub::for_sources(
        &["www.ebi.ac.uk", "eutils.ncbi.nlm.nih.gov"],
        |_| "application/json",
        |req| {
            if req.contains("query=%28%22SERENA-4%22%29&") {
                return Ok(europepmc_reply(
                    481,
                    "42755923",
                    "Oral SERDs in breast cancer.",
                ));
            }
            if req.contains("query=%28%22SERENA-4%22%29%20camizestrant&") {
                return Ok(europepmc_reply(
                    49,
                    "43188257",
                    "ESR1 mutations and camizestrant.",
                ));
            }
            if req.contains("query=%22SERENA-4%22&") {
                return Ok(europepmc_reply(
                    481,
                    "42755923",
                    "Oral SERDs in breast cancer.",
                ));
            }
            if req.contains("query=CheckMate%20067&") {
                return Ok(europepmc_reply(1265, "39520835", "CheckMate 067 outcomes."));
            }
            if req.contains("esummary.fcgi") {
                return Ok(esummary(&[
                    ("42755923", "Oral SERDs in breast cancer."),
                    ("43188257", "ESR1 mutations and camizestrant."),
                    ("39520835", "CheckMate 067 outcomes."),
                ]));
            }
            Err(format!("unexpected request: {req}"))
        },
    )
}

fn europepmc_phrase() -> Result<(), String> {
    let stub = europepmc_stub()?;
    let env = environment(&stub)?;
    let cases: &[(&[&str], &str, u64, bool)] = &[
        (
            &[
                "search",
                "article",
                "SERENA-4",
                "--source",
                "europepmc",
                "--sort",
                "date",
                "--exact-term",
                "--no-access-lookup",
            ],
            "(\"SERENA-4\")",
            481,
            true,
        ),
        (
            &[
                "search",
                "article",
                "SERENA-4 camizestrant",
                "--source",
                "europepmc",
                "--exact-term",
                "--no-access-lookup",
            ],
            "(\"SERENA-4\") camizestrant",
            49,
            true,
        ),
        (
            &[
                "search",
                "article",
                "\"SERENA-4\"",
                "--source",
                "europepmc",
                "--exact-term",
                "--no-access-lookup",
            ],
            "\"SERENA-4\"",
            481,
            false,
        ),
        (
            &[
                "search",
                "article",
                "CheckMate 067",
                "--source",
                "europepmc",
                "--exact-term",
                "--no-access-lookup",
            ],
            "CheckMate 067",
            1265,
            false,
        ),
    ];
    for &(args, expected_term, expected_total, expect_notice) in cases {
        let value = invoke(&env, args.iter().map(|s| (*s).to_owned()).collect(), 0)?;
        if value.pointer("/sources/0/term") != Some(&json!(expected_term))
            || value.pointer("/page/total") != Some(&json!(expected_total))
        {
            return Err(format!(
                "unexpected Europe PMC reply for {expected_term}: {value}"
            ));
        }
        let has_notice = notices_text(&value).contains("splits unquoted hyphenated names");
        if has_notice != expect_notice {
            return Err(format!(
                "unexpected notice state ({has_notice} != {expect_notice}) for {expected_term}: {value}"
            ));
        }
    }
    let _ = stub.finish()?;
    Ok(())
}
