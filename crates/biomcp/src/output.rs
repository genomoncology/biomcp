//! The command output boundary.
use crate::{command::Encoding, exit::Status};
use serde_json::Value;
use std::io::{self, Write};

pub(crate) fn finish(
    outcome: io::Result<crate::command::Outcome>,
    encoding: Encoding,
) -> std::process::ExitCode {
    // The envelope stays free of paths; the local cause goes only to stderr.
    let (outcome, cause) = match outcome {
        Ok(outcome) => (Ok(outcome), None),
        Err(error) => (
            encoding.encode(biomcp_types::ErrorEnvelope::local(), Status::Local),
            Some(one_line(&error.to_string())),
        ),
    };
    match outcome {
        Ok(outcome) => crate::exit::finish(command(&outcome, cause.as_deref()), outcome.status),
        Err(error) => crate::exit::finish(Err(error), Status::Local),
    }
}

fn command(outcome: &crate::command::Outcome, cause: Option<&str>) -> io::Result<()> {
    let reply = outcome.bytes()?;
    if outcome.status.code() != 0 {
        let cause = outcome.diagnostic.as_deref().or(cause);
        if matches!(outcome.encoding, Encoding::Markdown) {
            let mut stderr = io::stderr().lock();
            stderr.write_all(reply)?;
            if let Some(cause) = cause {
                writeln!(stderr, "biomcp: local.failure: {cause}")?;
            }
            return Ok(());
        }
        let line = match cause {
            Some(cause) => format!("biomcp: local.failure: {cause}\n"),
            None => summary(&serde_json::from_slice(reply)?, outcome.status),
        };
        diagnostic(line.as_bytes());
    }
    bytes(reply)
}

pub(crate) fn bytes(bytes: &[u8]) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(bytes).and_then(|()| stdout.flush()) {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

pub(crate) fn diagnostic(message: &[u8]) {
    let _ = io::stderr().lock().write_all(message);
}

pub(crate) fn first_download(bundle: &str) {
    static NOTICE: std::sync::Once = std::sync::Once::new();
    NOTICE
        .call_once(|| diagnostic(format!("biomcp: First-time download of {bundle}.\n").as_bytes()));
}

pub(crate) fn checking_health(limit: std::time::Duration) {
    let seconds = limit.as_secs();
    diagnostic(
        format!("biomcp: Checking every source. This can take up to {seconds} seconds.\n")
            .as_bytes(),
    );
}

fn summary(reply: &Value, status: Status) -> String {
    let field = |path| reply.pointer(path).and_then(Value::as_str);
    let (fallback, advice) = match status {
        Status::Absent => ("result.absent", "Check the identifier or search terms."),
        Status::Usage => (
            "usage.arguments",
            "Run biomcp help for accepted commands and options.",
        ),
        Status::Expired => ("pool.expired", "Start a new search."),
        Status::Failed => (
            "source.failed",
            "Inspect the source outcomes before retrying.",
        ),
        Status::Local | Status::Success => (
            "local.failure",
            "Check the local configuration, cache or recording before retrying.",
        ),
    };
    let code = field("/error/code")
        .or_else(|| field("/problems/0/code"))
        .or_else(|| field("/sources/0/reason"))
        .unwrap_or(fallback);
    if let Some(note) = crate::plain::turned_off(reply) {
        return format!("biomcp: {code}: {note}\n");
    }
    let filled = crate::plain::message(reply);
    let lists_values = filled.is_some() && code != "usage.retired";
    let message = filled.or_else(|| field("/error/message").map(one_line));
    let message = if code == "usage.unknown_command" {
        field("/error/option")
            .map(|word| format!("Unknown command {word:?}."))
            .or(message)
    } else {
        message
    };
    let fix = retry_advice(reply)
        .or_else(|| next_command(reply))
        .unwrap_or_else(|| {
            if matches!(status, Status::Local)
                && let Some(option) = field("/error/option")
            {
                return if option == "--http" {
                    "Choose an available IP address and port for --http.".into()
                } else {
                    format!("Check the config.json setting {option}.")
                };
            }
            if let Some(value) = field("/error/valid_values/0").map(one_line) {
                if lists_values {
                    return String::new();
                }
                return match field("/error/option").map(one_line) {
                    Some(option) => format!("Use {value} for {option}."),
                    None => format!("Use {value}."),
                };
            }
            advice.into()
        });
    match message {
        // A cache another BioMCP process holds needs only a retry, which its message says (1504).
        Some(message) if field("/local_error") == Some("busy") => {
            format!("biomcp: {code}: {}\n", crate::plain::sentence(&message))
        }
        Some(message) => {
            let line = format!("{} {fix}", crate::plain::sentence(&message));
            format!("biomcp: {code}: {}\n", line.trim_end())
        }
        None => format!("biomcp: {code}: {fix}\n"),
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn retry_advice(reply: &Value) -> Option<String> {
    let sources = reply.get("sources")?.as_array()?;
    let seconds = sources
        .iter()
        .filter(|source| source.get("reason").and_then(Value::as_str) == Some("rate-limited"))
        .filter_map(|source| source.get("notices")?.as_array())
        .flatten()
        .filter_map(|notice| notice.get("retry_after_seconds")?.as_u64())
        .max()?;
    Some(format!("Retry after {seconds} seconds."))
}

fn next_command(reply: &Value) -> Option<String> {
    let args = reply.pointer("/next/0/args")?.as_array()?;
    if args.is_empty() {
        return None;
    }
    let words = args.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    // Keep the preview on one plain line. The envelope holds the exact argv.
    if words.iter().any(|word| word.chars().any(char::is_control)) {
        return None;
    }
    let command = shlex::try_join(std::iter::once("biomcp").chain(words)).ok()?;
    Some(format!("Try {command}."))
}
