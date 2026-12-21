//! One help entry point delegates command paths to the existing CLI help owner.
use serde_json::{Value, json};

pub(super) fn tool(output_schema: bool) -> std::io::Result<Value> {
    let mut tool = json!({"name":"help",
        "description":concat!(
            "Read help for arguments, sources, sections and examples. ",
            "Copy continuation tokens from next calls. Agent guide: command: skill render."
        ),
        "inputSchema":{"$schema":super::super::protocol::SCHEMA_DIALECT,"type":"object",
            "properties":{"command":{"type":"string","description":"Command path, such as search trial, get gene or sources; empty for the map."}},
            "required":["command"],"additionalProperties":false},
        "annotations":{"readOnlyHint":true,"destructiveHint":false,"openWorldHint":true}});
    if output_schema && let Some(fields) = tool.as_object_mut() {
        fields.insert(
            "outputSchema".into(),
            super::super::output_shape::for_help()?,
        );
    }
    Ok(super::super::protocol::named_tool("Help", tool))
}
pub(super) fn parse(params: &Value) -> Option<super::super::research::Call> {
    let fields = params.get("arguments")?.as_object()?;
    if fields.len() != 1 {
        return None;
    }
    let command = fields.get("command")?.as_str()?;
    let mut args = vec![std::ffi::OsString::from("help")];
    args.extend(command.split_whitespace().map(std::ffi::OsString::from));
    Some(super::super::research::Call {
        args,
        projection: super::super::research::Projection::Cli,
        catalog: None,
    })
}
// Translate only CLI-owned help steps, preserving their complete command path.
pub(super) fn next(root: &crate::grammar::Root, args: &[&str]) -> Option<Value> {
    let (verb, path) = args.split_first()?;
    if *verb != "help" {
        return None;
    }
    let argv = args
        .iter()
        .copied()
        .map(std::ffi::OsString::from)
        .collect::<Vec<_>>();
    crate::grammar::parse(root, &argv).ok()?;
    Some(json!({"name":"help","arguments":{"command":path.join(" ")}}))
}
