//! Run every published help example, page by page, from a clean store.
//!
//! Each command page's examples run in order in a fresh home with no keys and no store, so an
//! example passes only with the setup that the page itself shows before it, such as
//! `saved list add` before `saved delete` or `sync gtr` before a GTR search.
//!
//! By default the pages replay the saved replies in `tests/replies/help-examples`, so no source
//! outage can fail the docs check. `BIOMCP_HELP_EXAMPLES=live` runs them against the live sources
//! (the nightly live check), and `BIOMCP_HELP_EXAMPLES=record` runs them live and saves their
//! replies (`make help-examples-record`, which then trims the large bundles).
use super::launch;
use libtest_mimic::Trial;
use reply::{Failure, bundles, run, unsynced};

mod recording;
mod reply;
use serde_json::Value;
use std::path::Path;

/// Pages run side by side; this bounds how many publishers see a live run at once.
const PARALLEL_PAGES: usize = 4;
/// A command page's words and its examples, in the order the page shows them.
type Page = (String, Vec<Vec<String>>);
/// Keyless publisher rate limits reset within seconds; wait this long before a retry.
const RETRY_PAUSE: std::time::Duration = std::time::Duration::from_secs(20);
const SAVED_REPLIES: &str = "replies/help-examples";
const REFRESH: &str = "make help-examples-record";
/// A recording downloads whole bundles, such as GTR's 176 MiB XML release, on a busy machine.
const RECORD_SECONDS: u64 = 1800;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Replay,
    Live,
    Record,
}

pub(super) fn trial() -> Trial {
    Trial::test("schema-discovery/help-examples", || {
        check().map_err(Into::into)
    })
    .with_ignored_flag(true)
}

#[expect(
    clippy::disallowed_methods,
    reason = "The live and recording runs are selected only by an explicit job variable"
)]
fn mode() -> Result<Mode, String> {
    match std::env::var("BIOMCP_HELP_EXAMPLES").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("replay") => Ok(Mode::Replay),
        Ok("live") => Ok(Mode::Live),
        Ok("record") => Ok(Mode::Record),
        _ => Err("BIOMCP_HELP_EXAMPLES must be replay, live or record".into()),
    }
}

fn check() -> Result<(), String> {
    let mode = mode()?;
    let pages = pages()?;
    let (mut failures, keyed) = match mode {
        Mode::Record => recording::record(&pages),
        Mode::Live => run_pages(&pages, |page, examples| {
            run_page(page, examples, Replies::Live)
        }),
        Mode::Replay => {
            let saved = launch::fixtures().join(SAVED_REPLIES);
            run_pages(&pages, |page, examples| {
                run_page(page, examples, Replies::Saved(&saved))
            })
        }
    };
    failures.sort();
    if !keyed.is_empty() {
        use std::io::Write as _;
        let _ = writeln!(
            std::io::stdout().lock(),
            "help examples not checked here, each with its reason:\n{}",
            keyed.join("\n")
        );
    }
    if mode == Mode::Live {
        // The nightly live check reports these lines, one per failed example.
        use std::io::Write as _;
        let mut out = std::io::stdout().lock();
        for failure in &failures {
            let _ = writeln!(
                out,
                "FAIL {}",
                failure.split_whitespace().collect::<Vec<_>>().join(" ")
            );
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Every help page with examples: the published catalog's, then saved help's.
fn pages() -> Result<Vec<Page>, String> {
    let catalog = std::fs::read(launch::checkout().join("../../site/src/data/help.json"))
        .map_err(|error| error.to_string())?;
    let catalog: Value = serde_json::from_slice(&catalog).map_err(|error| error.to_string())?;
    let mut pages = pages_of(&catalog)?;
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    let saved = match run(&env, &["help".into(), "saved".into()], &[]) {
        Ok(saved) => saved,
        Err(Failure::NotRun(reason, _)) => return Err(format!("saved help was refused: {reason}")),
        Err(Failure::Other(error, _)) => return Err(error),
        Err(Failure::Missing(_) | Failure::Unsaved(_)) => {
            return Err("saved help asked a source".into());
        }
    };
    pages.extend(pages_of(
        saved.get("result").ok_or("saved help has no result")?,
    )?);
    pages.retain(|(_, examples)| !examples.is_empty());
    if pages.is_empty() {
        return Err("the help catalog contains no runnable examples".into());
    }
    Ok(pages)
}

/// What one page leaves: its failures, its key refusals, and a recording's folder.
type Outcome = (Vec<String>, Vec<String>, Option<tempfile::TempDir>);

/// Deal the pages round-robin to a fixed set of workers; each returns its own findings.
fn run_pages_keeping(
    pages: &[Page],
    each: impl Fn(&str, &[Vec<String>]) -> Outcome + Sync,
) -> Outcomes {
    // The harness sees the whole catalog as one trial, so it cannot limit this pool.
    let width = std::env::var("BIOMCP_JOB_WORKERS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(PARALLEL_PAGES)
        .clamp(1, PARALLEL_PAGES);
    std::thread::scope(|scope| {
        let each = &each;
        let workers: Vec<_> = (0..width)
            .map(|worker| {
                let share: Vec<&Page> = pages.iter().skip(worker).step_by(width).collect();
                scope.spawn(move || {
                    let mut found = (Vec::new(), Vec::new(), Vec::new());
                    for (page, examples) in share {
                        let (failed, keyed, kept) = each(page, examples);
                        found.0.extend(failed);
                        found.1.extend(keyed);
                        found.2.extend(kept);
                    }
                    found
                })
            })
            .collect();
        let mut found = (Vec::new(), Vec::new(), Vec::new());
        for worker in workers {
            match worker.join() {
                Ok((failed, keyed, kept)) => {
                    found.0.extend(failed);
                    found.1.extend(keyed);
                    found.2.extend(kept);
                }
                Err(_) => found.0.push("a help-example worker stopped".to_owned()),
            }
        }
        found
    })
}

/// All pages' failures, key refusals and recording folders.
type Outcomes = (Vec<String>, Vec<String>, Vec<tempfile::TempDir>);

fn run_pages(
    pages: &[Page],
    each: impl Fn(&str, &[Vec<String>]) -> (Vec<String>, Vec<String>) + Sync,
) -> (Vec<String>, Vec<String>) {
    let (failures, keyed, _) = run_pages_keeping(pages, |page, examples| {
        let (failed, keyed) = each(page, examples);
        (failed, keyed, None)
    });
    (failures, keyed)
}

/// Where a page's source replies come from.
#[derive(Clone, Copy)]
enum Replies<'a> {
    Live,
    Saved(&'a Path),
    /// A scratch folder that a live run records into, one subfolder per example.
    Recording(&'a Path),
}

impl Replies<'_> {
    fn globals(self, env: &launch::Environment, step: &str) -> Vec<String> {
        match self {
            Self::Live => Vec::new(),
            Self::Saved(folder) => env.globals(Some(folder), false),
            Self::Recording(folder) => {
                vec![
                    "--record".into(),
                    folder.join(step).to_string_lossy().into(),
                ]
            }
        }
    }
}

/// Run one page's examples in order in a clean environment; return failures and key refusals.
fn run_page(
    page: &str,
    examples: &[Vec<String>],
    replies: Replies<'_>,
) -> (Vec<String>, Vec<String>) {
    let mut failures = Vec::new();
    let mut keyed = Vec::new();
    let env = match launch::Environment::new() {
        Ok(env) => env,
        Err(error) => return (vec![format!("help {page}: {error}")], keyed),
    };
    if let Replies::Recording(folder) = replies {
        let config = serde_json::json!({
            "command_timeout_seconds": RECORD_SECONDS,
            "sync_timeout_seconds": RECORD_SECONDS,
        });
        if let Err(error) = std::fs::create_dir_all(folder).and_then(|()| env.config(&config)) {
            return (vec![format!("help {page}: {error}")], keyed);
        }
    }
    let live = matches!(replies, Replies::Live);
    for (index, example) in examples.iter().enumerate() {
        let shown = format!("help {page}: biomcp {}", example.join(" "));
        let globals = replies.globals(&env, &format!("{index:03}"));
        let mut outcome = run(&env, example, &globals);
        if !live && let Some(sources) = unsynced(&outcome) {
            // A recorded or replayed read does not download a missing bundle as a live read
            // does, so sync the failed sources' bundles, then run the example again.
            for (step, bundle) in sources
                .iter()
                .flat_map(|source| bundles(source))
                .enumerate()
            {
                let globals = replies.globals(&env, &format!("{index:03}-sync-{step}"));
                let _ = run(&env, &["sync".into(), bundle], &globals);
            }
            let globals = replies.globals(&env, &format!("{index:03}-again"));
            outcome = run(&env, example, &globals);
        }
        // Live, two retries absorb a publisher's passing outage, slowness or keyless rate limit;
        // a recording retries its whole page instead.
        for _ in 0..if live { 2 } else { 0 } {
            match &outcome {
                Err(Failure::Other(..)) => {}
                Err(Failure::NotRun(reason, _)) if reason != "no-key" => {}
                _ => break,
            }
            std::thread::sleep(RETRY_PAUSE);
            outcome = run(&env, example, &globals);
        }
        match outcome {
            Err(Failure::Unsaved(sources)) => keyed.push(format!(
                "{shown}: {sources}: source does not allow saved replies; the nightly live check \
                 runs it"
            )),
            Err(Failure::Missing(_)) => failures.push(format!(
                "{shown}: no saved reply for this example; refresh them with `{REFRESH}`"
            )),
            Ok(reply) if reply.get("status").and_then(Value::as_str) == Some("absent") => {
                failures.push(format!("{shown} returned absent"));
            }
            Ok(_) => {}
            // A missing key, or live a keyless rate limit, is a condition of the run; a live
            // publisher that still did not answer in time is an outage the nightly check reports.
            Err(Failure::NotRun(reason, _))
                if reason == "no-key" || (live && reason == "rate-limited") =>
            {
                keyed.push(format!("{shown} ({reason})"));
            }
            Err(Failure::NotRun(_, sources)) => failures.push(format!("{shown}: {sources}")),
            Err(Failure::Other(error, _)) => failures.push(format!("{shown}: {error}")),
        }
    }
    (failures, keyed)
}

fn pages_of(help: &Value) -> Result<Vec<Page>, String> {
    let commands = help
        .get("commands")
        .and_then(Value::as_array)
        .ok_or("missing help commands")?;
    commands
        .iter()
        .map(|command| {
            let words: Vec<&str> = command
                .get("command")
                .and_then(Value::as_array)
                .map(|words| words.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let examples = match command.get("examples") {
                Some(calls) => serde_json::from_value(calls.clone()).map_err(|e| e.to_string())?,
                None => Vec::new(),
            };
            Ok((words.join(" "), examples))
        })
        .collect()
}
