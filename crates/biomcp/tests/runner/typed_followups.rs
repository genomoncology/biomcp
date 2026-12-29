//! Typed follow-ups remain executable calls across replay, errors and reply forms.
//! live_check: local transport replay using public recorded gene replies; no live calls.
use super::super::{
    http::Server,
    launch::{Environment, fixtures},
    mcp::{exchange_wire, exchange_with_globals, http_wire, request},
};
use serde_json::{Value, json};
#[path = "typed_fresh_pages.rs"]
mod fresh_pages;
#[path = "typed_messages.rs"]
mod messages;
#[path = "typed_owned_followups.rs"]
mod owned;
#[path = "typed_section_pages.rs"]
mod section_pages;
#[path = "../../src/schema/steps.rs"]
mod step_paths;

pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    let mut trials = vec![crate::runner::transcript::trial(
        "mcp-parity/typed-followups",
        || check().map_err(Into::into),
    )];
    trials.push(crate::runner::transcript::trial(
        "mcp-parity/typed-messages",
        || messages::check().map_err(Into::into),
    ));
    trials.extend(fresh_pages::trials());
    trials.extend(owned::trials());
    trials.extend(section_pages::trials());
    trials
}

pub(super) fn check() -> Result<(), String> {
    for form in ["once", "structured-only", "text-only", "both"] {
        for hosted in [false, true] {
            check_form(form, hosted, false)?;
        }
    }
    check_form("both", false, true)?;
    check_form("both", true, true)?;
    entity_admission()?;
    Ok(())
}

/// What a reply to an entity call of an unusual shape must be.
enum Shape {
    /// A protocol error.
    Invalid,
    /// A usage reply naming the advertised choices.
    Choices(Value),
    /// An answer to the call as read, with these arguments (1682).
    Read(Value),
}

/// Old names and malformed entity calls are refused; a wrong action is a usage reply naming
/// the advertised choices; one that can mean only one call is read as that call.
fn entity_admission() -> Result<(), String> {
    let config = json!({"mcp_tool_mode":"typed","mcp_typed_enum_limit":1,
        "disable_sources":["civic","gmdn"]});
    let env = Environment::new().map_err(|error| error.to_string())?;
    env.config(&config).map_err(|error| error.to_string())?;
    let server = Server::configured_globals(
        "127.0.0.1:0",
        Some(config),
        None,
        None,
        None,
        &["--offline".into()],
    )?;
    let brafs = json!({"action":"get","get":{"id":["BRAF"]}});
    for (index, (call, shape)) in [
        (
            json!({"name":"biomcp_reference","arguments":{"command":"get_gene","arguments":{"input":["BRAF"]}}}),
            Shape::Invalid,
        ),
        (json!({"name":"biomcp_help","arguments":{"command":"get gene"}}), Shape::Invalid),
        (json!({"name":"get_gene","arguments":{"input":["BRAF"]}}), Shape::Invalid),
        (json!({"name":"gene","arguments":"get"}), Shape::Invalid),
        (
            json!({"name":"gene","arguments":{"action":"unknown"}}),
            Shape::Choices(json!(["search", "get", "pgx", "pgx_get", "gwas"])),
        ),
        (
            json!({"name":"gene","arguments":{"get":{"input":["BRAF"]}}}),
            Shape::Read(brafs.clone()),
        ),
        (
            json!({"name":"gene","arguments":{"action":"get","input":["BRAF"]}}),
            Shape::Read(brafs),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let frame = request(json!(index), "tools/call", call);
        let stdio =
            exchange_with_globals(&env, std::slice::from_ref(&frame), &["--offline".into()])?;
        let stdio = stdio.first().ok_or("stdio reply")?;
        let (status, http) = server.request("POST", "/mcp", &frame.to_string())?;
        let accepted = match &shape {
            Shape::Invalid => {
                stdio.pointer("/error/code") == Some(&json!(-32602))
                    && http.pointer("/error/code") == Some(&json!(-32602))
            }
            Shape::Choices(valid) => [stdio, &http].iter().all(|reply| {
                reply.pointer("/result/structuredContent/status") == Some(&json!("usage"))
                    && reply.pointer("/result/structuredContent/error/valid_values") == Some(valid)
            }),
            Shape::Read(arguments) => [stdio, &http].iter().all(|reply| {
                reply.pointer("/result/structuredContent/status") != Some(&json!("usage"))
                    && reply.pointer("/result/structuredContent/read_as")
                        == Some(&json!({"name":"gene","arguments":arguments}))
            }),
        };
        if status != 200 || !accepted {
            return Err(format!("entity call shape not answered as expected: {stdio} {http}"));
        }
    }
    Ok(())
}
fn check_form(form: &str, hosted: bool, restricted: bool) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let disabled = if restricted {
        vec!["oncokb", "civic"]
    } else {
        vec!["oncokb"]
    };
    let config = json!({"mcp_tool_mode":"typed", "mcp_typed_output_schema":true,"mcp_typed_definition_bytes":200000,
        "mcp_reply_form":form,"disable_sources":disabled,
        "mcp_typed_enum_limit":if restricted {1} else {30}});
    env.config(&config).map_err(|e| e.to_string())?;
    let replay = fixtures().join("replies/gene/main");
    let mut globals = env.globals(Some(&replay), false);
    let hosted_globals = if hosted {
        vec!["--hosted".into()]
    } else {
        vec![]
    };
    globals.extend([
        "--config".into(),
        env.root()
            .join("config/biomcp/config.json")
            .to_string_lossy()
            .into_owned(),
    ]);
    let frames = gene_frames();
    let server = Server::configured_globals(
        "127.0.0.1:0",
        Some(config),
        Some(replay),
        None,
        None,
        &hosted_globals,
    )?;
    // Hosted mode serves only HTTP, so its one reply per frame is HTTP; local mode adds an HTTP pair.
    let replies = if hosted {
        frames
            .iter()
            .map(|frame| hosted_frame(&server, frame))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        exchange_wire(&env, &frames, &globals, None)?
    };
    let tools = replies
        .iter()
        .find(|v| v["id"] == 1)
        .and_then(|v| v.pointer("/result/tools"))
        .and_then(Value::as_array)
        .ok_or("tools")?;
    let definition = super::typed_discovery::definition(
        replies
            .iter()
            .find(|reply| reply["id"] == 4)
            .ok_or("gene discovery reply")?,
    )?;
    let schema = definition.get("outputSchema").ok_or("gene output schema")?;
    for (index, frame) in frames.iter().enumerate().skip(1).take(2) {
        let first = replies
            .iter()
            .find(|v| v["id"] == frame["id"])
            .ok_or("first reply")?;
        let http = (!hosted)
            .then(|| http_wire(&server, frame, ""))
            .transpose()?;
        for (transport, reply) in std::iter::once(first).chain(http.as_ref()).enumerate() {
            check_reply(
                reply,
                form,
                tools,
                schema,
                (index == 1 && !restricted, restricted),
            )?;
            if form == "both" && !hosted && !restricted && index == 1 && transport == 0 {
                check_wrong_argument(reply, tools)?;
            }
        }
    }
    Ok(())
}

fn gene_frames() -> [Value; 4] {
    [
        request(json!(1), "tools/list", json!({})),
        request(
            json!(2),
            "tools/call",
            crate::runner::protocol::typed_catalog::entity("get_gene", json!({"input":["BRAF"]})),
        ),
        request(
            json!(3),
            "tools/call",
            crate::runner::protocol::typed_catalog::entity("get_gene", json!({})),
        ),
        super::typed_discovery::output_definition_request(json!(4), "gene"),
    ]
}

fn hosted_frame(server: &Server, frame: &Value) -> Result<Value, String> {
    if frame["method"] == "tools/list" {
        server
            .request("POST", "/mcp", &frame.to_string())
            .map(|(_, reply)| reply)
    } else {
        http_wire(server, frame, "")
    }
}

fn check_wrong_argument(reply: &Value, tools: &[Value]) -> Result<(), String> {
    let result = reply.get("result").ok_or("result")?;
    let mut value = super::reply_form::check_content(result, Some("both"))?;
    let schema = response_schema(&value).ok_or("gene response schema")?;
    let paths = step_paths::paths(&schema, &schema, &value);
    let arguments = paths
        .iter()
        .find_map(|path| {
            let step = value.pointer(path)?;
            let action = step.pointer("/arguments/action")?.as_str()?;
            step.pointer(&format!("/arguments/{action}"))
                .filter(|arguments| arguments.is_object())?;
            Some(format!("{path}/arguments/{action}"))
        })
        .ok_or("gene replay has no entity follow-up")?;
    value
        .pointer_mut(&arguments)
        .and_then(Value::as_object_mut)
        .ok_or("entity follow-up arguments")?
        .insert("wrong_argument".into(), json!("typo"));
    match check_next(&value, tools, &mut 0) {
        Err(error)
            if error.contains("Additional properties") && error.contains("wrong_argument") =>
        {
            Ok(())
        }
        Err(error) => Err(format!(
            "planted argument rejected for the wrong reason: {error}"
        )),
        Ok(()) => Err("typed schema admitted a planted wrong_argument".into()),
    }
}

fn check_reply(
    reply: &Value,
    form: &str,
    tools: &[Value],
    schema: &Value,
    (section_expected, restricted): (bool, bool),
) -> Result<(), String> {
    let result = reply.get("result").ok_or("result")?;
    let value = super::reply_form::check_content(result, Some(form))?;
    let mut sections = 0;
    check_next(&value, tools, &mut sections)?;
    if restricted
        && value
            .get("next")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|call| {
                let action = call.pointer("/arguments/action")?.as_str()?;
                call.pointer(&format!("/arguments/{action}/section"))
            })
            .any(|section| {
                section == "civic"
                    || section
                        .as_array()
                        .is_some_and(|sections| sections.contains(&json!("civic")))
            })
    {
        return Err("lowering the public enum limit admitted a disabled CIViC follow-up".into());
    }
    if section_expected && sections == 0 {
        return Err("gene replay supplied no typed section follow-up".into());
    }
    let text = reply.to_string();
    if text.contains("--config") || text.contains("--replay") || text.contains("--case-cache") {
        return Err(format!("server arguments leaked: {text:.400}"));
    }
    jsonschema::validator_for(schema)
        .map_err(|e| e.to_string())?
        .validate(&value)
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub(in crate::runner) fn check_next(
    value: &Value,
    tools: &[Value],
    sections: &mut usize,
) -> Result<(), String> {
    let Some(schema) = response_schema(value) else {
        return Ok(());
    };
    for path in step_paths::paths(&schema, &schema, value) {
        let call = value.pointer(&path).ok_or("owned follow-up")?;
        if call.get("args").is_some() {
            return Err(format!("CLI follow-up survived at {path}: {call}"));
        }
        let tool = tools
            .iter()
            .find(|tool| tool.get("name") == call.get("name"))
            .ok_or_else(|| format!("unadvertised follow-up: {call}"))?;
        jsonschema::validator_for(&tool["inputSchema"])
            .map_err(|e| e.to_string())?
            .validate(&call["arguments"])
            .map_err(|e| format!("{call}: {e}"))?;
        if call.get("kind") == Some(&json!("section")) {
            let action = call
                .pointer("/arguments/action")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if call
                .pointer("/arguments/section")
                .or_else(|| call.pointer(&format!("/arguments/{action}/section")))
                .is_none()
            {
                return Err(format!("section stayed in input: {call}"));
            }
            *sections += 1;
        }
    }
    Ok(())
}
fn response_schema(value: &Value) -> Option<Value> {
    let id = value.get("schema")?.as_str()?;
    let (_, text) = crate::runner::schema::ARTIFACTS
        .iter()
        .find(|(name, _)| *name == id)?;
    serde_json::from_str(text).ok()
}

// Other typed parity tests compare shared data while this test owns the next-call contract.
pub(in crate::runner) fn data(value: &Value) -> Value {
    let mut value = value.clone();
    messages::canonical(&mut value);
    if let Some(schema) = response_schema(&value) {
        for path in step_paths::paths(&schema, &schema, &value)
            .into_iter()
            .rev()
        {
            step_paths::remove(&mut value, &path);
        }
    }
    // Removing every step leaves an empty list on one surface and no key on another.
    if let Some(fields) = value.as_object_mut()
        && fields
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
    {
        fields.remove("next");
    }
    value
}
