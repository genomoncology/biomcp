//! Feature adverse-event-search: synthetic literal selectors and native report navigation.
use super::{configuration::invoke, launch::Environment, network_stub::Stub};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};
type Check = Result<(), String>;
mod oversize;
mod pages;
tool_only! { mod examples; }
tool_only! {
pub(super) fn record_examples(directory: &std::path::Path) -> Check {
    examples::record(directory)
}
}
pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial(
            "adverse-event-search/faers-suspect-oversize-names-cause",
            || pages::none_fit().map_err(Into::into),
        ),
        transcript_trial(
            "adverse-event-search/faers-suspect-oversize-reads-in-pages",
            || pages::reads_in_pages().map_err(Into::into),
        ),
        transcript_trial(
            "adverse-event-search/faers-suspect-oversize-counts-past-cap",
            || pages::counted_past_cap().map_err(Into::into),
        ),
        transcript_trial(
            "adverse-event-search/faers-any-role-oversize-offers-smaller-page",
            || oversize::any_role().map_err(Into::into),
        ),
        transcript_trial(crate::runner::required_contract::FAERS_REACTION.0, || {
            selectors(
                &[
                    "--reaction",
                    "Synthetic reaction",
                    "--serious",
                    "death",
                    "--received-from",
                    "2024-01-01",
                    "--received-to",
                    "2024-12-31",
                ],
                concat!(
                    " AND patient.reaction.reactionmeddrapt:\"Synthetic reaction\"",
                    " AND seriousnessdeath:1 AND receivedate:[20240101 TO 20241231]"
                ),
            )
            .map_err(Into::into)
        }),
    ]
}

fn expression() -> &'static str {
    "(patient.drug.openfda.generic_name:\"Synthetic \\\"A\\\\B\" OR \
        patient.drug.openfda.brand_name:\"Synthetic \\\"A\\\\B\" OR \
        patient.drug.medicinalproduct:\"Synthetic \\\"A\\\\B\")"
}
/// The name as the product reported, which the search's second count asks for (1666).
const AS_REPORTED: &str = r#"patient.drug.medicinalproduct:"Synthetic \"A\\B""#;
/// The typed name alone, so the selector under test and its second count are the only requests.
fn args() -> Vec<String> {
    [
        "search",
        "adverse-event",
        "Synthetic \"A\\B",
        "--exact-term",
    ]
    .map(str::to_owned)
    .to_vec()
}
fn encoded(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn body(limit: u32, offset: u32, updated: &str) -> Value {
    let rows: Vec<_> = (0..limit)
        .map(|n| {
            json!(
                {"safetyreportid":(100+offset+n).to_string(),"safetyreportversion":"1","receivedate":"20240102","serious":"1",
                "patient":{"drug":[{"medicinalproduct":"Synthetic A"},{"medicinalproduct":"Synthetic B"}],
                "reaction":[{"reactionmeddrapt":"Synthetic term"}]}}
            )
        })
        .collect();
    json!({"meta":{"last_updated":updated,"results":{"skip":offset,"limit":limit,"total":20}},"results":rows})
}
fn setup(query: &str, limit: u32) -> Result<(Environment, Stub), String> {
    let line = |query: &str, limit: u32| {
        format!(
            "GET /drug/event.json?search={}&limit={limit}&skip=0&sort=receivedate%3Adesc HTTP/1.1",
            encoded(query)
        )
    };
    // Use the October 2026 FAERS release for these historical 2024 pages.
    // The example generator keeps its original September 2024 metadata.
    let historical = |limit, offset| body(limit, offset, "2026-10-28").to_string();
    let expected = line(query, limit);
    let count = line(&query.replace(expression(), AS_REPORTED), 1);
    let stub = Stub::for_sources(
        &["api.fda.gov"],
        |_| "application/json",
        move |request| {
            if request.lines().next() == Some(count.as_str()) {
                return Ok(historical(1, 0));
            }
            let offset = if request.lines().next() == Some(expected.as_str()) {
                0
            } else if request.lines().next() == Some(expected.replace("skip=0", "skip=5").as_str())
            {
                5
            } else {
                return Err(format!("wrong literal selector: {request}"));
            };
            Ok(historical(limit, offset))
        },
    )?;
    let env = environment(&stub)?;
    Ok((env, stub))
}
fn environment(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let ca = env.root().join("ca.pem");
    stub.retain(env.shared_root());
    std::fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"ca_bundle":ca,"proxy":format!("http://{}",stub.address)}))
        .map_err(|e| e.to_string())?;
    Ok(env)
}
fn both(env: &Environment, args: Vec<String>, exit: i32) -> Result<Value, String> {
    let cli = invoke(env, args.clone(), exit)?;
    super::schema::Registry::embedded()?.validate(&cli, &args, true)?;
    let start = args.iter().position(|s| s == "search").unwrap_or(0);
    let (globals, command) = args.split_at(start);
    let mcp = super::mcp::call_with_globals(env, command, exit >= 2, globals)?;
    if !super::reply_comparison::same_reply(&cli, &mcp)? {
        return Err("CLI/MCP report search differs".into());
    }
    measure(&cli, &args)?;
    Ok(cli)
}
fn measure(value: &Value, args: &[String]) -> Check {
    let full = serde_json::to_vec(value).map_err(|e| e.to_string())?.len();
    let mut comparable = value.clone();
    if let Some(rows) = comparable.get_mut("sources").and_then(Value::as_array_mut) {
        for row in rows {
            let row = row.as_object_mut().ok_or("source outcome")?;
            let source: biomcp_types::Source =
                serde_json::from_value(row.get("source").ok_or("source identity")?.clone())
                    .map_err(|e| e.to_string())?;
            let terms = biomcp_query::sources::terms(source).ok_or("source terms declaration")?;
            if row.get("use") != Some(&json!(terms.usage))
                || row.contains_key("terms")
                || row.contains_key("terms_url")
            {
                return Err("source metadata differs before budget deduction".into());
            }
            row.remove("use").ok_or("source use")?;
        }
    }
    let bytes = serde_json::to_vec(&comparable)
        .map_err(|e| e.to_string())?
        .len();
    // j12915 observed maxima; each full/comparable ceiling adds 15 percent.
    let caps = if value.get("error").is_some() {
        // j19028: typed argument names, 185 compact bytes plus 15 percent.
        (
            crate::runner::output_limit("faers-search-envelope-213")?,
            crate::runner::output_limit("faers-search-envelope-213")?,
        )
    } else if value.pointer("/sources/0/reason") == Some(&json!("bad-reply")) {
        // j12936: 316 full / 201 comparable bytes, plus 15 percent.
        (
            crate::runner::output_limit("faers-search-envelope-364")?,
            crate::runner::output_limit("faers-search-envelope-232")?,
        )
    } else if value.get("status") == Some(&json!("failed")) {
        (
            crate::runner::output_limit("faers-search-envelope-396")?,
            crate::runner::output_limit("faers-search-envelope-264")?,
        )
    } else if args.iter().any(|v| v == "restricted") {
        (
            crate::runner::output_limit("faers-search-envelope-2855")?,
            crate::runner::output_limit("faers-search-envelope-2723")?,
        )
    } else if args.iter().any(|v| v == "meddra") {
        (
            crate::runner::output_limit("faers-search-envelope-1889")?,
            crate::runner::output_limit("faers-search-envelope-1757")?,
        )
    } else if value.pointer("/query/limit") == Some(&json!(7)) {
        (
            crate::runner::output_limit("faers-search-envelope-2043")?,
            crate::runner::output_limit("faers-search-envelope-1911")?,
        )
    } else if value.pointer("/query/reaction").is_some() {
        (
            crate::runner::output_limit("faers-search-envelope-2832")?,
            crate::runner::output_limit("faers-search-envelope-2691")?,
        )
    } else if value.pointer("/query/received_from").is_some() {
        (
            crate::runner::output_limit("faers-search-envelope-1796")?,
            crate::runner::output_limit("faers-search-envelope-1663")?,
        )
    } else {
        (
            crate::runner::output_limit("faers-search-envelope-1791")?,
            crate::runner::output_limit("faers-search-envelope-1659")?,
        )
    };
    if full > caps.0 || bytes > caps.1 {
        return Err(format!(
            "FAERS synthetic budget exceeded: {full}/{bytes} > {caps:?}"
        ));
    }
    Ok(())
}
fn selectors(flags: &[&str], suffix: &str) -> Check {
    let expected = format!("{}{suffix}", expression());
    let (env, stub) = setup(&expected, 5)?;
    let mut words = args();
    words.extend(flags.iter().map(|v| (*v).to_owned()));
    let value = both(&env, words, 0)?;
    if value.pointer("/result/source_query") != Some(&json!(expected))
        || value.pointer("/page/total") != Some(&json!(20))
        || value.pointer("/result/items/0/serious/code") != Some(&json!("1"))
    {
        return Err(format!("synthetic selector changed: {value}"));
    }
    let page = value
        .get("next")
        .and_then(Value::as_array)
        .and_then(|v| v.iter().find(|s| s.get("kind") == Some(&json!("page"))))
        .and_then(|s| s.get("args"))
        .ok_or("filtered page action")?;
    let words: Vec<String> = serde_json::from_value(page.clone()).map_err(|e| e.to_string())?;
    let second = both(&env, words, 0)?;
    if second.pointer("/result/source_query") != Some(&json!(expected))
        || second.pointer("/query/offset") != Some(&json!(5))
    {
        return Err("next page lost native selector".into());
    }
    for (key, first) in value
        .get("query")
        .and_then(Value::as_object)
        .ok_or("query")?
    {
        if key != "offset" && second.get("query").and_then(|v| v.get(key)) != Some(first) {
            return Err(format!("page lost {key}"));
        }
    }
    // Two pages and one second count, which the next page reuses.
    if stub.finish()?.len() != 3 {
        return Err("warm filtered pages performed HTTP".into());
    }
    Ok(())
}
