//! A person sees health working, and a source health never asked is not called a failure.
use super::{Environment, cached, invoke};
use crate::runner::transcript::trial;
use biomcp_types::Source;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Three sources that share the 30 seconds FDA's robots.txt asks for between requests.
const FDA: [Source; 3] = [
    Source::FdaDsc,
    Source::FdaSafetySignals,
    Source::FdaWithdrawnApprovals,
];

pub(super) fn trials() -> Vec<Trial> {
    vec![
        trial("source-controls/health-skips-sources-never-asked", || {
            queue().map_err(Into::into)
        }),
        #[cfg(unix)]
        trial("source-controls/health-progress-on-a-terminal", || {
            terminal::progress().map_err(Into::into)
        }),
    ]
}

fn disabled_except(kept: &[Source]) -> Vec<String> {
    biomcp_adapters::registry::sources()
        .map(|spec| spec.source)
        .filter(|source| !kept.contains(source))
        .map(|source| source.to_string())
        .collect()
}

fn rows(config: &Value) -> Result<Vec<Value>, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(config).map_err(|e| e.to_string())?;
    let recordings = crate::runner::launch::fixtures().join("replies/local/health-queue");
    let reply = invoke(
        &env,
        cached(&["health"], &env.root().join("case"), Some(&recordings)),
        0,
    )?;
    Ok(reply
        .pointer("/result/sources")
        .and_then(Value::as_array)
        .ok_or("health sources missing")?
        .iter()
        .filter(|row| FDA.iter().any(|fda| row.get("source") == Some(&json!(fda))))
        .cloned()
        .collect())
}

fn queue() -> Result<(), String> {
    let disabled = disabled_except(&FDA);
    let observed = rows(&json!({"disable_sources": disabled}))?;
    let (answered, waiting): (Vec<_>, Vec<_>) = observed
        .iter()
        .partition(|row| row.get("state") == Some(&json!("ok")));
    if answered.len() != 1 || waiting.len() != 2 {
        return Err(format!("expected one answer and two waiting: {observed:?}"));
    }
    for row in waiting {
        let source = row.get("source").and_then(Value::as_str).unwrap_or("");
        let notices = row.get("notices").map(Value::to_string).unwrap_or_default();
        if row.get("state") != Some(&json!("skipped"))
            || row.get("reason") != Some(&json!("deadline-exceeded"))
            || row.get("latency_ms").is_some()
            || !notices.contains("command_timeout_seconds")
            || !notices.contains(&format!("source_timeout_seconds.{source}"))
        {
            return Err(format!("a source never asked was not skipped: {row}"));
        }
    }
    // The limits the notice names do let every source be asked.
    let limits: BTreeMap<_, _> = FDA.iter().map(|source| (source.to_string(), 90)).collect();
    let observed = rows(&json!({
        "disable_sources": disabled,
        "command_timeout_seconds": 90,
        "source_timeout_seconds": limits,
    }))?;
    if observed.len() != 3
        || observed
            .iter()
            .any(|row| row.get("state") != Some(&json!("ok")))
    {
        return Err(format!("raised limits left a source unasked: {observed:?}"));
    }
    Ok(())
}

#[cfg(unix)]
mod terminal {
    use super::{Environment, Source, disabled_except, json};
    use crate::runner::network_stub::Stub;
    use biomcp_test_support::wait::machine_wait;
    use std::{
        fs::File,
        io::{BufRead, BufReader},
        process::Stdio,
        sync::mpsc,
        time::Duration,
    };

    pub(super) fn progress() -> Result<(), String> {
        let env = Environment::new().map_err(|e| e.to_string())?;
        let (answer, held) = mpsc::channel::<()>();
        let mut first = true;
        let peer = Stub::for_source("mygene.info", "application/json", move |_| {
            if std::mem::take(&mut first) {
                // Hold the only source until the terminal has shown the line.
                let _ = held.recv_timeout(machine_wait(Duration::from_secs(5)));
            }
            Ok("{}".into())
        })?;
        let ca = env.root().join("ca.pem");
        std::fs::write(&ca, &peer.certificate).map_err(|e| e.to_string())?;
        env.config(&json!({
            "proxy": format!("http://{}", peer.address),
            "ca_bundle": ca,
            "disable_sources": disabled_except(&[Source::MyGene]),
        }))
        .map_err(|e| e.to_string())?;
        // macOS checks a new program for seconds before its first launch; time health, not that.
        env.command(env!("CARGO_BIN_EXE_biomcp"), &["version".into()])
            .output()
            .map_err(|e| e.to_string())?;
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &["health".into()]);
        let screen = nix::pty::openpty(None, None).map_err(|e| e.to_string())?;
        let child = command
            .stdout(Stdio::piped())
            .stderr(File::from(screen.slave))
            .spawn()
            .map_err(|e| e.to_string())?;
        // Close the parent's copy of the terminal, so its reader ends with the command.
        command.stderr(Stdio::piped());
        let (seen, line) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            let mut text = String::new();
            let _ = BufReader::new(File::from(screen.master)).read_line(&mut text);
            let _ = seen.send(text);
        });
        let shown = line.recv_timeout(machine_wait(Duration::from_secs(1)));
        drop(answer);
        let output = command.wait_with_output(child).map_err(|e| e.to_string())?;
        reader.join().map_err(|_| "terminal reader")?;
        let shown = shown.map_err(|_| "the terminal showed nothing while a source was asked")?;
        if !shown.contains("Checking every source") || !shown.contains("20 seconds") {
            return Err(format!("wrong progress line: {shown:?}"));
        }
        if !output.status.success() || output.stdout.first() != Some(&b'{') {
            return Err(format!("health reply changed: {output:?}"));
        }

        quiet(&env)?;
        peer.finish()?;
        Ok(())
    }

    /// Captured output stays clean even when a person typed the command.
    fn quiet(env: &Environment) -> Result<(), String> {
        let keyboard = nix::pty::openpty(None, None).map_err(|e| e.to_string())?;
        let output = env
            .command(env!("CARGO_BIN_EXE_biomcp"), &["health".into()])
            .stdin(File::from(keyboard.slave))
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() || !output.stderr.is_empty() {
            return Err(format!("captured health wrote to stderr: {output:?}"));
        }
        Ok(())
    }
}
