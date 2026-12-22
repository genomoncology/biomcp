//! The CLI error reply, diagnostic and exit status are independently observable.
use super::{launch::Environment, transcript::trial};
mod plain;
mod polish;
mod wording;
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check = Result<(), libtest_mimic::Failed>;

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = polish::trials();
    trials.extend(plain::trials());
    trials.extend(wording::trials());
    for format in ["json", "md"] {
        trials.push(trial(format!("cli-errors/usage-{format}"), move || {
            let env = Environment::new()?;
            reply(
                &env,
                &["version", "--typo"],
                format,
                2,
                "usage.arguments",
                "biomcp help",
            )
        }));
        trials.push(trial(format!("cli-errors/config-{format}"), move || {
            let env = Environment::new()?;
            env.config(&json!({"proxy": false}))?;
            reply(&env, &["health"], format, 5, "local.failure", "proxy")
        }));
        trials.push(trial(format!("cli-errors/skill-{format}"), move || {
            let env = Environment::new()?;
            reply(
                &env,
                &["skill", "overview"],
                format,
                2,
                "usage.arguments",
                "biomcp skill list",
            )
        }));
        trials.push(trial(
            format!("cli-errors/local-cause-{format}"),
            move || {
                let env = Environment::new()?;
                reply(
                    &env,
                    &["skill", "install", "../outside"],
                    format,
                    5,
                    "local.failure",
                    "parent traversal",
                )
            },
        ));
    }
    for (name, args) in [
        ("source-pacing", vec!["health", "--source_pacing", "{}"]),
        (
            "http-max-calls",
            vec!["serve", "--http", "--http_max_calls", "4"],
        ),
        (
            "http-max-connections",
            vec!["serve", "--http", "--http_max_connections=16"],
        ),
    ] {
        trials.push(trial(format!("cli-errors/old-{name}"), move || {
            renamed(&args, name)
        }));
    }
    trials.push(trial("cli-errors/short-version", version));
    trials
}

fn renamed(args: &[&str], name: &str) -> Check {
    let env = Environment::new()?;
    let args: Vec<_> = args.iter().map(|word| (*word).to_owned()).collect();
    let output = env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()?;
    let reply: Value = serde_json::from_slice(&output.stdout)?;
    let dashed = format!("--{name}");
    let corrected = reply.pointer("/next/0/args").and_then(Value::as_array);
    if output.status.code() != Some(2)
        || reply.pointer("/error/code") != Some(&json!("usage.arguments"))
        || !corrected.is_some_and(|words| {
            words.iter().any(|word| {
                word.as_str().and_then(|word| word.split('=').next()) == Some(dashed.as_str())
            })
        })
    {
        return Err(format!("expected a usage refusal with {dashed} in next: {reply}").into());
    }
    Ok(())
}

fn version() -> Check {
    let env = Environment::new()?;
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &["-V".into()])
        .output()?;
    let expected = concat!("biomcp ", env!("CARGO_PKG_VERSION"), "\n");
    if !output.status.success() || output.stdout != expected.as_bytes() || !output.stderr.is_empty()
    {
        return Err(format!("short version did not print {expected:?}: {output:?}").into());
    }
    Ok(())
}

fn reply(
    env: &Environment,
    args: &[&str],
    format: &str,
    exit: i32,
    code: &str,
    fix: &str,
) -> Check {
    let args: Vec<_> = args
        .iter()
        .copied()
        .chain(["--format", format])
        .map(str::to_owned)
        .collect();
    let output = env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let streams = if format == "json" {
        serde_json::from_str::<Value>(&stdout)
            .is_ok_and(|value| value.pointer("/error/code") == Some(&json!(code)))
            && stderr.lines().count() == 1
    } else {
        stdout.is_empty() && stderr.starts_with("# Error\n")
    };
    if output.status.code() != Some(exit)
        || !streams
        || !stderr.contains(code)
        || !stderr.contains(fix)
    {
        return Err(format!(
            "status: {}; stdout: {stdout:?}; stderr: {stderr:?}",
            output.status
        )
        .into());
    }
    Ok(())
}
