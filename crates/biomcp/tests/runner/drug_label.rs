//! Feature drug-label: captured identity subsets with explicitly synthetic label prose.
//! Whole native label bodies remain outside Git in the reviewed source evidence.
use super::{configuration::invoke, launch::Environment, network_stub::Stub};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};
type Check = Result<(), String>;
mod dailymed;
mod dailymed_spl;
mod holder;
mod names;
mod product_section;
mod published;
mod untagged;

pub(super) fn trials() -> Vec<Trial> {
    // The peer checks literal source label requests and counts reads after retaining all native heading pages.
    let mut trials = vec![
        transcript_trial(crate::runner::required_contract::LABEL_HEADINGS.0, || {
            headings().map_err(Into::into)
        }),
        transcript_trial("drug-label/bare-label-lists-headings", || {
            bare_label().map_err(Into::into)
        }),
        transcript_trial("drug-label/published-sections", || {
            published::sections().map_err(Into::into)
        }),
        transcript_trial("drug-label/biologic-suffix-fallback", || {
            biologic_suffix_fallback().map_err(Into::into)
        }),
    ];
    trials.extend(dailymed_spl::trials());
    trials.extend(names::trials());
    trials.extend(holder::trials());
    trials.extend(product_section::trials());
    trials.extend(untagged::trials());
    trials
}
fn bare_label() -> Check {
    let id = identity(4)?;
    let (env, _stub) = get_setup(&id, record(&id))?;
    let mut args = get_args(&id)?;
    args.push("label".into());
    let cli = invoke(&env, args.clone(), 0)?;
    let mcp = super::mcp::call_with_globals(&env, &args, false, &[])?;
    for value in [&cli, &mcp] {
        let body = value.pointer("/result").unwrap_or(value);
        let listed = body
            .pointer("/sections")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("no sections: {value}"))?;
        if !listed.contains(&json!("boxed_warning"))
            || !listed.contains(&json!("indications_and_usage"))
        {
            return Err(format!("section names missing: {value}"));
        }
        let hint = body
            .pointer("/hint")
            .and_then(Value::as_str)
            .ok_or("no hint")?;
        if !hint.contains("label_section") || !hint.contains("--label-section") {
            return Err(format!("hint lacks the option: {hint}"));
        }
    }
    env.config(&json!({"mcp_tool_mode":"typed"}))
        .map_err(|e| e.to_string())?;
    // The typed drug tool: a source with no label names the label source.
    let typed = super::mcp::exchange_with_globals(
        &env,
        &[super::mcp::request(
            json!(1),
            "tools/call",
            json!({"name":"drug","arguments":{"action":"get","get":{
                "input":field(&id,"set_id"),"source":"mychem",
                "section":["label"],"label_section":"effective_time"}}}),
        )],
        &[],
    )?;
    let refused = typed
        .first()
        .and_then(|r| r.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("no typed reply: {typed:?}"))?;
    let message = refused.pointer("/error/message").and_then(Value::as_str);
    let listed = refused
        .pointer("/error/valid_values")
        .and_then(Value::as_array);
    let named = message.is_some_and(|m| m.contains("--label-section"))
        || refused.pointer("/error/option").and_then(Value::as_str) == Some("source");
    if !named || !listed.is_some_and(|l| l.contains(&json!("openfda-label"))) {
        return Err(format!("typed refusal unclear for mychem: {refused}"));
    }
    Ok(())
}
fn identity(n: usize) -> Result<Value, String> {
    let rows: Vec<Value> = serde_json::from_str(&crate::runner::launch::fixture_text(
        "fixtures/drug/openfda/identities.json",
    )?)
    .map_err(|e| e.to_string())?;
    rows.get(n).cloned().ok_or("identity index".into())
}
fn record(identity: &Value) -> Value {
    json!(
        {"id":field(identity,"id"),"set_id":field(identity,"set_id"),"version":field(identity,"version"),"effective_time":field(identity,
        "effective_time"),"openfda":{"brand_name":[field(identity,"brand")],"spl_set_id":[field(identity,"set_id")]},
        "boxed_warning":["Synthetic warning fixture."],"dosage_and_administration":[" Synthetic dose fixture.\n"],
        "drug_interactions":["Synthetic interaction fixture."],"indications_and_usage":["Synthetic indication fixture."],
        "warnings_and_cautions":["Synthetic caution fixture."]}
    )
}
fn setup(body: Value, selector: String, status: u16) -> Result<(Environment, Stub), String> {
    setup_raw(body.to_string(), selector, status)
}
fn setup_raw(body: String, selector: String, status: u16) -> Result<(Environment, Stub), String> {
    let expected = format!(
        "GET /drug/label.json?search={selector}&limit=1&sort=effective_time%3Adesc HTTP/1.1"
    );
    let stub = Stub::with_headers(
        &[dailymed::OPENFDA, dailymed::HOST],
        |_| "application/json",
        move |request| {
            if let Some(reply) = dailymed::reply(request) {
                return reply;
            }
            if request.lines().next() != Some(expected.as_str()) {
                return Err(format!("unexpected request: {request}"));
            }
            Ok(body.clone())
        },
        |_, bytes| bytes,
        move |request| {
            if dailymed::set(request).is_some() {
                200
            } else {
                status
            }
        },
        |_| String::new(),
    )?;
    environment(stub)
}
pub(super) fn environment(stub: Stub) -> Result<(Environment, Stub), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cert = env.root().join("ca.pem");
    stub.retain(env.shared_root());
    std::fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"ca_bundle":cert,"proxy":format!("http://{}",stub.address)}))
        .map_err(|e| e.to_string())?;
    Ok((env, stub))
}
fn page(record: Value) -> Value {
    json!({"meta":{"results":{"skip":0,"limit":1,"total":1}},"results":[record]})
}
fn get_args(identity: &Value) -> Result<Vec<String>, String> {
    Ok(vec![
        "get".into(),
        "drug".into(),
        field(identity, "set_id").as_str().ok_or("set")?.into(),
        "--source".into(),
        "openfda-label".into(),
    ])
}
fn get_setup(identity: &Value, record: Value) -> Result<(Environment, Stub), String> {
    setup(
        page(record),
        format!(
            "openfda.spl_set_id%3A%22{}%22",
            field(identity, "set_id").as_str().ok_or("set")?
        ),
        200,
    )
}
fn both(env: &Environment, args: Vec<String>, exit: i32) -> Result<Value, String> {
    let value = invoke(env, args.clone(), exit)?;
    super::schema::Registry::embedded()?.validate(&value, &args, true)?;
    let mcp = super::mcp::call_with_globals(env, &args, exit >= 2, &[])?;
    if value != mcp {
        return Err("CLI and MCP differ".into());
    }
    measure(&value)?;
    Ok(value)
}
fn measure(value: &Value) -> Check {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?.len();
    let comparable = super::source_terms::size(value, "")?;
    // Peak retained replay is 26,146 comparable bytes at the 28 KiB default label budget
    // (ticket 0884); allow 15% growth. The full allocation is the 32 KiB ruled ceiling plus 2 KiB.
    let limit = crate::runner::output_limit("label-comparable")?;
    if comparable > limit {
        return Err(format!(
            "label exceeds measured comparable budget {comparable}/{limit}"
        ));
    }
    let limit = crate::runner::output_limit("label-full")?;
    if bytes > limit {
        return Err(format!("label exceeds full allocation {bytes}/{limit}"));
    }
    use std::io::Write;
    writeln!(
        std::io::stdout(),
        "drug-label: full {bytes} bytes/{} tokens, comparable {comparable} bytes/{} tokens",
        bytes.div_ceil(4),
        comparable.div_ceil(4)
    )
    .map_err(|e| e.to_string())
}

fn headings() -> Check {
    let id = identity(4)?;
    let record = record(&id);
    let (env, stub) = get_setup(&id, record.clone())?;
    for (index, heading) in [
        "boxed_warning",
        "dosage_and_administration",
        "drug_interactions",
        "indications_and_usage",
        "warnings_and_cautions",
    ]
    .into_iter()
    .enumerate()
    {
        let mut args = get_args(&id)?;
        args.extend(["label".into(), "--label-section".into(), heading.into()]);
        let value = both(&env, args, 0)?;
        let measured = [1208, 1232, 1220, 1227, 1224]
            .get(index)
            .copied()
            .ok_or("heading budget")?;
        budget(&value, measured)?;
        if field(&value, "schema") != "biomcp.drug-label/9"
            || value.pointer("/result/label/data/text") != record.pointer(&format!("/{heading}/0"))
            || value.pointer("/result/label/data/retrieved").is_none()
        {
            return Err(format!("native heading or text changed: {heading}"));
        }
    }
    if dailymed::openfda_reads(stub)? != 1 {
        return Err("cached field selections fetched the label again".into());
    }
    Ok(())
}

const TRODELVY_SET: &str = "11111111-1111-4111-8111-111111111111";
const BLENREP_SET: &str = "22222222-2222-4222-8222-222222222222";
const OPENFDA_NOT_FOUND: &str = r#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;

fn biologic_label_json(
    id: &str,
    set_id: &str,
    brand: &str,
    generic: &str,
    app: &str,
    version: &str,
) -> Value {
    json!({
        "id": id,
        "set_id": set_id,
        "version": version,
        "effective_time": "20260401",
        "openfda": {
            "brand_name": [brand],
            "generic_name": [generic],
            "spl_set_id": [set_id],
            "application_number": [app]
        },
        "boxed_warning": ["Synthetic warning fixture."],
        "indications_and_usage": ["Synthetic indication fixture."]
    })
}

fn biologic_dailymed_json(set_id: &str, title: &str, version: u64) -> String {
    json!({
        "data": [{
            "spl_version": version,
            "published_date": "Apr 01, 2026",
            "title": title,
            "setid": set_id
        }],
        "metadata": {
            "total_elements": 1,
            "current_page": 1
        }
    })
    .to_string()
}

fn biologic_stub_status(request: &str) -> u16 {
    let line = request
        .lines()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if line.contains("/dailymed/") {
        return 200;
    }
    if line.contains("/drug/drugsfda.json") || line.contains("hziy") || line.contains("blmf") {
        return 404;
    }
    if line.contains("sacituzumab")
        || line.contains(TRODELVY_SET)
        || line.contains("belantamab")
        || line.contains(BLENREP_SET)
    {
        return 200;
    }
    404
}

fn biologic_stub_body(
    request: &str,
    trodelvy: &Value,
    blenrep: &Value,
    trodelvy_dm: &str,
    blenrep_dm: &str,
) -> Result<String, String> {
    let line = request
        .lines()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if line.contains("/dailymed/") {
        if line.contains(TRODELVY_SET) {
            return Ok(trodelvy_dm.to_owned());
        }
        if line.contains(BLENREP_SET) {
            return Ok(blenrep_dm.to_owned());
        }
        return Ok(r#"{"data":[],"metadata":{"total_elements":0,"current_page":1}}"#.to_owned());
    }
    if line.contains("/drug/drugsfda.json") || line.contains("hziy") || line.contains("blmf") {
        return Ok(OPENFDA_NOT_FOUND.to_owned());
    }
    let limit = line
        .split("limit=")
        .nth(1)
        .and_then(|rest| rest.split(['&', ' ']).next())
        .and_then(|num| num.parse::<u32>().ok())
        .unwrap_or(1);
    let record = if line.contains("sacituzumab") || line.contains(TRODELVY_SET) {
        Some(trodelvy)
    } else if line.contains("belantamab") || line.contains(BLENREP_SET) {
        Some(blenrep)
    } else {
        None
    };
    Ok(match record {
        Some(record) => {
            json!({"meta":{"results":{"skip":0,"limit":limit,"total":1}},"results":[record]})
                .to_string()
        }
        None => OPENFDA_NOT_FOUND.to_owned(),
    })
}

pub(super) fn biologic_suffix_stub() -> Result<Stub, String> {
    let trodelvy = biologic_label_json(
        "11111111-1111-4111-8111-111111111112",
        TRODELVY_SET,
        "TRODELVY",
        "SACITUZUMAB GOVITECAN",
        "BLA761115",
        "12",
    );
    let blenrep = biologic_label_json(
        "22222222-2222-4222-8222-222222222223",
        BLENREP_SET,
        "BLENREP",
        "BELANTAMAB MAFODOTIN",
        "BLA761158",
        "8",
    );
    let trodelvy_dm = biologic_dailymed_json(
        TRODELVY_SET,
        "TRODELVY (SACITUZUMAB GOVITECAN) INJECTION",
        12,
    );
    let blenrep_dm =
        biologic_dailymed_json(BLENREP_SET, "BLENREP (BELANTAMAB MAFODOTIN) INJECTION", 8);
    Stub::with_headers(
        &[dailymed::OPENFDA, dailymed::HOST],
        |_| "application/json",
        move |request| biologic_stub_body(request, &trodelvy, &blenrep, &trodelvy_dm, &blenrep_dm),
        |_, bytes| bytes,
        biologic_stub_status,
        |_| String::new(),
    )
}

fn check_biologic_cli(env: &Environment, asked: &str, base: &str, expected_brand: &str) -> Check {
    let args = vec![
        "get".into(),
        "drug".into(),
        asked.into(),
        "label".into(),
        "--source".into(),
        "openfda-label".into(),
    ];
    let cli = invoke(env, args, 0)?;
    if cli.pointer("/status").and_then(Value::as_str) != Some("complete") {
        return Err(format!("{asked}: expected complete CLI reply, got {cli}"));
    }
    if cli.pointer("/result/identity/name").and_then(Value::as_str) != Some(expected_brand) {
        return Err(format!(
            "{asked}: expected brand {expected_brand}, got {cli}"
        ));
    }
    if cli
        .pointer("/result/identity/name_resolution/input")
        .and_then(Value::as_str)
        != Some(asked)
    {
        return Err(format!(
            "{asked}: name_resolution.input did not preserve typed input: {cli}"
        ));
    }
    let notices = cli
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{asked}: missing source notices: {cli}"))?;
    let noted = notices.iter().any(|notice| {
        notice
            .get("message")
            .and_then(Value::as_str)
            .is_some_and(|m| m.contains("biologic suffix") && m.contains(base))
    });
    if !noted {
        return Err(format!(
            "{asked}: missing biologic suffix fallback notice: {cli}"
        ));
    }
    Ok(())
}

fn check_biologic_mcp(env: &Environment, asked: &str, expected_brand: &str) -> Check {
    let typed = super::mcp::exchange_with_globals(
        env,
        &[super::mcp::request(
            json!(1),
            "tools/call",
            json!({
                "name": "drug",
                "arguments": {
                    "action": "get",
                    "get": {
                        "id": asked,
                        "section": ["label"],
                        "source": "openfda-label"
                    }
                }
            }),
        )],
        &[],
    )?;
    let content = typed
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing typed MCP reply: {typed:?}"))?;
    if content.pointer("/status").and_then(Value::as_str) != Some("complete")
        || content
            .pointer("/result/identity/name")
            .and_then(Value::as_str)
            != Some(expected_brand)
        || content
            .pointer("/result/identity/name_resolution/input")
            .and_then(Value::as_str)
            != Some(asked)
    {
        return Err(format!(
            "typed MCP biologic suffix fallback failed: {content}"
        ));
    }
    Ok(())
}

fn biologic_suffix_fallback() -> Check {
    let (env, stub) = environment(biologic_suffix_stub()?)?;
    let cert = env.root().join("ca.pem");
    env.config(&json!({
        "ca_bundle": cert,
        "proxy": format!("http://{}", stub.address),
        "mcp_tool_mode": "typed"
    }))
    .map_err(|e| e.to_string())?;
    check_biologic_cli(
        &env,
        "sacituzumab govitecan-hziy",
        "sacituzumab govitecan",
        "TRODELVY",
    )?;
    check_biologic_cli(
        &env,
        "belantamab mafodotin-blmf",
        "belantamab mafodotin",
        "BLENREP",
    )?;
    check_biologic_mcp(&env, "sacituzumab govitecan-hziy", "TRODELVY")?;
    let non_biologic = invoke(
        &env,
        vec![
            "get".into(),
            "drug".into(),
            "sacituzumab govitecan-HZIY".into(),
            "label".into(),
            "--source".into(),
            "openfda-label".into(),
            "--disable-sources".into(),
            "drugsfda,mychem,chembl".into(),
        ],
        1,
    )?;
    if non_biologic.pointer("/status").and_then(Value::as_str) != Some("absent") {
        return Err(format!(
            "uppercase suffix unexpectedly triggered biologic suffix stripping: {non_biologic}"
        ));
    }
    Ok(())
}

fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).unwrap_or(&Value::Null)
}

fn budget(value: &Value, measured: usize) -> Check {
    let actual = super::source_terms::size(value, "")?;
    let bound = (measured * 115).div_ceil(100);
    if actual > bound {
        return Err(format!(
            "label case exceeds measured comparable budget {actual}/{bound}"
        ));
    }
    Ok(())
}
