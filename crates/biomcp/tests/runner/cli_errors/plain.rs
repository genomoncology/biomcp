//! What a person reads when a command fails: one line that says what to type.
use super::{Check, Environment, trial};
use libtest_mimic::Trial;
use serde_json::Value;

/// A command, its exit status and the whole line it prints on standard error.
const LINES: &[(&str, &[&str], i32, &str)] = &[
    (
        "missing-id",
        &["get", "gene"],
        2,
        "biomcp: usage.arguments: get gene needs a gene symbol or ID, for example: biomcp get gene BRAF. Try biomcp help get gene.",
    ),
    // The next command is a search, and the get is what refused (1665).
    (
        "cell-line-name",
        &["get", "cell-line", "HeLa"],
        2,
        "biomcp: usage.arguments: get cell-line needs an accession, such as CVCL_0030; search cell-line finds it by name. Try biomcp search cell-line HeLa.",
    ),
    (
        "communication-name",
        &["get", "drug", "warfarin", "--source", "fda-dsc"],
        2,
        "biomcp: usage.arguments: get drug --source fda-dsc needs a communication's UUID; search drug --source fda-dsc finds it by drug name. Try biomcp search drug warfarin --source fda-dsc.",
    ),
    (
        "missing-source",
        &["get", "pgx"],
        2,
        "biomcp: usage.arguments: get pgx needs --source with one of cpic, clinpgx. Try biomcp help get pgx.",
    ),
    (
        "removed-target",
        &["search", "drug", "--target", "BRAF"],
        2,
        "biomcp: usage.retired: BioMCP 1.0 removed --target. Use get protein BRAF chembl to list drugs that act on a protein. Try biomcp get protein BRAF chembl.",
    ),
    (
        "removed-gene-drugs",
        &["gene", "drugs", "EGFR"],
        2,
        "biomcp: usage.retired: BioMCP 1.0 removed gene drugs. Use get protein EGFR chembl to list drugs that act on a protein. Try biomcp get protein EGFR chembl.",
    ),
    (
        "renamed-option",
        &["search", "trial", "--date-from", "2026"],
        2,
        "biomcp: usage.retired: BioMCP 1.0 renamed this. Use --updated-since. Run biomcp help for accepted commands and options.",
    ),
    (
        "saved-list",
        &["saved", "list"],
        2,
        "biomcp: usage.arguments: biomcp saved list is not a command. The saved commands are show, changed, export, note, delete, list add, list remove. Try biomcp saved show.",
    ),
    (
        "saved-word",
        &["saved", "serch"],
        2,
        "biomcp: usage.arguments: biomcp saved serch is not a command. The saved commands are show, changed, export, note, delete, list add, list remove. Try biomcp help saved.",
    ),
    (
        "saved-alone",
        &["saved"],
        2,
        "biomcp: usage.arguments: biomcp saved needs one of its commands: show, changed, export, note, delete, list add, list remove. Try biomcp help saved.",
    ),
    (
        "saved-incomplete",
        &["saved", "note"],
        2,
        "biomcp: usage.arguments: the command is incomplete, or part of it is not accepted. Try biomcp help saved.",
    ),
    (
        "sources-off",
        &["get", "gene", "BRAF", "--disable-sources", "open"],
        4,
        "biomcp: disabled: Every source this command needs is turned off: hgnc. Leave out --disable-sources, or change disable_sources in the config file.",
    ),
];

/// Text the Markdown view of the same failures shows, before its own escapes.
const VIEWS: &[(&str, &[&str], &str)] = &[
    (
        "missing-id",
        &["get", "gene"],
        "get gene needs a gene symbol or ID, for example: biomcp get gene BRAF",
    ),
    (
        "sources-off",
        &["get", "gene", "BRAF", "--disable-sources", "open"],
        "Every source this command needs is turned off: hgnc.",
    ),
];

pub(super) fn trials() -> Vec<Trial> {
    let mut trials: Vec<_> = LINES
        .iter()
        .map(|&(name, args, exit, line)| {
            trial(format!("cli-errors/plain-{name}"), move || {
                let output = run(args)?;
                let stderr = String::from_utf8(output.stderr)?;
                // The full reply stays on standard output for agents.
                serde_json::from_slice::<Value>(&output.stdout)?;
                if output.status.code() == Some(exit) && stderr == format!("{line}\n") {
                    return Ok(());
                }
                Err(format!(
                    "exit {}\nexpected: {line}\nprinted:  {stderr}",
                    output.status
                )
                .into())
            })
        })
        .collect();
    trials.extend(VIEWS.iter().map(|&(name, args, text)| {
        trial(format!("cli-errors/plain-{name}-md"), move || {
            let args: Vec<_> = args.iter().copied().chain(["--format", "md"]).collect();
            let output = run(&args)?;
            let stderr = String::from_utf8(output.stderr)?;
            if output.stdout.is_empty() && stderr.contains(text) {
                return Ok(());
            }
            Err(format!("expected {text:?} in the Markdown view: {stderr}").into())
        })
    }));
    trials.push(trial("cli-errors/plain-hides-a-pasted-value", pasted_value));
    trials
}

pub(super) fn run(args: &[&str]) -> Result<std::process::Output, libtest_mimic::Failed> {
    let args: Vec<_> = args.iter().map(|word| (*word).to_owned()).collect();
    Ok(Environment::new()?
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()?)
}

/// A pasted key is not repeated, alone or after a word that is not a saved command.
fn pasted_value() -> Check {
    for args in [
        &["saved", "key=abc/123"][..],
        &["saved", "pasted-abc-123"],
        &["saved", "list", "sk-abc123"],
        &["saved", "set-key", "abcdefgh"],
    ] {
        let output = run(args)?;
        let text = [output.stdout, output.stderr].concat();
        let text = String::from_utf8(text)?;
        if output.status.code() != Some(2)
            || text.contains("abc")
            || !text.contains("show, changed")
        {
            return Err(format!("expected the commands without the pasted value: {text}").into());
        }
    }
    Ok(())
}
