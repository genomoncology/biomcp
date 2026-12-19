//! Installed tool catalogs keep command argument documentation and fit discovery budgets.
use crate::runner::{
    launch::Environment,
    mcp::{exchange_with_globals, request},
};
use serde_json::{Value, json};
use std::io::Write;

fn field<'a>(node: &'a Value, key: &str) -> &'a Value {
    node.get(key).unwrap_or(&Value::Null)
}

pub(super) fn check(env: &Environment) -> Result<(), String> {
    let tools = catalog(env, json!({"mcp_tool_mode":"typed"}))?;
    let views = crate::runner::protocol::typed_catalog::commands(&tools);
    let mut failures = Vec::new();
    top_level(&tools, &mut failures);
    for (verb, entity, id) in biomcp_types::command_paths() {
        let name = format!("{verb}_{entity}").replace('-', "_");
        let tool = views
            .iter()
            .find(|tool| tool["name"] == name)
            .ok_or_else(|| format!("{name}: no advertised action"))?;
        if field(tool, "description")
            .as_str()
            .is_some_and(|s| s.contains('\n'))
        {
            failures.push(format!(
                "{name}: full schema prose leaked into action summary"
            ));
        }
        let output = env
            .command(env!("CARGO_BIN_EXE_biomcp"), &["schema".into(), id.into()])
            .output()
            .map_err(|e| e.to_string())?;
        let schema: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
        for (key, node) in schema
            .get("properties")
            .and_then(Value::as_object)
            .ok_or("properties")?
        {
            // A field that renames another is accepted without being advertised (0901).
            if node.get("x-cli-flags").is_some() || node.get("x-alias-of").is_some() {
                continue;
            }
            let property = tool
                .get("inputSchema")
                .and_then(|s| s.get("properties"))
                .and_then(|p| p.get(advertised(verb, &schema, key)))
                .ok_or("property")?;
            // Continuations supply these tokens. Their descriptions live in command help.
            let expected = if matches!(key.as_str(), "pool" | "snapshot") {
                None
            } else {
                description(node)
            };
            let own = property.get("description").and_then(Value::as_str);
            if own.map(|text| text.strip_prefix("Required. ").unwrap_or(text))
                != expected.as_deref()
            {
                failures.push(format!("{name}.{key}: lost own description"));
            }
            if nested_description(property, true) {
                failures.push(format!("{name}.{key}: nested description"));
            }
            if oversized_enum(property, 30) {
                failures.push(format!("{name}.{key}: oversized enum"));
            }
            // Section words are listed in the description, so a wrong one reaches the server.
            if key == "section" && oversized_enum(property, 0) {
                failures.push(format!("{name}.{key}: section words fixed in the schema"));
            }
        }
    }
    report(&tools)?;
    // Exercise the same budget rejection used for the installed catalog.
    if budget(
        &json!({"name":"oversized", "description":"x".repeat(ACTION_BUDGET + 1), "inputSchema":{}}),
    )
    .is_ok()
    {
        return Err("oversized synthetic tool passed budget".into());
    }
    for tool in &views {
        if let Err(error) = budget(tool) {
            failures.push(error);
        }
    }
    critical_descriptions(&tools, &mut failures);
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    super::typed_catalog::budgets(env, &tools)?;
    settings(env, &tools)
}
/// The full list points to reply schemas and keeps only the shared tools’ output schemas.
fn top_level(tools: &[Value], failures: &mut Vec<String>) {
    // 96,294 UTF-8 bytes after moving detailed reply schemas out of the full list (1356).
    const FULL_LIST_BYTES: usize = 101_108;
    let bytes = json!(tools).to_string().len();
    if bytes > FULL_LIST_BYTES {
        failures.push(format!(
            "the default typed catalog uses {bytes} bytes, budget is {FULL_LIST_BYTES}"
        ));
    }
    for tool in tools {
        let name = field(tool, "name");
        if !tool["description"].as_str().is_some_and(|text| {
            !text.contains('\n')
                && text.contains("biomcp schema <id>, id from the reply's schema field")
        }) {
            failures.push(format!(
                "{name}: expected a one-line description with a reply schema route"
            ));
        }
        if tool.get("outputSchema").is_some() != shared_output(tool) {
            failures.push(format!("{name}: unexpected full-list output schema"));
        }
    }
}
fn shared_output(tool: &Value) -> bool {
    matches!(tool["name"].as_str(), Some("biomcp" | "search" | "fetch"))
}

/// Critical parameter constraints must survive first-sentence MCP inputSchema extraction.
fn critical_descriptions(tools: &[Value], failures: &mut Vec<String>) {
    let property_description = |tool_name: &str, action: &str, prop: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == tool_name)
            .and_then(|tool| {
                tool.pointer(&format!(
                    "/inputSchema/properties/{action}/properties/{prop}/description"
                ))
            })
            .and_then(Value::as_str)
    };
    let checks: &[(&str, &str, &str, &[&str])] = &[
        ("diagnostic", "search", "condition", &["(gtr only)"]),
        (
            "drug",
            "get",
            "section",
            &["label-history lists versions or searches with --find"],
        ),
        (
            "drug",
            "get",
            "every_version",
            &["label-history", "binary-halving", "omit"],
        ),
        (
            "drug",
            "get",
            "label_section",
            &[
                "Named openFDA section",
                "warnings_and_cautions",
                "adverse_reactions",
            ],
        ),
    ];
    for &(tool_name, action, prop, expected) in checks {
        match property_description(tool_name, action, prop) {
            Some(text) => {
                for needle in expected {
                    if !text.contains(needle) {
                        failures.push(format!(
                            "{tool_name}.{action}.{prop}: description {text:?} missing {needle:?}"
                        ));
                    }
                }
            }
            None => failures.push(format!(
                "{tool_name}.{action}.{prop}: missing inputSchema description"
            )),
        }
    }
}
fn compact_output(tool: &Value) -> Result<(), String> {
    let schema = tool
        .get("outputSchema")
        .ok_or("missing default output schema")?;
    if ["description", "$defs", "enum"]
        .iter()
        .any(|key| has_keyword(schema, key))
    {
        return Err("output schema contains definitions, descriptions or enums".into());
    }
    let variants = schema
        .pointer("/anyOf/0/anyOf")
        .and_then(Value::as_array)
        .ok_or("output schema lacks reply variants")?;
    if variants.is_empty() || schema.pointer("/anyOf/1/properties").is_none() {
        return Err("output schema lacks success or error replies".into());
    }
    for variant in variants {
        if variant
            .pointer("/properties/schema/const")
            .and_then(Value::as_str)
            .is_none()
        {
            return Err("reply variant lacks its canonical schema id".into());
        }
        let result = variant
            .pointer("/properties/result/properties")
            .and_then(Value::as_object)
            .filter(|fields| !fields.is_empty())
            .ok_or("reply variant lacks result fields")?;
        if result
            .values()
            .filter(|field| field.get("items").is_some())
            .count()
            > 1
        {
            return Err("reply contains more than one row shape".into());
        }
        for field in result.values() {
            if has_keyword(field, "properties")
                && (field.get("properties").is_some()
                    || field
                        .pointer("/items/properties")
                        .and_then(Value::as_object)
                        .is_none_or(|row| row.values().any(|cell| has_keyword(cell, "properties"))))
            {
                return Err("result fields contain schemas below the row level".into());
            }
        }
    }
    Ok(())
}

fn has_keyword(schema: &Value, key: &str) -> bool {
    match schema {
        Value::Object(fields) => {
            fields.contains_key(key)
                || fields.iter().any(|(name, value)| {
                    if name == "properties" {
                        return value.as_object().is_some_and(|properties| {
                            properties
                                .values()
                                .any(|property| has_keyword(property, key))
                        });
                    }
                    has_keyword(value, key)
                })
        }
        Value::Array(values) => values.iter().any(|value| has_keyword(value, key)),
        _ => false,
    }
}
fn catalog(env: &Environment, config: Value) -> Result<Vec<Value>, String> {
    env.config(&config).map_err(|e| e.to_string())?;
    let replies = exchange_with_globals(
        env,
        &[request(json!(1), "tools/list", json!({}))],
        &["--offline".into()],
    )?;
    let tools = replies
        .first()
        .and_then(|r| r.pointer("/result/tools"))
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| {
            let message = replies
                .first()
                .and_then(|reply| reply.pointer("/error/message"))
                .and_then(Value::as_str);
            message.unwrap_or("catalog missing").to_owned()
        })?;
    super::typed_catalog::check(&tools)?;
    Ok(tools)
}
fn nested_description(node: &Value, top: bool) -> bool {
    match node {
        Value::Object(map) => {
            (!top && map.contains_key("description"))
                || map
                    .iter()
                    .any(|(k, v)| k != "description" && nested_description(v, false))
        }
        Value::Array(nodes) => nodes.iter().any(|n| nested_description(n, false)),
        _ => false,
    }
}
fn oversized_enum(node: &Value, limit: usize) -> bool {
    match node {
        Value::Object(map) => {
            map.get("enum")
                .and_then(Value::as_array)
                .is_some_and(|v| v.len() > limit)
                || map.values().any(|v| oversized_enum(v, limit))
        }
        Value::Array(nodes) => nodes.iter().any(|n| oversized_enum(n, limit)),
        _ => false,
    }
}
pub(super) fn size(tool: &Value) -> usize {
    ["name", "description"]
        .iter()
        .map(|key| {
            field(tool, key)
                .as_str()
                .unwrap_or_default()
                .chars()
                .count()
        })
        .sum::<usize>()
        + field(tool, "inputSchema").to_string().chars().count()
}
/// One action's description and schema. The names agents guess for search text, record IDs
/// and sections are accepted without being advertised, so they cost nothing here. 2,000 was a
/// design target, not a client limit; ticket 0905 raised it to 2,400 so a new filter need not trim
/// other descriptions. The all-tools definition cap (`DEFAULT_TYPED_DEFINITION_BYTES`, 128 KiB
/// since ticket 0763) still guards clients that load every tool.
const ACTION_BUDGET: usize = 2400;
/// The name an action advertises for a registry field: `query` for search text and `id`
/// for the record ID.
fn advertised<'a>(verb: &str, schema: &Value, key: &'a str) -> &'a str {
    let has = |name: &str| schema.pointer(&format!("/properties/{name}")).is_some();
    let first = schema.pointer(&format!("/properties/{key}/x-positional")) == Some(&json!(0));
    let text = ["query", "text", "name"].into_iter().find(|name| has(name));
    if verb == "search" && text == Some(key) {
        "query"
    } else if first && key == "input" && !has("id") {
        "id"
    } else {
        key
    }
}
pub(super) fn budget(tool: &Value) -> Result<(), String> {
    let length = size(tool);
    // search_trial exposes the complete supported filter set. Even with no descriptions,
    // its supported filter schema structure is 2058 characters; these optional filters cannot fit
    // the ordinary budget. Restore source-owned numeric guidance within the PM-approved exception of 3500.
    // search_diagnostic serves five FDA and NCBI sources with their own filters; 0964's condition filter
    // measured 2432, so the PM set 2800 (sdlc/decisions/2026-10-26-measured-entity-caps-need-no-ask.md,
    // "search_diagnostic action budget for 0964"). get_drug's CIViC evidence significance filter (1008)
    // measured 2517 (j42018); the PM set 2900, measured plus 15 percent (sdlc/decisions/2026-10-26-measured-entity-caps-need-no-ask.md, get_drug section).
    // PM ruling (1127): the search_drug mechanism-of-action growth is accepted.
    // Main measured at most 2905 characters across stdio and hosted catalogs (j44818).
    // The ceiling is that maximum plus 15 percent, rounded up.
    let limit = match field(tool, "name").as_str() {
        Some("search_trial") => 3500,
        Some("search_drug") => 3341,
        Some("search_diagnostic") => 2800,
        Some("get_drug") => 2900,
        _ => ACTION_BUDGET,
    };
    if length > limit {
        Err(format!(
            "{}: {length} characters exceeds {limit}",
            field(tool, "name")
        ))
    } else {
        Ok(())
    }
}
fn report(tools: &[Value]) -> Result<(), String> {
    let mut output = std::io::stdout().lock();
    for tool in tools {
        writeln!(
            output,
            "TYPED_TOOL_SIZE {} characters={} output_schema_characters={}",
            field(tool, "name"),
            size(tool),
            tool.get("outputSchema")
                .map_or(0, |v| v.to_string().chars().count())
        )
        .map_err(|e| e.to_string())?;
    }
    writeln!(
        output,
        "TYPED_TOOL_LIST characters={} tools={} budget_characters={}",
        json!(tools).to_string().chars().count(),
        tools.len(),
        tools.iter().map(size).sum::<usize>()
    )
    .map_err(|e| e.to_string())
}
fn settings(env: &Environment, default: &[Value]) -> Result<(), String> {
    let listed = catalog(
        env,
        json!({"mcp_tool_mode":"typed", "mcp_typed_output_schema":true}),
    )?;
    if listed != default {
        return Err("enabling on-demand output schemas changed the full list".into());
    }
    let enabled = super::typed_discovery::output_definitions(env, &listed)?;
    for tool in enabled.iter().filter(|tool| !shared_output(tool)) {
        compact_output(tool).map_err(|error| format!("{}: {error}", tool["name"]))?;
    }
    for (name, id) in [
        (
            "disease",
            <biomcp_types::DiseaseSites as biomcp_types::ResponseBody>::SCHEMA,
        ),
        (
            "cell_line",
            <biomcp_types::CellLinePage as biomcp_types::ResponseBody>::SCHEMA,
        ),
        (
            "cell_line",
            <biomcp_types::CellLineFilteredPage as biomcp_types::ResponseBody>::SCHEMA,
        ),
    ] {
        let schema = enabled
            .iter()
            .find(|tool| field(tool, "name") == name)
            .and_then(|tool| tool.get("outputSchema"))
            .ok_or("output schema missing")?;
        if !super::super::schema_proof::reply_ids(schema).contains(id) {
            return Err(format!("{name} output schema omits {id}"));
        }
    }
    let listed = catalog(
        env,
        json!({"mcp_tool_mode":"typed","mcp_typed_output_schema":false}),
    )?;
    if listed != default {
        return Err("disabling on-demand output schemas changed the full list".into());
    }
    let disabled = super::typed_discovery::output_definitions(env, &listed)?;
    for (mut expected, disabled) in enabled.into_iter().zip(disabled) {
        if !shared_output(&expected) {
            expected
                .as_object_mut()
                .ok_or("tool object")?
                .remove("outputSchema");
        }
        if expected != disabled {
            return Err("explicit opt-out changed more than the on-demand output schemas".into());
        }
    }
    enum_settings(env, default)
}
fn enum_settings(env: &Environment, default: &[Value]) -> Result<(), String> {
    let large = crate::runner::protocol::typed_catalog::commands(&catalog(
        env,
        json!({"mcp_tool_mode":"typed", "mcp_typed_enum_limit":1000}),
    )?);
    let default = crate::runner::protocol::typed_catalog::commands(default);
    if !large
        .iter()
        .any(|tool| oversized_enum(field(tool, "inputSchema"), 30))
    {
        return Err("raised enum limit did not restore large choices".into());
    }
    if !default
        .iter()
        .any(|tool| oversized_enum(field(tool, "inputSchema"), 1))
    {
        return Err("short enums lost their choices".into());
    }
    let small = crate::runner::protocol::typed_catalog::commands(&catalog(
        env,
        json!({"mcp_tool_mode":"typed", "mcp_typed_enum_limit":1}),
    )?);
    if small
        .iter()
        .any(|tool| oversized_enum(field(tool, "inputSchema"), 1))
    {
        return Err("enum limit setting ignored".into());
    }
    for tool in &large {
        let name = field(tool, "name").as_str().ok_or("tool name")?;
        let compact = small
            .iter()
            .find(|t| field(t, "name").as_str() == Some(name))
            .ok_or("lowered tool")?;
        for (key, property) in field(field(tool, "inputSchema"), "properties")
            .as_object()
            .ok_or("properties")?
        {
            if oversized_enum(property, 1) {
                let description = field(field(field(compact, "inputSchema"), "properties"), key)
                    .get("description")
                    .and_then(Value::as_str)
                    .ok_or("choice description")?;
                if description.is_empty()
                    || description.contains("; help ")
                    || Some(description) != property.get("description").and_then(Value::as_str)
                {
                    return Err(format!(
                        "{name}.{key}: lowering enum limit changed the standalone description"
                    ));
                }
            }
        }
    }
    Ok(())
}

fn description(node: &Value) -> Option<String> {
    let text = node
        .get("x-section-rule")
        .or_else(|| node.get("description"))?
        .as_str()?;
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let text = if first.contains("; help ") {
        lines
            .next()
            .unwrap_or(first)
            .split("; help ")
            .next()
            .unwrap_or(first)
    } else {
        first
    };
    Some(
        text.split(". ")
            .next()
            .unwrap_or_default()
            .trim_end_matches('.')
            .to_owned()
            + ".",
    )
}
