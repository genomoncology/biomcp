//! Find executable typed tools without reading the full catalog first.
use super::{Environment, reply, request};
use crate::runner::{http::Server, launch::fixtures, mcp::exchange_with_globals};
use serde_json::{Value, json};

fn compact_list() -> Result<Value, String> {
    let mut frame = request(json!("compact"), "tools/list", json!({}));
    frame
        .pointer_mut("/params/_meta")
        .and_then(Value::as_object_mut)
        .ok_or("missing request metadata")?
        .insert("biomcp/compactCatalog".into(), json!(true));
    Ok(frame)
}

fn discovery(id: &str, arguments: Value) -> Value {
    request(
        json!(id),
        "tools/call",
        json!({"name":"search_tools","arguments":arguments}),
    )
}

pub(in crate::runner) fn definition_request(id: Value, name: &str) -> Value {
    request(
        id,
        "tools/call",
        json!({"name":"search_tools","arguments":{"name":name}}),
    )
}

pub(in crate::runner) fn output_definition_request(id: Value, name: &str) -> Value {
    request(
        id,
        "tools/call",
        json!({"name":"search_tools","arguments":{"name":name,"output_schema":true}}),
    )
}

pub(in crate::runner) fn definition(reply: &Value) -> Result<Value, String> {
    let result = reply.get("result").ok_or("missing discovery result")?;
    let value = match result.get("structuredContent") {
        Some(value) => value.clone(),
        None => crate::runner::mcp::one_value(result)?,
    };
    value
        .pointer("/tools/0")
        .cloned()
        .ok_or_else(|| "missing tool definition".into())
}

pub(in crate::runner) fn output_definitions(
    env: &Environment,
    tools: &[Value],
) -> Result<Vec<Value>, String> {
    let frames = tools
        .iter()
        .map(|tool| {
            let name = tool["name"].as_str().ok_or("tool name")?;
            Ok(output_definition_request(json!(name), name))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut definitions = Vec::with_capacity(frames.len());
    for batch in frames.chunks(8) {
        let replies = exchange_with_globals(env, batch, &["--offline".into()])?;
        for frame in batch {
            definitions.push(definition(reply(&replies, &frame["id"])?)?);
        }
    }
    Ok(definitions)
}

pub(super) fn check() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"mcp_tool_mode":"typed"}))
        .map_err(|e| e.to_string())?;
    let frames = [
        compact_list()?,
        discovery("search", json!({"query":"trials near a city"})),
        discovery(
            "withdrawn",
            json!({"query":"withdrawn accelerated approval"}),
        ),
        discovery(
            "fda_withdrawn",
            json!({"query":"FDA withdrawn cancer accelerated approvals list"}),
        ),
        discovery("fda_510k", json!({"query":"fda-510k"})),
        discovery("side_effects", json!({"query":"drug side effects"})),
        definition_request(json!("definition"), "trial"),
        output_definition_request(json!("output_definition"), "trial"),
        definition_request(json!("drug_definition"), "drug"),
        discovery("drug_false", json!({"name":"drug","output_schema":false})),
        discovery("unknown", json!({"name":"unknown"})),
        definition_request(json!("fetch"), "fetch"),
        output_definition_request(json!("help_output"), "help"),
        request(json!("full"), "tools/list", json!({})),
        discovery("miss", json!({"query":"qqzzxx"})),
        request(
            json!("trial"),
            "tools/call",
            json!({
                "name":"trial","arguments":{"action":"search","search":{"condition":"melanoma"}}
            }),
        ),
    ];
    let replay = fixtures().join("replies/trial/condition");
    let replies = exchange_with_globals(&env, &frames, &env.globals(Some(&replay), false))?;
    let get = |id: &str| reply(&replies, &json!(id));
    check_compact_list(get("compact")?)?;
    check_search_matches(&replies)?;
    let expected = full_tool(get("full")?, "trial")?;
    check_definitions(&replies, expected)?;
    if get("miss")?.pointer("/result/structuredContent/tools") != Some(&json!([])) {
        return Err("no-match discovery must return an empty tools array".into());
    }
    if get("trial")?
        .pointer("/result/structuredContent/status")
        .and_then(Value::as_str)
        != Some("complete")
    {
        return Err("discovered trial tool did not complete its recorded search".into());
    }
    reply_schema_route(&env, expected, get("trial")?)?;
    single_list(&env)
}

fn check_compact_list(compact_reply: &Value) -> Result<(), String> {
    let compact = compact_reply
        .pointer("/result/tools")
        .ok_or("compact tools")?;
    if compact.as_array().map(Vec::len) != Some(2)
        || compact.pointer("/0/name").and_then(Value::as_str) != Some("search_tools")
        || compact.to_string().len() >= 1_500
    {
        return Err(format!(
            "expected a small discovery catalog; got {} bytes",
            compact.to_string().len()
        ));
    }
    let input_schema = compact
        .pointer("/0/inputSchema")
        .ok_or("missing search_tools inputSchema")?;
    if input_schema.get("type") != Some(&json!("object"))
        || input_schema.get("oneOf").is_some()
        || input_schema.get("anyOf").is_some()
        || input_schema.get("not").is_some()
        || input_schema.get("required").is_some()
    {
        return Err(format!(
            "search_tools inputSchema must be a plain object schema without oneOf/not: {input_schema}"
        ));
    }
    for property in ["query", "name", "output_schema"] {
        let desc = input_schema
            .pointer(&format!("/properties/{property}/description"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if desc.trim().is_empty() {
            return Err(format!(
                "search_tools property {property} must have a description: {input_schema}"
            ));
        }
    }
    let tool_desc = compact
        .pointer("/0/description")
        .and_then(Value::as_str)
        .ok_or("missing search_tools description")?;
    if tool_desc.contains("output_schema") {
        return Err(format!(
            "search_tools top-level description must not invite output_schema: {tool_desc}"
        ));
    }
    let output_desc = compact
        .pointer("/0/inputSchema/properties/output_schema/description")
        .and_then(Value::as_str)
        .ok_or("missing output_schema description")?;
    if !output_desc.contains("Omit for normal use") {
        return Err(format!(
            "output_schema description must tell models to omit it for normal use: {output_desc}"
        ));
    }
    Ok(())
}

pub(super) fn instructions() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}});
    for catalog in ["full", "compact"] {
        env.config(&json!({"mcp_tool_mode":"typed","mcp_catalog":catalog}))
            .map_err(|e| e.to_string())?;
        let replies =
            exchange_with_globals(&env, std::slice::from_ref(&init), &["--offline".into()])?;
        let text = reply(&replies, &json!(1))?
            .pointer("/result/instructions")
            .and_then(Value::as_str)
            .ok_or("instructions")?;
        if text.contains("skill://")
            || !text.contains(r#""command":"skill render""#)
            || !text.contains("help")
            || !text.contains("structured biomedical databases")
            || !text.contains("web URLs")
            || text.chars().count() > 4096
        {
            return Err(format!(
                "{catalog}: missing actionable guide or database scope, or over budget: {text}"
            ));
        }
        if catalog == "compact"
            && (!text.contains("call_tool")
                || !text.contains("one definition per call")
                || text.contains("names")
                || !text.contains("parallel")
                || !text.lines().any(|line| {
                    [
                        "gene",
                        "drug",
                        "trial",
                        "article",
                        "PubMed",
                        "ClinicalTrials.gov",
                    ]
                    .iter()
                    .all(|word| line.contains(word))
                }))
        {
            return Err(format!("missing compact tool and source guidance: {text}"));
        }
    }
    Ok(())
}

pub(super) fn fetch_queries() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"mcp_tool_mode":"typed","mcp_catalog":"compact"}))
        .map_err(|e| e.to_string())?;
    let cases = [
        ("fetch website", false),
        ("fetch webpage", false),
        ("fetch https://example.org", false),
        ("fetch url web", false),
        ("fetch URLs", false),
        ("fetch web pages", false),
        ("fetch an external link", false),
        ("fetch example.org/path", false),
        ("fetch", true),
        ("fetch BioMCP search result by ID", true),
    ];
    let frames = cases.map(|(query, _)| discovery(query, json!({"query":query})));
    let replies = exchange_with_globals(&env, &frames, &["--offline".into()])?;
    for (query, expected) in cases {
        let tools = reply(&replies, &json!(query))?
            .pointer("/result/structuredContent/tools")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("missing tools for {query}"))?;
        if tools.iter().any(|tool| tool["name"] == "fetch") != expected {
            return Err(format!("{query}: expected fetch={expected}, got {tools:?}"));
        }
    }
    Ok(())
}

pub(super) fn search_inputs() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"mcp_tool_mode":"typed","mcp_catalog":"compact"}))
        .map_err(|e| e.to_string())?;
    let cases = search_input_cases()?;
    let mut frames = vec![compact_list()?];
    frames.extend(
        cases
            .iter()
            .enumerate()
            .map(|(index, (args, _, _))| discovery(&index.to_string(), args.clone())),
    );
    let replies = exchange_with_globals(&env, &frames, &["--offline".into()])?;
    let schema = reply(&replies, &json!("compact"))?
        .pointer("/result/tools/0/inputSchema")
        .ok_or("search_tools inputs")?;
    if schema.get("oneOf").is_some() || schema.get("not").is_some() {
        return Err(format!("search_tools schema kept oneOf or not: {schema}"));
    }
    let validator = jsonschema::validator_for(schema).map_err(|e| e.to_string())?;
    for (index, (args, valid, schema_valid)) in cases.iter().enumerate() {
        let response = reply(&replies, &json!(index.to_string()))?;
        let runtime = if *valid {
            response
                .pointer("/result/structuredContent/tools")
                .is_some_and(Value::is_array)
        } else {
            let message = response
                .pointer("/error/message")
                .and_then(Value::as_str)
                .unwrap_or_default();
            response.pointer("/error/code") == Some(&json!(-32602))
                && message != "Invalid params"
                && (message.contains("query")
                    || message.contains("name")
                    || message.contains("output_schema"))
        };
        if validator.is_valid(args) != *schema_valid || !runtime {
            return Err(format!(
                "search_tools {args}: expected valid={valid}, schema_valid={schema_valid}, schema={}, RPC error={}",
                validator.is_valid(args),
                response["error"]
            ));
        }
    }
    check_search_input_messages(&cases, &replies)
}

fn search_input_cases() -> Result<Vec<(Value, bool, bool)>, String> {
    let mut cases = Vec::new();
    for (mut args, valid, schema_valid, accepts_output, output_schema_valid) in [
        (json!({}), false, true, false, true),
        (json!({"query":"drug"}), true, true, false, true),
        (json!({"name":"drug"}), true, true, true, true),
        (json!({"names":["drug"]}), false, false, false, false),
        (
            json!({"names":["drug","trial"]}),
            false,
            false,
            false,
            false,
        ),
        (
            json!({"query":"drug","name":"drug"}),
            false,
            true,
            false,
            true,
        ),
        (
            json!({"name":"drug","names":["drug"]}),
            false,
            false,
            false,
            false,
        ),
    ] {
        cases.push((args.clone(), valid, schema_valid));
        for flag in [false, true] {
            args.as_object_mut()
                .ok_or("search arguments")?
                .insert("output_schema".into(), json!(flag));
            cases.push((args.clone(), accepts_output, output_schema_valid));
        }
    }
    cases.extend([
        (json!({"name":["drug"]}), false, false),
        (json!({"name":" "}), false, false),
        (json!({"query":" "}), false, false),
        (json!({"name":""}), false, false),
        (json!({"name":"drug","output_schema":null}), false, false),
        (json!({"name":"drug","extra":true}), false, false),
    ]);
    for (text, valid) in [
        ("\u{0085}", true),
        ("\u{feff}", false),
        (" \t\u{feff}\n", false),
    ] {
        cases.extend([
            (json!({"query":text}), valid, valid),
            (json!({"name":text}), valid, valid),
        ]);
    }
    Ok(cases)
}

fn check_search_input_messages(
    cases: &[(Value, bool, bool)],
    replies: &[Value],
) -> Result<(), String> {
    for (index, must_contain) in [
        (0usize, &["query", "name"][..]),
        (15usize, &["query", "name", "not both"][..]),
        (4usize, &["output_schema", "name"][..]),
    ] {
        let message = reply(replies, &json!(index.to_string()))?
            .pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !must_contain.iter().all(|needle| message.contains(needle)) {
            let input = cases.get(index).map(|(args, _, _)| args);
            return Err(format!(
                "search_tools case {index} ({input:?}) message lacked {must_contain:?}: {message}"
            ));
        }
    }
    Ok(())
}

fn check_search_matches(replies: &[Value]) -> Result<(), String> {
    for (id, expected_name) in [
        ("search", "trial"),
        ("withdrawn", "drug"),
        ("fda_withdrawn", "drug"),
        ("fda_510k", "diagnostic"),
        ("side_effects", "adverse_event"),
    ] {
        let structured = reply(replies, &json!(id))?
            .pointer("/result/structuredContent")
            .ok_or_else(|| format!("{id}: missing structuredContent"))?;
        let note = structured
            .get("note")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !note.contains("name") || !note.contains("search_tools") {
            return Err(format!(
                "{id}: query search_tools reply must explain that name loads the definition: {structured}"
            ));
        }
        let found = structured
            .pointer("/tools/0")
            .ok_or_else(|| format!("{id}: missing search match"))?;
        if found.get("name").and_then(Value::as_str) != Some(expected_name)
            || !found
                .get("description")
                .and_then(Value::as_str)
                .is_some_and(|text| !text.is_empty() && text.len() <= 240)
            || found.as_object().map(serde_json::Map::len) != Some(2)
        {
            return Err(format!(
                "{id}: expected a short {expected_name} match: {found}"
            ));
        }
    }
    Ok(())
}

fn full_tool<'a>(full_reply: &'a Value, name: &str) -> Result<&'a Value, String> {
    full_reply
        .pointer("/result/tools")
        .ok_or("full tools")?
        .as_array()
        .into_iter()
        .flatten()
        .find(|tool| tool["name"] == name)
        .ok_or_else(|| format!("{name} tool in full list"))
}

fn check_definitions(replies: &[Value], expected: &Value) -> Result<(), String> {
    let get = |id: &str| reply(replies, &json!(id));
    let trial_definition = definition(get("definition")?)?;
    if trial_definition.get("name") != expected.get("name")
        || trial_definition.get("title") != expected.get("title")
        || trial_definition.get("inputSchema") != expected.get("inputSchema")
        || trial_definition.get("annotations") != expected.get("annotations")
        || trial_definition.get("outputSchema").is_some()
    {
        return Err("default trial discovery must omit outputSchema and keep its inputs".into());
    }
    let output_definition = definition(get("output_definition")?)?;
    if output_definition.get("name") != expected.get("name")
        || output_definition.get("inputSchema") != expected.get("inputSchema")
        || !output_definition
            .get("outputSchema")
            .is_some_and(Value::is_object)
    {
        return Err(
            "output_schema=true trial discovery must add its reply schema and keep its inputs"
                .into(),
        );
    }
    let drug_reply = get("drug_definition")?;
    let drug_structured = drug_reply
        .pointer("/result/structuredContent")
        .ok_or("missing drug discovery structuredContent")?;
    let drug_definition = definition(drug_reply)?;
    let drug_bytes = drug_structured.to_string().len();
    if drug_definition.get("name").and_then(Value::as_str) != Some("drug")
        || !drug_definition.get("title").is_some_and(Value::is_string)
        || !drug_definition
            .get("description")
            .is_some_and(Value::is_string)
        || !drug_definition
            .get("inputSchema")
            .is_some_and(Value::is_object)
        || !drug_definition
            .get("annotations")
            .is_some_and(Value::is_object)
        || drug_definition.get("outputSchema").is_some()
        || drug_bytes >= 12_000
    {
        return Err(format!(
            "default drug discovery must omit outputSchema and stay under 12000 bytes; got {drug_bytes} bytes"
        ));
    }
    if definition(get("drug_false")?)?
        .get("outputSchema")
        .is_some()
    {
        return Err("output_schema=false must omit outputSchema".into());
    }
    let tools = |id: &str| {
        get(id)?
            .pointer("/result/structuredContent/tools")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("missing tools for {id}"))
    };
    for (id, names, output) in [
        ("unknown", &[][..], false),
        ("fetch", &["fetch"][..], false),
        ("help_output", &["help"][..], true),
    ] {
        let loaded = tools(id)?;
        if loaded.len() != names.len() {
            return Err(format!("unexpected {id} length"));
        }
        for (tool, name) in loaded.iter().zip(names) {
            if tool["name"] != *name
                || tool["inputSchema"] != full_tool(get("full")?, name)?["inputSchema"]
                || tool.get("outputSchema").is_some() != output
            {
                return Err(format!("{id}: wrong definition for {name}"));
            }
        }
    }
    Ok(())
}

/// Follow the full list's reply schema pointer over MCP: the reply's schema ID through `biomcp schema`.
fn reply_schema_route(env: &Environment, tool: &Value, call: &Value) -> Result<(), String> {
    let description = tool["description"].as_str().unwrap_or_default();
    if !description.contains("biomcp schema <id>") || !description.contains("schema field") {
        return Err(format!(
            "trial must say how to read its reply schema: {description}"
        ));
    }
    let id = call
        .pointer("/result/structuredContent/schema")
        .and_then(Value::as_str)
        .ok_or("trial reply schema ID")?;
    let frame = request(
        json!("schema"),
        "tools/call",
        json!({"name":"biomcp","arguments":{"args":["schema", id]}}),
    );
    let replies = exchange_with_globals(env, &[frame], &["--offline".into()])?;
    let result = reply(&replies, &json!("schema"))?
        .get("result")
        .ok_or("schema result")?;
    let schema = crate::runner::mcp::one_value(result)?;
    if result.get("isError") == Some(&json!(true)) || schema.get("$id") != Some(&json!(id)) {
        return Err(format!(
            "biomcp schema {id} did not return the reply schema: {result}"
        ));
    }
    Ok(())
}

fn single_list(env: &Environment) -> Result<(), String> {
    let flags = ["--offline".into(), "--tool-mode".into(), "single".into()];
    let frames = [
        compact_list()?,
        request(json!("full"), "tools/list", json!({})),
    ];
    let replies = exchange_with_globals(env, &frames, &flags)?;
    let compact = reply(&replies, &json!("compact"))?.pointer("/result/tools");
    let full = reply(&replies, &json!("full"))?.pointer("/result/tools");
    if compact != full || full.and_then(Value::as_array).map(Vec::len) != Some(3) {
        return Err("the compact option changed the single mode's three-tool list".into());
    }
    Ok(())
}

pub(super) fn hosted() -> Result<(), String> {
    let flags = ["--offline".into(), "--hosted".into()];
    let config =
        json!({"mcp_tool_mode":"typed","mcp_catalog":"compact","disable_sources":["pubmed"]});
    let server = Server::configured_globals("127.0.0.1:0", Some(config), None, None, None, &flags)?;
    let frame = request(json!("init"), "server/discover", json!({}));
    let (_, response) = server.request("POST", "/mcp", &frame.to_string())?;
    let instructions = response
        .pointer("/result/instructions")
        .and_then(Value::as_str)
        .ok_or("hosted instructions")?;
    if instructions.contains("PubMed") {
        return Err("compact roster advertised a disabled source".into());
    }
    let frame = definition_request(json!("definition"), "saved");
    let (status, response) = server.request("POST", "/mcp", &frame.to_string())?;
    if status != 200 || response.pointer("/result/structuredContent/tools") != Some(&json!([])) {
        return Err(format!(
            "hosted discovery must omit unavailable saved tools: {status} {response}"
        ));
    }
    Ok(())
}

/// A plain `biomcp serve` lists the two compact tools, and an explicit choice still wins.
pub(super) fn product_default() -> Result<(), String> {
    const COMPACT: &[&str] = &["search_tools", "call_tool"];
    const SINGLE: &[&str] = &["biomcp", "search", "fetch"];
    const FULL: &[&str] = &[
        "gene",
        "variant",
        "disease",
        "drug",
        "trial",
        "article",
        "protein",
        "pathway",
        "phenotype",
        "adverse_event",
        "diagnostic",
        "cell_line",
        "study",
        "saved",
        "help",
        "biomcp",
        "search",
        "fetch",
    ];
    let replay = fixtures().join("replies/trial/condition");
    for (config, flags, expected) in [
        (None, &[][..], COMPACT),
        (None, &["--catalog", "full"][..], FULL),
        (None, &["--tool-mode", "single"][..], SINGLE),
        (Some(json!({"mcp_tool_mode":"single"})), &[][..], SINGLE),
        (Some(json!({"mcp_catalog":"full"})), &[][..], FULL),
        (
            Some(json!({"mcp_tool_mode":"single","mcp_catalog":"full"})),
            &["--tool-mode", "typed", "--catalog", "compact"][..],
            COMPACT,
        ),
    ] {
        let env = Environment::new()
            .map_err(|e| e.to_string())?
            .with_product_defaults();
        let choice = format!("config {config:?} and flags {flags:?}");
        if let Some(config) = config {
            env.config(&config).map_err(|e| e.to_string())?;
        }
        let mut frames = vec![request(json!("list"), "tools/list", json!({}))];
        if expected == COMPACT {
            frames.push(request(
                json!("call"),
                "tools/call",
                json!({"name":"call_tool","arguments":{"name":"trial","arguments":{
                    "action":"search","search":{"condition":"melanoma"}}}}),
            ));
        }
        let mut globals = env.globals(Some(&replay), false);
        globals.extend(flags.iter().map(|flag| (*flag).to_owned()));
        let replies = exchange_with_globals(&env, &frames, &globals)?;
        let listed = reply(&replies, &json!("list"))?
            .pointer("/result/tools")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{choice}: no tools listed"))?
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect::<Vec<_>>();
        if listed != expected {
            return Err(format!("{choice}: expected {expected:?}, got {listed:?}"));
        }
        if expected == COMPACT {
            let called = reply(&replies, &json!("call"))?;
            let content = called.pointer("/result/structuredContent");
            if content.and_then(|value| value.get("status")) != Some(&json!("complete"))
                || content
                    .and_then(|value| value.pointer("/result/items/0"))
                    .is_none()
            {
                return Err(format!("{choice}: call_tool did not find trials: {called}"));
            }
        }
    }
    Ok(())
}

/// `mcp_compact_research_tools` adds `search` and `fetch` to compact mode only, off by default.
pub(super) fn compact_research_tools() -> Result<(), String> {
    const COMPACT: &[&str] = &["search_tools", "call_tool"];
    const COMPACT_WITH_RESEARCH: &[&str] = &["search_tools", "call_tool", "search", "fetch"];
    const SINGLE: &[&str] = &["biomcp", "search", "fetch"];

    for config in [None, Some(json!({"mcp_compact_research_tools": false}))] {
        let tools = list_product_tools(
            config.clone(),
            request(json!("list"), "tools/list", json!({})),
        )?;
        if tool_names(&tools) != COMPACT {
            return Err(format!(
                "config {config:?}: expected {COMPACT:?}, got {:?}",
                tool_names(&tools)
            ));
        }
    }

    let single_tools = list_product_tools(
        Some(json!({"mcp_tool_mode": "single", "mcp_compact_research_tools": true})),
        request(json!("list"), "tools/list", json!({})),
    )?;
    if tool_names(&single_tools) != SINGLE {
        return Err(format!(
            "single mode changed with mcp_compact_research_tools: {:?}",
            tool_names(&single_tools)
        ));
    }

    let full_tools = list_product_tools(
        Some(json!({"mcp_catalog": "full", "mcp_compact_research_tools": true})),
        request(json!("list"), "tools/list", json!({})),
    )?;
    if full_tools.len() != 18 {
        return Err(format!(
            "full catalog changed with mcp_compact_research_tools: {} tools",
            full_tools.len()
        ));
    }
    let meta_compact = list_product_tools(
        Some(json!({"mcp_catalog": "full", "mcp_compact_research_tools": true})),
        compact_list()?,
    )?;
    if tool_names(&meta_compact) != COMPACT_WITH_RESEARCH {
        return Err(format!(
            "compact metadata with mcp_compact_research_tools: expected {COMPACT_WITH_RESEARCH:?}, got {:?}",
            tool_names(&meta_compact)
        ));
    }

    check_compact_research_calls(&single_tools, COMPACT_WITH_RESEARCH)
}

fn list_product_tools(config: Option<Value>, frame: Value) -> Result<Vec<Value>, String> {
    let env = Environment::new()
        .map_err(|e| e.to_string())?
        .with_product_defaults();
    if let Some(config) = config {
        env.config(&config).map_err(|e| e.to_string())?;
    }
    let replies = exchange_with_globals(&env, &[frame], &["--offline".into()])?;
    replies
        .first()
        .and_then(|reply| reply.pointer("/result/tools"))
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| format!("missing tools list: {replies:?}"))
}

fn tool_names(tools: &[Value]) -> Vec<&str> {
    tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect()
}

fn check_compact_research_calls(single_tools: &[Value], expected: &[&str]) -> Result<(), String> {
    let replay = fixtures().join("replies/protein/synthetic");
    let env = Environment::new()
        .map_err(|e| e.to_string())?
        .with_product_defaults();
    env.config(&json!({"mcp_compact_research_tools": true}))
        .map_err(|e| e.to_string())?;
    let globals = env.globals(Some(&replay), false);
    let replies = exchange_with_globals(
        &env,
        &[
            request(json!("list"), "tools/list", json!({})),
            request(
                json!("search"),
                "tools/call",
                json!({"name": "search", "arguments": {"query": "protein --gene BRAF"}}),
            ),
        ],
        &globals,
    )?;
    let listed = reply(&replies, &json!("list"))?
        .pointer("/result/tools")
        .and_then(Value::as_array)
        .ok_or("missing compact tools list")?;
    if tool_names(listed) != expected {
        return Err(format!(
            "compact with mcp_compact_research_tools: expected {expected:?}, got {:?}",
            tool_names(listed)
        ));
    }
    for research_name in ["search", "fetch"] {
        let compact_def = listed.iter().find(|tool| tool["name"] == research_name);
        let single_def = single_tools
            .iter()
            .find(|tool| tool["name"] == research_name);
        if compact_def != single_def {
            return Err(format!(
                "compact {research_name} definition differs from single mode: {compact_def:?} != {single_def:?}"
            ));
        }
    }
    let search_reply = reply(&replies, &json!("search"))?;
    let search_result = search_reply.get("result").ok_or("missing search result")?;
    let hit_id = search_result
        .pointer("/structuredContent/results/0/id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| format!("search returned no fetchable hit id: {search_reply}"))?;
    if search_result.get("isError") != Some(&json!(false)) {
        return Err(format!("direct search call errored: {search_reply}"));
    }
    let fetch_replies = exchange_with_globals(
        &env,
        &[request(
            json!("fetch"),
            "tools/call",
            json!({"name": "fetch", "arguments": {"id": hit_id}}),
        )],
        &globals,
    )?;
    let fetch_reply = reply(&fetch_replies, &json!("fetch"))?;
    let fetch_result = fetch_reply.get("result").ok_or("missing fetch result")?;
    if fetch_result.get("isError") != Some(&json!(false))
        || fetch_result.pointer("/structuredContent/id") != Some(&json!(hit_id))
        || fetch_result
            .pointer("/structuredContent/text")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        || fetch_result.pointer("/structuredContent/metadata/status") != Some(&json!("complete"))
    {
        return Err(format!("direct fetch call failed: {fetch_reply}"));
    }
    Ok(())
}

pub(super) fn short_source_routes() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    for (case, name, field, pointer, expected) in [
        (
            "mechanism",
            "drug",
            "mechanism_of_action",
            "/page/returned",
            json!(3),
        ),
        (
            "curation",
            "disease",
            "source_title_prefix",
            "/page/returned",
            json!(1),
        ),
        (
            "cdx",
            "diagnostic",
            "drug_application",
            "/page/total",
            json!(2),
        ),
        (
            "pmid",
            "article",
            "28944238",
            "/result/pmcid",
            json!("PMC5606870"),
        ),
    ] {
        let path = fixtures().join(format!("cases/mcp/typed/short-source-{case}.yaml"));
        let case = crate::runner::case_data::read_case(&path)?;
        let mut config = crate::runner::launch::case_config(&case);
        config
            .as_object_mut()
            .ok_or("expected a case configuration object")?
            .insert("mcp_catalog".into(), json!("compact"));
        env.config(&config).map_err(|error| error.to_string())?;
        let replay = fixtures()
            .join("replies")
            .join(case.replay.ok_or("missing replay")?);
        let globals = env.globals(Some(&replay), false);
        if let Some(sync) = case.steps.first().and_then(|step| step.run.as_deref())
            && sync.first().is_some_and(|word| word == "sync")
        {
            crate::runner::trial_get::command(&env, sync, &globals, 0)?;
        }
        let definition = discovery("definition", json!({"name":name}));
        let replies = exchange_with_globals(&env, &[definition], &globals)?;
        let description = reply(&replies, &json!("definition"))?
            .pointer("/result/structuredContent/tools/0/description")
            .and_then(Value::as_str)
            .ok_or("missing compact tool description")?;
        let arguments = copied_example(description, field)
            .ok_or_else(|| format!("{name} description has no {field} example"))?;
        let call = request(
            json!("example"),
            "tools/call",
            json!({
                "name":"call_tool","arguments":{"name":name,"arguments":arguments}
            }),
        );
        let replies = exchange_with_globals(&env, &[call], &globals)?;
        let result = reply(&replies, &json!("example"))?
            .get("result")
            .ok_or("missing result")?;
        let value = crate::runner::mcp::one_value(result)?;
        if result.get("isError") != Some(&json!(false)) || value.pointer(pointer) != Some(&expected)
        {
            return Err(format!("{name} copied example returned {value}"));
        }
    }
    Ok(())
}

fn copied_example(description: &str, field: &str) -> Option<Value> {
    description
        .match_indices("{\"action\":\"")
        .filter_map(|(offset, _)| {
            serde_json::Deserializer::from_str(description.get(offset..)?)
                .into_iter::<Value>()
                .next()?
                .ok()
        })
        .find(|example| example.to_string().contains(field))
}

/// An empty call to every tool in compact mode tells the caller how to load its definition,
/// and wrong-argument calls put `search_tools {"name": TOOL}` first in `next`.
pub(super) fn compact_empty_and_wrong_calls() -> Result<(), String> {
    let env = Environment::new()
        .map_err(|e| e.to_string())?
        .with_product_defaults();
    let full_replies = exchange_with_globals(
        &env,
        &[request(json!("full"), "tools/list", json!({}))],
        &["--offline".into(), "--catalog".into(), "full".into()],
    )?;
    let all_tools = reply(&full_replies, &json!("full"))?
        .pointer("/result/tools")
        .and_then(Value::as_array)
        .ok_or("full catalog tools")?
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect::<Vec<_>>();
    if all_tools.len() != 18 {
        return Err(format!("expected 18 tools, got {:?}", all_tools));
    }
    let wrong_cases: &[(&str, &str, Value)] = &[
        ("wrong_drug_action", "drug", json!({"action": "bogus"})),
        (
            "wrong_drug_search_empty",
            "drug",
            json!({"action": "search", "search": {}}),
        ),
        (
            "wrong_drug_get_key",
            "drug",
            json!({"action": "get", "get": {"bogus": "x"}}),
        ),
        (
            "wrong_trial_id",
            "trial",
            json!({"action": "get", "get": {"id": "not-an-nct"}}),
        ),
        ("wrong_help_key", "help", json!({"topic": "gene"})),
        ("wrong_saved_action", "saved", json!({"action": "bogus"})),
    ];
    let mut frames = vec![
        discovery("empty_search_tools", json!({})),
        request(
            json!("empty_call_tool"),
            "tools/call",
            json!({"name": "call_tool", "arguments": {}}),
        ),
        request(
            json!("missing_args_call_tool"),
            "tools/call",
            json!({"name": "call_tool", "arguments": {"name": "drug"}}),
        ),
    ];
    for tool in &all_tools {
        frames.push(request(
            json!(format!("empty:{tool}")),
            "tools/call",
            json!({"name": "call_tool", "arguments": {"name": tool, "arguments": {}}}),
        ));
    }
    for (id, tool, args) in wrong_cases {
        frames.push(request(
            json!(*id),
            "tools/call",
            json!({"name": "call_tool", "arguments": {"name": *tool, "arguments": args}}),
        ));
    }
    let replies = exchange_with_globals(&env, &frames, &["--offline".into()])?;
    check_empty_compact_wrappers(&replies)?;
    check_empty_catalog_tools(&env, &all_tools, &replies)?;
    check_wrong_catalog_calls(wrong_cases, &replies)
}

fn check_empty_compact_wrappers(replies: &[Value]) -> Result<(), String> {
    for (id, needles) in [
        ("empty_search_tools", &["query", "name"][..]),
        (
            "empty_call_tool",
            &["search_tools", "name", "arguments"][..],
        ),
        ("missing_args_call_tool", &["search_tools", "drug"][..]),
    ] {
        let response = reply(replies, &json!(id))?;
        let message = response
            .pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if response.pointer("/error/code") != Some(&json!(-32602))
            || !needles.iter().all(|needle| message.contains(needle))
        {
            return Err(format!(
                "{id}: expected clear -32602 with {needles:?}, got {response}"
            ));
        }
    }
    Ok(())
}

fn check_empty_catalog_tools(
    env: &Environment,
    all_tools: &[String],
    replies: &[Value],
) -> Result<(), String> {
    let mut followups = Vec::new();
    for tool in all_tools {
        let id = format!("empty:{tool}");
        let response = reply(replies, &json!(id))?;
        let content = response
            .pointer("/result/structuredContent")
            .ok_or_else(|| format!("{id}: expected usage reply, got {response}"))?;
        let expected_next =
            json!({"kind": "configure", "name": "search_tools", "arguments": {"name": tool}});
        if response.pointer("/result/isError") != Some(&json!(true))
            || content.get("status") != Some(&json!("usage"))
            || content.pointer("/error/code") != Some(&json!("usage.arguments"))
            || content.pointer("/next/0") != Some(&expected_next)
        {
            return Err(format!(
                "{id}: expected next[0]={expected_next}, got {content}"
            ));
        }
        let has_empty_help = content
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(|steps| {
                steps.iter().any(|step| {
                    step.get("name") == Some(&json!("help"))
                        && step.pointer("/arguments/command") == Some(&json!(""))
                })
            });
        if has_empty_help {
            return Err(format!(
                "{id}: must not suggest empty-command help: {content}"
            ));
        }
        followups.push(request(
            json!(format!("load:{tool}")),
            "tools/call",
            json!({"name": "search_tools", "arguments": {"name": tool}}),
        ));
    }
    let loaded = exchange_with_globals(env, &followups, &["--offline".into()])?;
    for tool in all_tools {
        let id = format!("load:{tool}");
        let def = definition(reply(&loaded, &json!(id))?)?;
        if def.get("name").and_then(Value::as_str) != Some(tool.as_str())
            || !def.get("inputSchema").is_some_and(Value::is_object)
        {
            return Err(format!(
                "{id}: next[0] did not load definition for {tool}: {def}"
            ));
        }
    }
    Ok(())
}

fn check_wrong_catalog_calls(
    wrong_cases: &[(&str, &str, Value)],
    replies: &[Value],
) -> Result<(), String> {
    for (id, tool, _) in wrong_cases {
        let response = reply(replies, &json!(*id))?;
        let content = response
            .pointer("/result/structuredContent")
            .ok_or_else(|| format!("{id}: expected usage reply, got {response}"))?;
        let expected_next =
            json!({"kind": "configure", "name": "search_tools", "arguments": {"name": *tool}});
        if response.pointer("/result/isError") != Some(&json!(true))
            || content.get("status") != Some(&json!("usage"))
            || content.pointer("/next/0") != Some(&expected_next)
        {
            return Err(format!(
                "{id}: expected next[0]={expected_next}, got {content}"
            ));
        }
    }
    Ok(())
}

/// `help` accepts either word order in compact MCP (and still refuses unknown paths).
pub(super) fn help_word_order() -> Result<(), String> {
    let env = Environment::new()
        .map_err(|e| e.to_string())?
        .with_product_defaults();
    let pairs = [
        ("get gene", "gene get"),
        ("search variant", "variant search"),
        ("get variant", "variant get"),
        ("get drug", "drug get"),
        ("get drug approvals", "drug get approvals"),
        ("search cell-line", "cell-line search"),
        ("search cell-line", "cell_line search"),
        ("get adverse-event", "adverse-event get"),
        ("get adverse-event", "adverse_event get"),
        ("variant population", "population variant"),
        ("article citations", "citations article"),
    ];
    let mut frames = Vec::new();
    for (index, (canonical, reversed)) in pairs.iter().enumerate() {
        for (side, command) in [("canonical", canonical), ("reversed", reversed)] {
            frames.push(request(
                json!(format!("{index}:{side}")),
                "tools/call",
                json!({"name": "call_tool", "arguments": {"name": "help", "arguments": {"command": command}}}),
            ));
        }
    }
    for (id, command) in [
        ("bad:unknown_verb", "unknown get"),
        ("bad:unknown_section", "gene bogus_section"),
    ] {
        frames.push(request(
            json!(id),
            "tools/call",
            json!({"name": "call_tool", "arguments": {"name": "help", "arguments": {"command": command}}}),
        ));
    }
    let replies = exchange_with_globals(&env, &frames, &["--offline".into()])?;
    for (index, (canonical, reversed)) in pairs.iter().enumerate() {
        let left = reply(&replies, &json!(format!("{index}:canonical")))?;
        let right = reply(&replies, &json!(format!("{index}:reversed")))?;
        if left.pointer("/result/isError") != Some(&json!(false))
            || right.pointer("/result/isError") != Some(&json!(false))
            || left.pointer("/result/structuredContent")
                != right.pointer("/result/structuredContent")
        {
            return Err(format!(
                "help '{reversed}' must match help '{canonical}': left={left}, right={right}"
            ));
        }
    }
    for id in ["bad:unknown_verb", "bad:unknown_section"] {
        let response = reply(&replies, &json!(id))?;
        if response.pointer("/result/isError") != Some(&json!(true))
            || response.pointer("/result/structuredContent/status") != Some(&json!("usage"))
        {
            return Err(format!("{id}: expected usage refusal, got {response}"));
        }
    }
    Ok(())
}
