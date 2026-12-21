//! One CLI trial so a resolver change reports the whole set of disagreements.
//! Each line holds the literal argv (including source, omitted for default),
//! its fixture owner and the identity assertions, independent of the YAML verdict.
use super::{
    Step, assertions, drug_approvals::openfda_names, drug_label, launch, network_stub::Stub,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

type Checks = BTreeMap<String, Value>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    ticket: u16,
    case: String,
    run: Vec<String>,
    expect: Checks,
    #[serde(default)]
    exit: i32,
    wrong: Option<Wrong>,
    private_recording: Option<String>,
}

// A known discrepancy excuses only the observed answer, never a broken replay.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wrong {
    reason: String,
    exit: i32,
    observed: Checks,
}

pub(super) fn trial() -> libtest_mimic::Trial {
    super::transcript_trial("drug-name-get/resolution-table", || {
        let mut failures = Vec::new();
        let mut checked = 0;
        let private = std::env::var_os("BIOMCP_DRUG_RECORDINGS");
        let root = private.as_deref().map(Path::new);
        let mut counts = Vec::new();
        for (index, line) in include_str!("drug_names.jsonl").lines().enumerate() {
            let result = serde_json::from_str::<Row>(line)
                .map_err(|e| e.to_string())
                .and_then(|row| {
                    replay(&row, root, index + 1, &mut counts)
                        .map_err(|e| format!("{} {:?} ({}): {e}", row.ticket, row.run, row.case))
                });
            match result {
                Ok(true) => checked += 1,
                Ok(false) => (),
                Err(error) => failures.push(format!("line {}: {error}", index + 1)),
            }
        }
        if let Some(root) = root {
            fs::write(
                root.join("counts.json"),
                serde_json::to_vec_pretty(&counts).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        }
        if checked == 0 {
            failures.push("no recorded names checked".into());
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("\n").into())
        }
    })
}

fn fixture(case: &str) -> Result<(launch::Environment, Stub), String> {
    match case {
        "biologic-suffix" => drug_label::environment(drug_label::biologic_suffix_stub()?),
        "openfda-only" => openfda_names::khondaya_stub(),
        "generic-products" => openfda_names::generic_stub(),
        _ => Err(format!("unknown stub {case}")),
    }
}

fn replay(
    row: &Row,
    root: Option<&Path>,
    line: usize,
    counts: &mut Vec<Value>,
) -> Result<bool, String> {
    let Some(root) = root else {
        return check(row, None, &[]);
    };
    let folder = root.join(line.to_string());
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wire = temp.path().join("requests.jsonl");
    let observe = ["--observe".into(), wire.to_string_lossy().into_owned()];
    let result = check(row, Some(&folder), &observe);
    let mut requests = BTreeMap::<String, usize>::new();
    if wire.exists() {
        for event in fs::read_to_string(&wire)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let item: Value = serde_json::from_str(event).map_err(|e| e.to_string())?;
            if item.get("error").is_some() {
                return Err("incomplete observation log".into());
            }
            if let Some(source) = item.get("source").and_then(Value::as_str)
                && item.get("cached").and_then(Value::as_bool) != Some(true)
            {
                *requests.entry(source.into()).or_default() += 1;
            }
        }
    } else {
        result?;
        return Err("missing request log".into());
    }
    counts.push(
        json!({"line": line, "run": row.run, "requests": requests, "wrong": row.wrong.is_some()}),
    );
    result
}

fn check(row: &Row, folder: Option<&Path>, observe: &[String]) -> Result<bool, String> {
    if row.expect.is_empty() || row.run.is_empty() || row.ticket == 0 {
        return Err("missing command, ticket or expected answer".into());
    }
    if let Some(reason) = &row.private_recording {
        if reason.trim().is_empty() || !row.case.is_empty() {
            return Err("a private capture needs a reason and no public case".into());
        }
        let Some(folder) = folder else {
            return Ok(false);
        };
        let command = fs::read(folder.join("command.json")).map_err(|e| e.to_string())?;
        if serde_json::from_slice::<Vec<String>>(&command).map_err(|e| e.to_string())? != row.run {
            return Err("private recording belongs to another command".into());
        }
        let env = launch::Environment::new().map_err(|e| e.to_string())?;
        // The live clock includes parsing and scheduling. A separate fixture
        // models requests unfinished at the deadline, preserving the raw capture.
        let capture = if folder.join("deadline.md").is_file() {
            "deadline"
        } else {
            "replies"
        };
        let globals = env.globals(Some(&folder.join(capture)), false);
        if row.run.iter().any(|word| word == "ddinter") {
            super::trial_get::command(&env, &["sync".into(), "ddinter".into()], &globals, 0)?;
        }
        let args = launch::arguments(&row.run, &[globals.as_slice(), observe].concat());
        let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
        let output = super::execution::output(&mut command, None)?;
        let matched = verdict(row, output.status.code(), &output.stdout)?;
        if !row.run.iter().any(|word| word == "ddinter") {
            let live = fs::read(folder.join("stdout.json")).map_err(|e| e.to_string())?;
            if identity(&live)? != identity(&output.stdout)? {
                return Err("replay differs from live status, record order or search names".into());
            }
        }
        return Ok(matched);
    }
    if row.case == "expired-mychem" {
        let (reply, exit) = super::protocol::with_expired_mychem(&row.run, observe)?;
        let bytes = serde_json::to_vec(&reply).map_err(|e| e.to_string())?;
        // A stale hit can be partial, an unread miss failed (1087).
        return verdict(row, exit, &bytes);
    }
    if let Some(stub) = row.case.strip_prefix("stub/") {
        let (env, server) = fixture(stub)?;
        let result = compare(row, &env, &[], observe);
        server.finish()?;
        return result;
    }
    let cases = launch::fixtures().join("cases");
    let case = super::read_case(&cases.join(format!("{}.yaml", row.case)))?;
    let env = launch::Environment::new().map_err(|e| e.to_string())?;
    env.case_config(&case).map_err(|e| e.to_string())?;
    if row.run.iter().any(|word| word == "--offline") {
        return compare(row, &env, &[], observe);
    }
    let replay = super::response_cases::replay(&env, case.replay.as_deref(), case.cache_acquired)?;
    let globals = env.globals(replay.as_deref(), false);
    if replay.is_none() {
        return Err("no offline fixture".into());
    }
    for step in case.steps {
        if let Some(args) = step.run {
            if args == row.run {
                break;
            }
            if args.first().is_some_and(|s| s == "sync") {
                super::trial_get::command(&env, &args, &globals, step.exit)?;
            }
        }
    }
    compare(row, &env, &globals, observe)
}

// Keep the actual projection private. In particular, a unique source list
// alone cannot detect widening a combination to an unrelated ingredient.
fn identity(bytes: &[u8]) -> Result<Value, String> {
    let reply: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let items = reply
        .pointer("/result/items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| item.get("id"))
        .collect::<Vec<_>>();
    let names = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|source| {
            source
                .get("notices")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .filter_map(|notice| notice.get("names"))
        .collect::<Vec<_>>();
    Ok(json!([
        reply.get("status"),
        reply.pointer("/result/header/id"),
        reply.pointer("/result/identity/id"),
        reply.pointer("/page/total"),
        items,
        names
    ]))
}

fn compare(
    row: &Row,
    env: &launch::Environment,
    globals: &[String],
    observe: &[String],
) -> Result<bool, String> {
    let args = launch::arguments(&row.run, &[globals, observe].concat());
    let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
    let output = super::execution::output(&mut command, None)?;
    verdict(row, output.status.code(), &output.stdout)
}

fn verdict(row: &Row, actual: Option<i32>, stdout: &[u8]) -> Result<bool, String> {
    let matches = |exit, checks: &Checks| -> Result<(), String> {
        if row.case != "expired-mychem" && actual != Some(exit) {
            return Err(format!("expected exit {exit}, got {actual:?}"));
        }
        let step: Step = serde_json::from_value(json!({"run":row.run,"expect":checks}))
            .map_err(|e| e.to_string())?;
        assertions::check(stdout, &step, &assertions::prepare(&step)?)
    };
    match (matches(row.exit, &row.expect), &row.wrong) {
        (Ok(()), Some(_)) => Err("now correct, remove wrong mark".into()),
        (Err(_), Some(wrong)) if !wrong.reason.trim().is_empty() && !wrong.observed.is_empty() => {
            matches(wrong.exit, &wrong.observed).map(|()| true)
        }
        (result, _) => result.map(|()| true),
    }
}
