//! Recorded replies must read into their published body type and write unchanged.
use biomcp_test_support::readers;
use biomcp_types::{Help, KeyHelp, ResponseBody};
use serde_json::Value;

/// Check every byte of CLI help formatting before comparing the compact envelope
/// with its published reader and the original size ceilings (including newline).
pub(super) fn cli_bytes<'a>(
    bytes: &'a [u8],
    value: &Value,
) -> Result<std::borrow::Cow<'a, [u8]>, String> {
    if !matches!(
        value.get("schema").and_then(Value::as_str),
        Some(Help::SCHEMA | KeyHelp::SCHEMA)
    ) {
        return Ok(bytes.into());
    }
    let mut pretty = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    pretty.push(b'\n');
    if bytes != pretty {
        return Err("CLI help must use standard JSON indentation and a final newline".into());
    }
    let mut compact = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    compact.push(b'\n');
    Ok(compact.into())
}

pub(super) fn check(bytes: &[u8], value: &Value, mcp: bool) -> Result<(), String> {
    let Some(schema) = value.get("schema").and_then(Value::as_str) else {
        // A raw schema command returns the requested schema artifact.
        return Ok(());
    };
    let rewritten = if let Some(reply) = readers::READERS.iter().find(|reply| reply.0 == schema) {
        (reply.1)(bytes)
    } else {
        // Error replies have their own checked schema singleton rather than a body.
        serde_json::from_slice::<biomcp_types::ErrorEnvelope>(bytes)
            .and_then(|reply| serde_json::to_vec(&reply))
    }
    .map_err(|error| format!("reply readback {schema}: {error}"))?;
    let expected = if mcp {
        std::borrow::Cow::Borrowed(bytes)
    } else {
        cli_bytes(bytes, value)?
    };
    let expected = expected.strip_suffix(b"\n").unwrap_or(&expected);
    let rewritten = if mcp {
        // MCP text is serialized from structured content, which sorts object keys.
        serde_json::from_slice::<Value>(&rewritten)
            .and_then(|reply| serde_json::to_vec(&reply))
            .map_err(|error| error.to_string())?
    } else {
        rewritten
    };
    if rewritten != expected {
        return Err(format!("reply readback {schema}: written bytes changed"));
    }
    Ok(())
}
