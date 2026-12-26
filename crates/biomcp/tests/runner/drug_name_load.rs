//! Many searches at once still search the typed term while a recorded name source is too slow
//! to answer, and each says partial at the unfinished lookup (1420).
use super::{
    configuration::{cached, invoke},
    launch::Environment,
    response_cases::copy_capture,
};
use serde_json::{Value, json};
use std::path::Path;

/// As many searches as the agent bench ran side by side.
const AT_ONCE: usize = 25;
// Half a second of command budget per competing process for wall-clock work. It stays below
// MyChem's 15-second source deadline, so a lookup that took the whole command would leave the
// search nothing and fail this test.
const COMMAND_SECONDS: usize = AT_ONCE / 2;
const TERM: &str = "Canonical therapy";

mod ema;
mod empty;
mod retry;
mod shared_budget;
mod stale;

pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    let mut trials = vec![
        super::transcript::trial(
            "drug-name-search/slow-lookup-stays-complete-at-once",
            || at_once().map_err(Into::into),
        ),
        stale::trial(),
        ema::trial(),
    ];
    trials.extend(empty::trials());
    trials.extend(retry::trials());
    trials.extend(shared_budget::trials());
    trials
}

fn at_once() -> Result<(), String> {
    let replay_env = Environment::new().map_err(|e| e.to_string())?;
    let recordings = replay_env.root().join("replay");
    // Inject a replay-only delay past the lookup's share of the command. The
    // search still has to complete on the typed term with all enrichment intact.
    copy_capture("search/drug-names-budget", &recordings, |source, reply| {
        if source == "mychem"
            && reply
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| url.contains("q=%22Canonical%20therapy%22"))
            && let Some(delay) = reply.pointer_mut("/exchanges/0/delay_ms")
        {
            *delay = json!(COMMAND_SECONDS * 1_000);
        }
    })
    .map_err(|e| e.to_string())?;
    std::thread::scope(|scope| {
        let searches: Vec<_> = (0..AT_ONCE)
            .map(|index| {
                let recordings = recordings.as_path();
                let entity = if index % 5 == 4 { "article" } else { "trial" };
                scope.spawn(move || search(entity, recordings))
            })
            .collect();
        searches
            .into_iter()
            .try_for_each(|search| search.join().map_err(|_| "a search panicked".to_owned())?)
    })
}

/// One process with its own cache, as each bench agent had.
fn search(entity: &str, recordings: &Path) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({
        "command_timeout_seconds": COMMAND_SECONDS,
        "source_data_max_age_days": 1_000_000
    }))
    .map_err(|e| e.to_string())?;
    let args = cached(
        &["search", entity, TERM],
        &env.root().join("case"),
        Some(recordings),
    );
    let reply = invoke(&env, args, 0)?;
    let unwidened = reply
        .pointer("/sources/0/notices/0/names")
        .is_some_and(|names| names == &json!([TERM]));
    let at_lookup = reply
        .get("incomplete")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("source") == Some(&json!("mychem")))
        });
    if reply.get("status") != Some(&json!("partial"))
        || !at_lookup
        || reply.pointer("/sources/0/state") != Some(&json!("skipped"))
        || reply.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || !unwidened
        || reply.pointer("/page/total") != Some(&Value::from(1))
    {
        return Err(format!(
            "search {entity} was not partial at the lookup and unwidened: {reply}"
        ));
    }
    Ok(())
}
