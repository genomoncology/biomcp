//! Checked discovery pages retain usable rows and disclose refused identities on cache hits.
use crate::runner::{
    configuration::invoke, gwas_search, network_stub::Stub, study_catalog, transcript, variant,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> impl Iterator<Item = Trial> {
    let search = [
        transcript::trial("gwas-search/association-cache-admission", || {
            gwas().map_err(Into::into)
        }),
        transcript::trial("phenotype-identity/monarch-search-cache-admission", || {
            monarch().map_err(Into::into)
        }),
    ];
    let study = [
        ("samples", "/api/studies/synthetic_0/samples"),
        (
            "mutations",
            "/api/molecular-profiles/synthetic_mutations/mutations/fetch",
        ),
        ("structural-variants", "/api/structural-variant/fetch"),
    ];
    search
        .into_iter()
        .chain(study.into_iter().map(|(section, path)| {
            transcript::trial(format!("study-get/{section}-cache-admission"), move || {
                study_rows(section, path).map_err(Into::into)
            })
        }))
}

fn gwas() -> Result<(), String> {
    for (accepted, total, expected_requests) in [(0, 0, 1), (0, 3, 2), (2, 3, 1)] {
        check(
            "www.ebi.ac.uk",
            &["search", "gwas", "--pubmed", "17529967"],
            (accepted, total, expected_requests),
            move |request| {
                let path = request.split_whitespace().nth(1).ok_or("request path")?;
                let mut page = gwas_search::body(&format!("https://www.ebi.ac.uk{path}"), 0, total);
                let rows = page
                    .pointer_mut("/_embedded/associations")
                    .and_then(Value::as_array_mut)
                    .ok_or("association fixture")?;
                for row in rows.iter_mut().skip(accepted as usize) {
                    row["association_id"] = json!("malformed");
                }
                Ok(page)
            },
        )?;
    }
    Ok(())
}

fn monarch() -> Result<(), String> {
    for (id, accepted, total, expected_requests) in [
        ("", 0, 0, 1),
        ("HP:malformed", 0, 2, 2),
        ("HP:malformed", 1, 2, 1),
        ("MP:0000001", 1, 2, 2),
    ] {
        check(
            "api-v3.monarchinitiative.org",
            &["search", "phenotype", "seizure"],
            (accepted, total, expected_requests),
            move |_| {
                let items = (0..total)
                    .map(|index| {
                        let id = if index < accepted { "HP:0001250" } else { id };
                        json!({"id": id, "category": "biolink:PhenotypicFeature", "name": "Seizure"})
                    })
                    .collect::<Vec<_>>();
                Ok(json!({ "items": items, "limit": 5, "offset": 0, "total": total }))
            },
        )?;
    }
    Ok(())
}

fn study_rows(section: &str, path: &'static str) -> Result<(), String> {
    let stub = Stub::for_source("www.cbioportal.org", "application/json", move |request| {
        study_reply(request, path).map(|value| value.to_string())
    })?;
    let env = variant::source_environment(&stub)?;
    let replay = study_catalog::seed(&env, study_catalog::rows(), 200)?;
    let mut sync = env.globals(Some(&replay), false);
    sync.extend(["sync".into(), "cbioportal-studies".into()]);
    invoke(&env, sync, 0)?;

    let mut args = ["get", "study", "synthetic_0", section]
        .map(str::to_owned)
        .to_vec();
    if section != "samples" {
        // The stub serves cBioPortal only; the HGNC gene lookup (1427) is turned off.
        args.splice(0..0, ["--disable-sources".into(), "hgnc".into()]);
        args.extend(["--gene".into(), "BRAF".into()]);
    }
    for _ in 0..2 {
        let reply = invoke(&env, args.clone(), 0)?;
        if reply.pointer("/status") != Some(&json!("partial"))
            || reply.pointer("/page/returned") != Some(&json!(1))
            || reply.pointer("/page/total") != Some(&json!(2))
            || reply.pointer("/problems/0/field") != Some(&json!("sampleId"))
        {
            return Err(format!(
                "{section}: expected one accepted row and a refusal: {reply}"
            ));
        }
    }
    let requests = stub.finish()?;
    if requests
        .iter()
        .filter(|(_, request)| request.contains(path))
        .count()
        != 1
    {
        return Err(format!(
            "{section}: expected one request to {path}: {requests:?}"
        ));
    }
    Ok(())
}

fn study_reply(request: &str, path: &str) -> Result<Value, String> {
    if request.contains(path) {
        let profile = if path == "/api/structural-variant/fetch" {
            "synthetic_structural_variants"
        } else {
            "synthetic_mutations"
        };
        let mut row = json!({"studyId": "synthetic_0", "sampleId": "synthetic_sample",
            "molecularProfileId": profile, "entrezGeneId": 673, "site1EntrezGeneId": 673});
        let accepted = row.clone();
        *row.get_mut("sampleId").ok_or("study fixture sampleId")? = json!({"bad_shape": true});
        return Ok(json!([accepted, row]));
    }
    if request.contains("/api/genes/BRAF") {
        return Ok(json!({"entrezGeneId": 673, "hugoGeneSymbol": "BRAF"}));
    }
    if request.contains("/api/studies/synthetic_0/molecular-profiles") {
        return Ok(json!([
            {
                "studyId": "synthetic_0",
                "molecularProfileId": "synthetic_mutations",
                "molecularAlterationType": "MUTATION_EXTENDED"
            },
            {
                "studyId": "synthetic_0",
                "molecularProfileId": "synthetic_structural_variants",
                "molecularAlterationType": "STRUCTURAL_VARIANT"
            }
        ]));
    }
    if request.contains("/api/studies/synthetic_0/sample-lists") {
        return Ok(json!([{
            "studyId": "synthetic_0",
            "sampleListId": "synthetic_all",
            "category": "all_cases_in_study",
            "name": "Synthetic list",
            "description": "Synthetic list"
        }]));
    }
    Err(format!("unexpected study request {request}"))
}

fn check(
    host: &'static str,
    args: &[&str],
    (accepted, total, expected_requests): (u32, u32, usize),
    body: impl Fn(&str) -> Result<Value, String> + Send + 'static,
) -> Result<(), String> {
    let stub = Stub::for_source(host, "application/json", move |request| {
        body(request).map(|value| value.to_string())
    })?;
    let env = variant::source_environment(&stub)?;
    let status = if accepted == total {
        "complete"
    } else {
        "partial"
    };
    for _ in 0..2 {
        let result = invoke(&env, args.iter().map(|arg| (*arg).to_owned()).collect(), 0)?;
        if result.pointer("/status") != Some(&json!(status))
            || result.pointer("/page/returned") != Some(&json!(accepted))
            || result.pointer("/page/total") != Some(&json!(total))
            || (status == "partial" && result.pointer("/problems/0").is_none())
        {
            return Err(format!(
                "{host}: expected {accepted} of {total} {status}: {result}"
            ));
        }
    }
    let requests = stub.finish()?.len();
    if requests != expected_requests {
        return Err(format!(
            "{host}: {accepted} of {total} accepted, expected {expected_requests} requests, got {requests}"
        ));
    }
    Ok(())
}
