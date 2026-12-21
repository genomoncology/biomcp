//! Source status agrees with reasons in single and typed MCP replies.
use super::{launch::Environment, mcp, network_stub::Stub};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        super::transcript::trial("diagnostic-cdx/source-status", || {
            diagnostic().map_err(Into::into)
        }),
        super::transcript::trial("variant-hotspots/source-status", || {
            hotspots().map_err(Into::into)
        }),
        super::transcript::trial(
            "mcp-parity/status-words-rejects-contradictory-envelopes",
            || contradictions().map_err(Into::into),
        ),
        super::transcript::trial("source-controls/status-words-health-probes", || {
            health_status_examples().map_err(Into::into)
        }),
        super::transcript::trial("source-controls/status-words-command-evidence", || {
            command_status_examples().map_err(Into::into)
        }),
    ]
}

fn health_status_examples() -> Result<(), String> {
    use biomcp_adapters::registry::outcome;
    use biomcp_types::{Health, Reason, ResponseBody, Source, SourceStatus};

    let failed = outcome(
        Source::ClinGen,
        SourceStatus::Failed(Some(Reason::Unavailable)),
    );
    let health = json!({"schema":Health::SCHEMA,"status":"complete","query":{},"sources":[],
        "result":{"sources":[{"source":"clingen","use":failed.usage,"state":"failed",
            "reason":"unavailable","disabled":false,"terms":"ClinGen","terms_url":"https://clinicalgenome.org/docs/terms-of-use/"}]}});
    let mut failed_request = health.clone();
    replace(&mut failed_request, "/sources", json!([failed]))?;
    check_status_examples(&[
        (
            "completed report describing a failed health probe",
            health,
            false,
        ),
        (
            "completed report with failed operation provenance",
            failed_request,
            true,
        ),
    ])
}

fn command_status_examples() -> Result<(), String> {
    use biomcp_adapters::registry::outcome;
    use biomcp_types::{
        ArticlePage, DrugCard, ProteinFeatures, Reason, ResponseBody, Source, SourceStatus,
    };

    let mut covered = outcome(Source::Mychem, SourceStatus::Ok);
    covered.count = Some(1000);
    covered.retrieved_count = Some(250);
    covered.guide("Lookup completed with a count.");
    let bounded = json!({"schema":DrugCard::SCHEMA,"status":"failed",
        "query":{"input":"Buried therapy","source":"mychem"},"sources":[covered]});
    let mut finished = bounded.clone();
    replace(&mut finished, "/sources/0/retrieved_count", json!(1000))?;

    let position = json!({"schema":ProteinFeatures::SCHEMA,"status":"failed",
        "query":{"accession":"P00533","position":31},"sources":[outcome(Source::UniProt,SourceStatus::Ok)],
        "problems":[{"source":"uniprot","record":"P00533","field":"position","code":"value.unknown"}]});
    let mut other_accession = position.clone();
    replace(&mut other_accession, "/problems/0/record", json!("P04637"))?;

    let excluded = json!({"schema":ArticlePage::SCHEMA,"status":"complete",
        "query":{"source":["pubmed","europepmc"]},"sources":[outcome(Source::PubMed,SourceStatus::Ok),
            outcome(Source::EuropePmc,SourceStatus::Skipped(Some(Reason::Disabled)))]});
    let mut unexplained = excluded.clone();
    replace(&mut unexplained, "/sources/1/reason", Value::Null)?;
    check_status_examples(&[
        ("capped name read with measured coverage", bounded, false),
        (
            "a notice cannot explain failure after a full name read",
            finished,
            true,
        ),
        ("the position refusal names this accession", position, false),
        (
            "another accession's problem cannot explain failure",
            other_accession,
            true,
        ),
        ("article search excludes a disabled source", excluded, false),
        (
            "article search skips a selected source without a reason",
            unexplained,
            true,
        ),
    ])
}

fn contradictions() -> Result<(), String> {
    use biomcp_adapters::registry::outcome;
    use biomcp_types::{
        DrugEssentialMedicines, GeneCards, Reason, ResponseBody, Source, SourceStatus,
        VariantAssertions,
    };
    // The WHO eEML lookup, ClinVar identity and ClinGen part failures from F11, F18 and F6.
    let lookup = json!({"schema":DrugEssentialMedicines::SCHEMA, "status":"failed",
        "query":{"input":"lopinavir/ritonavir","source":"who-eml"},
        "sources":[outcome(Source::WhoEml, SourceStatus::Ok),
                   outcome(Source::Mychem, SourceStatus::Failed(Some(Reason::Rejected)))]});
    let clinvar = json!({"schema":VariantAssertions::SCHEMA, "status":"complete",
        "query":{"id":"rs113488022","source":"clinvar"},
        "sources":[outcome(Source::ClinVar, SourceStatus::Ok)]});
    let skipped = json!({"schema":GeneCards::SCHEMA, "status":"complete",
        "query":{"input":["FGF23"],"section":["clingen"]},
        "sources":[outcome(Source::Hgnc, SourceStatus::Ok),
                   outcome(Source::ClinGen, SourceStatus::Skipped(Some(Reason::Disabled)))]});
    let nested_at = "/result/items/0/sections/clingen/data/actionability/adult/status";
    let nested = json!({"schema":GeneCards::SCHEMA, "status":"partial",
    "query":{"input":["FGF23"],"section":["clingen"]},
    "sources":[outcome(Source::ClinGen, SourceStatus::Ok)],
    "incomplete":[{"at":nested_at,"source":"clingen","reason":"unavailable"}],
    "result":{"items":[{"input":"FGF23","status":"partial","sections":{"clingen":{
        "state":"data","data":{"actionability":{"adult":{
            "status":outcome(Source::ClinGen, SourceStatus::Failed(Some(Reason::Unavailable)))
        }}}
    }}}]}});

    let mut false_absence = lookup.clone();
    replace(&mut false_absence, "/status", json!("absent"))?;
    let mut confirmed_miss = false_absence.clone();
    replace(&mut confirmed_miss, "/sources/1/reason", json!("not-found"))?;
    let mut false_failure = clinvar.clone();
    replace(&mut false_failure, "/status", json!("failed"))?;
    let mut optional_skip = skipped.clone();
    replace(&mut optional_skip, "/query/section", json!([]))?;
    let mut hidden_failure = nested.clone();
    replace(&mut hidden_failure, "/status", json!("complete"))?;
    replace(
        &mut hidden_failure,
        "/result/items/0/status",
        json!("complete"),
    )?;
    replace(&mut hidden_failure, "/incomplete", json!([]))?;
    let mut failed_input = hidden_failure.clone();
    replace(
        &mut failed_input,
        "/result",
        json!({"items":[{"input":"FGF23","status":"failed"}]}),
    )?;
    let (failed_pdf, unexplained_pdf) = pdf_status_examples()?;
    let (hidden_part, mixed_sections) = drug_part_examples()?;

    check_status_examples(&[
        ("absent with an unread lookup", false_absence, true),
        ("failed with a current answer", false_failure, true),
        ("failed PDF save without a reason", unexplained_pdf, true),
        ("complete with a requested skipped source", skipped, true),
        ("complete with a failed ClinGen part", hidden_failure, true),
        ("complete with a failed batch input", failed_input, true),
        ("complete with a failed named drug part", hidden_part, true),
        ("failed with a rejected lookup", lookup, false),
        (
            "absent with a definitive publisher miss",
            confirmed_miss,
            false,
        ),
        ("complete with a current answer", clinvar, false),
        ("failed PDF save with a specific reason", failed_pdf, false),
        (
            "complete with an optional source skipped",
            optional_skip,
            false,
        ),
        ("partial with a named failed ClinGen part", nested, false),
        (
            "partial with a named failed drug part",
            mixed_sections,
            false,
        ),
    ])
}

fn drug_part_examples() -> Result<(Value, Value), String> {
    use biomcp_types::{DrugSections, ResponseBody};

    // Named sections omit `input` in each part, which is present only for label ID batches.
    let mixed = json!({"schema":DrugSections::SCHEMA, "status":"partial",
    "query":{"input":"imatinib","section":["label","targets"]},
    "incomplete":[{"at":"/result/parts/0/reply","source":"openfda-label","reason":"unavailable"}],
    "result":{"parts":[
        {"section":"label","reply":{"status":"failed","local_error":"database"}},
        {"section":"targets","reply":{"status":"complete","result":{
            "targets":{"state":"empty","source":"chembl"}
        }}}
    ]}});
    let mut hidden = mixed.clone();
    replace(&mut hidden, "/status", json!("complete"))?;
    replace(&mut hidden, "/incomplete", json!([]))?;
    Ok((hidden, mixed))
}

fn pdf_status_examples() -> Result<(Value, Value), String> {
    use biomcp_adapters::registry::outcome;
    use biomcp_types::{ArticlePdfResult, Reason, ResponseBody, Section, Source, SourceStatus};

    let failed = json!({"schema":ArticlePdfResult::SCHEMA, "status":"failed",
        "query":{"input":"41351423","save":"not-saved.pdf"},
        "sources":[outcome(Source::SemanticScholar, SourceStatus::Ok)],
        "result":ArticlePdfResult { file: Section::unavailable(Source::SemanticScholar, Reason::NotPdf) }});
    let mut unexplained = failed.clone();
    replace(
        &mut unexplained,
        "/result/file",
        json!({"state":"unavailable","source":"semantic-scholar"}),
    )?;
    Ok((failed, unexplained))
}

fn check_status_examples(examples: &[(&str, Value, bool)]) -> Result<(), String> {
    let mut errors = Vec::new();
    for (name, reply, rejects) in examples {
        let frame = json!({"jsonrpc":"2.0","id":1,"result":{"structuredContent":reply}});
        let output = format!("{{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{{}}}}\n{frame}\n");
        let result = super::status_words::check_output(output.as_bytes());
        if result.is_err() != *rejects {
            errors.push(format!("{name}: {result:?}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn replace(reply: &mut Value, path: &str, replacement: Value) -> Result<(), String> {
    *reply
        .pointer_mut(path)
        .ok_or_else(|| format!("missing test field {path}"))? = replacement;
    Ok(())
}

fn call(
    env: &Environment,
    mode: &str,
    name: &str,
    arguments: Value,
    args: &[&str],
    globals: &[String],
) -> Result<Value, String> {
    let (name, arguments) = if mode == "single" {
        ("biomcp", json!({"args":args}))
    } else {
        (name, arguments)
    };
    let replies = mcp::exchange_with_globals(
        env,
        &[mcp::request(
            json!(1),
            "tools/call",
            crate::runner::protocol::typed_catalog::entity(name, arguments),
        )],
        globals,
    )?;
    replies
        .first()
        .and_then(|v| v.pointer("/result/structuredContent"))
        .cloned()
        .ok_or_else(|| format!("missing structured reply: {replies:?}"))
}

fn diagnostic() -> Result<(), String> {
    let mut failures = Vec::new();
    for mode in ["single", "typed"] {
        let env = Environment::new().map_err(|e| e.to_string())?;
        env.config(&json!({"mcp_tool_mode":mode}))
            .map_err(|e| e.to_string())?;
        let replay = super::diagnostic_cdx::seed(&env)?;
        let globals = env.globals(Some(&replay), false);
        let mut sync = globals.clone();
        sync.extend(["sync".into(), "fda-cdx".into()]);
        let output = env
            .command(env!("CARGO_BIN_EXE_biomcp"), &sync)
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("companion fixture sync failed".into());
        }
        let value = call(
            &env,
            mode,
            "search_diagnostic",
            json!({"source":"fda-cdx","biomarker":"KRAS"}),
            &[
                "search",
                "diagnostic",
                "--source",
                "fda-cdx",
                "--biomarker",
                "KRAS",
            ],
            &globals,
        )?;
        let source = value.pointer("/sources/0").ok_or("source missing")?;
        if source.get("state") != Some(&json!("ok"))
            || source.get("reason").is_some()
            || value
                .pointer("/page/returned")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                == 0
            || !problem(&value, "group_table")
        {
            failures.push(format!("{mode}: {source}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn hotspots() -> Result<(), String> {
    let mut failures = Vec::new();
    for mode in ["single", "typed"] {
        let stub = Stub::for_sources(
            &["myvariant.info", "www.cancerhotspots.org"],
            |_| "application/json",
            super::variant_hotspots::body,
        )?;
        let env = Environment::new().map_err(|e| e.to_string())?;
        let ca = env.root().join("synthetic-ca.pem");
        stub.retain(env.shared_root());
        fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
        env.config(
            &json!({"mcp_tool_mode":mode,"proxy":format!("http://{}",stub.address),"ca_bundle":ca}),
        )
        .map_err(|e| e.to_string())?;
        let value = call(
            &env,
            mode,
            "get_variant",
            json!({"input":"chr7:g.140753336A>T","build":"GRCh38","section":["hotspots"]}),
            &[
                "get",
                "variant",
                "chr7:g.140753336A>T",
                "--build",
                "GRCh38",
                "hotspots",
            ],
            &[],
        )?;
        let section = value
            .pointer("/result/candidates/0/sections/hotspots")
            .ok_or_else(|| format!("hotspots missing: {value}"))?;
        if section.get("state") != Some(&json!("data")) || section.pointer("/data/reason").is_some()
        {
            failures.push(format!("{mode}: {section}"));
        }
        if section.pointer("/data/records/0/membership") != Some(&json!("candidate")) {
            return Err("candidate join disclosure lost".into());
        }
        if !problem(&value, "transcript_consequence_join") {
            return Err("candidate join problem lost".into());
        }
        stub.finish()?;
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn problem(value: &Value, field: &str) -> bool {
    value
        .get("problems")
        .and_then(Value::as_array)
        .is_some_and(|problems| {
            problems
                .iter()
                .any(|problem| problem.get("field") == Some(&json!(field)))
        })
}
