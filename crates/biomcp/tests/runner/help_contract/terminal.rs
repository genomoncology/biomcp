//! Help is plain text only when a person reads it: a terminal, and no chosen format.
use crate::runner::{launch::Environment, transcript};
use biomcp_test_support::wait::machine_wait;
use nix::{
    poll::{PollFd, PollFlags, PollTimeout, poll},
    pty::{Winsize, openpty},
    sys::termios::{OutputFlags, SetArg, tcgetattr, tcsetattr},
};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::Read,
    os::fd::AsFd,
    process::Stdio,
    time::{Duration, Instant},
};

pub(super) fn trial() -> libtest_mimic::Trial {
    transcript::trial("schema-discovery/help-in-a-terminal", || {
        check().map_err(Into::into)
    })
}

fn check() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let page = terminal(&env, "--help")?;
    first_page(&env, &page)?;
    if terminal(&env, "help")? != page {
        return Err("help and --help print different pages".into());
    }
    let page = terminal(&env, "search trial --help")?;
    if page != terminal(&env, "help search trial")?
        || !page.contains("\nUsage:  biomcp search trial ")
    {
        return Err(format!("wrong command page:\n{page}"));
    }
    for (command, usage) in [
        ("help key ncbi", "biomcp key set ncbi"),
        ("saved show --help", "biomcp saved show"),
    ] {
        let page = terminal(&env, command)?;
        if !page.contains(&format!("Usage:  {usage}")) || page.contains('{') {
            return Err(format!("{command} is not plain text:\n{page}"));
        }
    }
    for command in ["--help", "help key ncbi", "saved show --help"] {
        let json = pipe(&env, command)?;
        if !json.starts_with("{\n  \"schema\"") {
            return Err(format!("{command} through a pipe is not JSON:\n{json}"));
        }
        for format in ["json", "md"] {
            let chosen = format!("{command} --format {format}");
            let piped = pipe(&env, &chosen)?;
            if format == "json" && piped != json {
                return Err(format!("{chosen} changes the JSON"));
            }
            same(&chosen, &terminal(&env, &chosen)?, &piped)?;
        }
    }
    // Every other command prints the same reply in a terminal.
    same("schema", &terminal(&env, "schema")?, &pipe(&env, "schema")?)?;
    for format in ["json", "md"] {
        env.config(&json!({"format": format}))
            .map_err(|e| e.to_string())?;
        let piped = pipe(&env, &format!("--help --format {format}"))?;
        same("--help", &terminal(&env, "--help")?, &piped)?;
    }
    Ok(())
}

fn first_page(env: &Environment, page: &str) -> Result<(), String> {
    // The 40th line holds the next prompt.
    if page.lines().count() > 39 || page.lines().any(|line| line.chars().count() > 80) {
        return Err(format!("the first page does not fit 80 by 40:\n{page}"));
    }
    for text in ["{", "&#10;", "hgnc", "ctgov", "openfda"] {
        if page.contains(text) {
            return Err(format!("the first page shows {text}:\n{page}"));
        }
    }
    let words: Vec<_> = page
        .lines()
        .skip_while(|line| !line.starts_with("Genes and variants"))
        .take_while(|line| !line.is_empty())
        .flat_map(|line| line.split([' ', ',']))
        .collect();
    for verb in ["search", "get"] {
        let reply: Value = serde_json::from_str(&pipe(env, &format!("help {verb}"))?)
            .map_err(|e| e.to_string())?;
        let commands = reply
            .pointer("/result/commands")
            .and_then(Value::as_array)
            .ok_or("missing commands")?;
        for entity in commands
            .iter()
            .filter_map(|command| command.pointer("/command/1")?.as_str())
        {
            if words.iter().filter(|word| **word == entity).count() != 1 {
                return Err(format!("{entity} is not listed once:\n{page}"));
            }
        }
    }
    Ok(())
}

fn same(command: &str, terminal: &str, piped: &str) -> Result<(), String> {
    if terminal == piped {
        return Ok(());
    }
    let line = terminal.lines().zip(piped.lines()).find(|(a, b)| a != b);
    Err(format!(
        "{command} changes in a terminal: {line:?}, {} and {} bytes",
        terminal.len(),
        piped.len()
    ))
}

fn words(command: &str) -> Vec<String> {
    command.split_whitespace().map(String::from).collect()
}

fn pipe(env: &Environment, command: &str) -> Result<String, String> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &words(command))
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("{command}: {output:?}"));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

/// What a terminal of 80 by 40 receives from `command`.
fn terminal(env: &Environment, command: &str) -> Result<String, String> {
    let size = Winsize {
        ws_row: 40,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pair = openpty(&size, None).map_err(|e| e.to_string())?;
    // Take the bytes as written, without the carriage return a terminal adds to each line end.
    let mut raw = tcgetattr(&pair.slave).map_err(|e| e.to_string())?;
    raw.output_flags.remove(OutputFlags::OPOST);
    tcsetattr(&pair.slave, SetArg::TCSANOW, &raw).map_err(|e| e.to_string())?;
    let screen = pair.slave.try_clone().map_err(|e| e.to_string())?;
    let mut child = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &words(command))
        .stdin(Stdio::null())
        .stdout(Stdio::from(screen))
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut master = File::from(pair.master);
    let mut bytes = Vec::new();
    let deadline = Instant::now() + machine_wait(Duration::from_secs(30));
    // This process keeps the terminal open, so nothing the child wrote is lost when it exits.
    let status = loop {
        let ended = child.try_wait().map_err(|e| e.to_string())?;
        let mut waiting = [PollFd::new(master.as_fd(), PollFlags::POLLIN)];
        if poll(&mut waiting, PollTimeout::from(20_u8)).map_err(|e| e.to_string())? > 0 {
            let mut part = [0; 4096];
            let count = master.read(&mut part).map_err(|e| e.to_string())?;
            bytes.extend(part.iter().take(count));
        } else if let Some(status) = ended {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{command} did not end"));
        }
    };
    if !status.success() {
        return Err(format!("{command}: {status}"));
    }
    String::from_utf8(bytes).map_err(|e| e.to_string())
}
