//! Audit the entire fixed vocabulary, a superset of what an MCP client can reach.
#[path = "../../typed_guidance.rs"]
mod guidance;
use biomcp_types::ErrorMessage;
use serde_json::Value;
use std::io::Write;

fn placement(command: &str) -> Option<(&'static str, &'static str)> {
    super::super::typed_catalog::MAP
        .iter()
        .find(|(_, _, name)| *name == command)
        .map(|(tool, action, _)| (*tool, *action))
}

pub(super) fn check() -> Result<(), String> {
    let paths = biomcp_types::command_paths();
    let mut failures = Vec::new();
    for &message in ErrorMessage::ALL {
        let original = message.as_str();
        let typed = guidance::render(message, placement);
        if typed != original || original.contains("biomcp ") || original.contains("sync ") {
            writeln!(
                std::io::stdout(),
                "MCP guidance {message:?}: {original} => {typed}"
            )
            .map_err(|e| e.to_string())?;
        }
        if typed.contains("--")
            || typed.contains("and section first")
            || typed.contains("and section and")
            || (typed.contains("biomcp ")
                && !typed.contains("biomcp with ")
                && !typed.contains("biomcp over stdio with ")
                && !typed.contains("biomcp tool")
                && !typed.contains("from the command line"))
        {
            failures.push(format!("CLI spelling in {message:?}: {typed}"));
        }
        for &(verb, entity, _) in &paths {
            let path = format!("{verb} {entity}");
            // Help quotes a literal path. Keep punctuation between the two words so
            // "variant (action search) gene" cannot be mistaken for "search gene".
            if typed
                .replace(&format!("command \"{path}\""), "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .windows(2)
                .any(|pair| {
                    matches!(pair, [first, second]
                    if first.trim_start_matches(|c: char| !c.is_ascii_alphanumeric()) == verb
                    && second.trim_end_matches(|c: char| !c.is_ascii_alphanumeric()) == entity)
                })
            {
                failures.push(format!("missing tool for {path} in {message:?}: {typed}"));
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Reverse only a known projection for CLI schema readback and parity. Unrecognized wording
/// remains a mismatch, as do changes to the option, valid values or code.
pub(super) fn canonical(value: &mut Value) {
    if let Some(text) = value.pointer_mut("/error/message")
        && let Some(actual) = text.as_str()
        && !ErrorMessage::ALL.iter().any(|m| m.as_str() == actual)
        && let Some(message) = ErrorMessage::ALL
            .iter()
            .find(|m| guidance::render(**m, placement) == actual)
    {
        *text = Value::from(message.as_str());
    }
}
