//! A client can discover and run a typed tool using only the tools it was shown.
use crate::runner::{http::Server, launch::fixtures, mcp::request};
use serde_json::{Value, json};

pub(super) fn check() -> Result<(), String> {
    let compact = server("trial/condition", &[])?;
    let full = server("trial/condition", &["--catalog".into(), "full".into()])?;
    let listed = result(&compact, "tools/list", json!({}))?;
    let full_list = result(&full, "tools/list", json!({}))?;
    let available = |name| tool(&listed, name);
    if listed.get("tools").and_then(Value::as_array).map(Vec::len) != Some(2) {
        return Err("plain tools/list did not return two compact tools".into());
    }
    let search = tool_name(available("search_tools")?)?;
    let dispatcher = available("call_tool")?;
    let dispatch = tool_name(dispatcher)?;
    let matches = call(&compact, search, json!({"query":"trials near a city"}))?;
    let name = tool_name(
        matches
            .pointer("/structuredContent/tools/0")
            .ok_or("no search match")?,
    )?;
    if name != "trial" {
        return Err(format!("expected trial, got {name}"));
    }
    let described = call(&compact, search, json!({"name":name}))?;
    let definition = described
        .pointer("/structuredContent/tools/0")
        .ok_or("missing definition")?;
    if definition["inputSchema"] != tool(&full_list, name)?["inputSchema"] {
        return Err("discovery changed the full typed list's trial inputs".into());
    }
    if definition.get("outputSchema").is_some() {
        return Err("compact search_tools(name=...) must omit outputSchema by default".into());
    }
    check_compact_drug_discovery(&compact, search)?;
    let inputs = [
        json!({"action":"search","search":{"condition":"melanoma"}}),
        json!({"action":"get","get":{"id":"not-an-nct"}}),
    ];
    for (arguments, is_error) in inputs.into_iter().zip([false, true]) {
        let routed = call(
            &compact,
            dispatch,
            json!({"name":name,"arguments":arguments}),
        )?;
        let direct = call(&full, name, arguments)?;
        check_dispatched_reply(dispatcher, name, &routed, &direct, is_error)?;
    }
    Ok(())
}

fn check_dispatched_reply(
    dispatcher: &Value,
    name: &str,
    routed: &Value,
    direct: &Value,
    is_error: bool,
) -> Result<(), String> {
    if routed.get("isError") != Some(&json!(is_error)) {
        return Err(format!(
            "dispatched trial isError mismatch: {routed} vs {direct}"
        ));
    }
    if is_error {
        let expected_lookup = json!({
            "kind": "configure",
            "name": "search_tools",
            "arguments": {"name": name}
        });
        if routed.pointer("/structuredContent/next/0") != Some(&expected_lookup) {
            return Err(format!(
                "compact usage refusal must offer {expected_lookup} first: {routed}"
            ));
        }
        let mut without_lookup = routed
            .get("structuredContent")
            .cloned()
            .ok_or("missing structured reply")?;
        if let Some(steps) = without_lookup.get_mut("next").and_then(Value::as_array_mut) {
            steps.remove(0);
        }
        if Some(&without_lookup) != direct.get("structuredContent") {
            return Err(format!(
                "dispatched trial usage reply differs beyond search_tools step: {routed} vs {direct}"
            ));
        }
    } else if routed != direct {
        return Err(format!(
            "dispatched trial reply differs from direct reply: {routed} vs {direct}"
        ));
    }
    let content = routed
        .get("structuredContent")
        .ok_or("missing structured reply")?;
    let schema = dispatcher
        .get("outputSchema")
        .ok_or("missing dispatcher output schema")?;
    jsonschema::validator_for(schema)
        .map_err(|error| error.to_string())?
        .validate(content)
        .map_err(|error| error.to_string())
}

fn check_compact_drug_discovery(compact: &Server, search: &str) -> Result<(), String> {
    for query in [
        "withdrawn accelerated approval",
        "FDA withdrawn cancer accelerated approvals list",
    ] {
        let ranked = call(compact, search, json!({"query":query}))?;
        let first = tool_name(
            ranked
                .pointer("/structuredContent/tools/0")
                .ok_or_else(|| format!("no compact match for {query}"))?,
        )?;
        if first != "drug" {
            return Err(format!("expected drug first for {query}, got {first}"));
        }
    }
    let drug = call(compact, search, json!({"name":"drug"}))?;
    let drug_content = drug
        .get("structuredContent")
        .ok_or("missing drug structuredContent")?;
    let drug_def = drug_content
        .pointer("/tools/0")
        .ok_or("missing drug definition")?;
    if drug_def.get("outputSchema").is_some() || drug_content.to_string().len() >= 12_000 {
        return Err(format!(
            "compact search_tools(name=\"drug\") must omit outputSchema and stay under 12000 bytes; got {} bytes",
            drug_content.to_string().len()
        ));
    }
    Ok(())
}

pub(super) fn followups() -> Result<(), String> {
    for (replay, seed, kind, pointer, expected) in [
        (
            "trial/exact-condition-breast-cancer",
            json!({"name":"trial","arguments":{"action":"search",
                "search":{"condition":"breast cancer","limit":5}}}),
            "disambiguate",
            "/query/condition",
            json!(["Breast Cancer"]),
        ),
        (
            "gene/pathways-ubc",
            json!({"name":"gene","arguments":{"action":"get",
                "get":{"id":"UBC","section":"pathways"}}}),
            "page",
            "/result/page/offset",
            json!(25),
        ),
    ] {
        let compact = server(replay, &[])?;
        let reply = dispatched(&compact, seed)?;
        let step = super::super::continuation(&reply, kind)?;
        let name = step
            .get("name")
            .ok_or("compact next step has no tool name")?;
        let arguments = step
            .get("arguments")
            .ok_or("compact next step has no arguments")?;
        let followed = dispatched(&compact, json!({"name":name,"arguments":arguments}))?;
        if followed.pointer(pointer) != Some(&expected) {
            return Err(format!(
                "{replay}: {step} did not give {pointer} = {expected}: {followed}"
            ));
        }
    }
    Ok(())
}

fn dispatched(server: &Server, args: Value) -> Result<Value, String> {
    let reply = call(server, "call_tool", args)?;
    let value = crate::runner::mcp::one_value(&reply)?;
    if reply.get("isError").and_then(Value::as_bool) != Some(false)
        || value.get("status").and_then(Value::as_str) != Some("complete")
    {
        return Err(format!("compact call did not complete: {value}"));
    }
    Ok(value)
}

fn server(replay: &str, flags: &[String]) -> Result<Server, String> {
    let config = json!({"mcp_tool_mode":"typed","mcp_catalog":"compact"});
    let replay = fixtures().join("replies").join(replay);
    Server::configured_globals("127.0.0.1:0", Some(config), Some(replay), None, None, flags)
}

fn tool<'a>(list: &'a Value, name: &str) -> Result<&'a Value, String> {
    list.get("tools")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|tool| tool_name(tool).is_ok_and(|listed| listed == name))
        .ok_or_else(|| format!("{name} is missing from tools/list"))
}

fn tool_name(tool: &Value) -> Result<&str, String> {
    tool.get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing tool name".into())
}

fn call(server: &Server, name: &str, arguments: Value) -> Result<Value, String> {
    result(
        server,
        "tools/call",
        json!({"name":name,"arguments":arguments}),
    )
}

fn result(server: &Server, method: &str, params: Value) -> Result<Value, String> {
    let frame = request(json!(1), method, params);
    let (status, response) = server.request("POST", "/mcp", &frame.to_string())?;
    response
        .get("result")
        .cloned()
        .filter(|_| status == 200)
        .ok_or_else(|| format!("{method} failed: {status} {response}"))
}

pub(super) fn article_links() -> Result<(), String> {
    let replay = "article/citations/live";
    let compact = server(replay, &[])?;
    let full = server(replay, &["--catalog".into(), "full".into()])?;
    let listed = result(&full, "tools/list", json!({}))?;
    let article = tool(&listed, "article")?;
    let found = call(&compact, "search_tools", json!({"name":"article"}))?;
    if found.pointer("/structuredContent/tools/0/inputSchema") != article.get("inputSchema") {
        return Err("compact article inputs differ from the full list".into());
    }
    let validator =
        jsonschema::validator_for(&article["inputSchema"]).map_err(|e| e.to_string())?;
    for (action, id, total) in [
        ("citations", "17611497", 1045),
        ("references", "34096690", 37),
    ] {
        for key in ["id", "pmid"] {
            let args = json!({"action":action,action:{key:id}});
            validator
                .validate(&args)
                .map_err(|e| format!("{args}: {e}"))?;
            let direct = call(&full, "article", args.clone())?;
            let routed = call(
                &compact,
                "call_tool",
                json!({"name":"article","arguments":args}),
            )?;
            for (catalog, reply) in [("full", direct), ("compact", routed)] {
                if reply.get("isError") != Some(&json!(false))
                    || reply.pointer("/structuredContent/page/total") != Some(&json!(total))
                {
                    return Err(format!(
                        "{catalog} {args}: expected {total} papers, got {reply}"
                    ));
                }
            }
        }
        let duplicate = json!({"action":action,action:{"id":id,"pmid":"39214094"}});
        if call(&full, "article", duplicate)?.get("isError") != Some(&json!(true)) {
            return Err(format!("{action} accepted conflicting IDs"));
        }
    }
    Ok(())
}
