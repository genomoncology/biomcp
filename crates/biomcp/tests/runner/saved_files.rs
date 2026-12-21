//! Every checked-in saved.sqlite opens with this build and exports its checked-in JSON
//! (sdlc/planning/saved-work.md, Compatibility 1). BIOMCP_WRITE_SAVED_FIXTURE=DIR first
//! writes this build's file and export under DIR/<version>/ from real commands.
use super::launch::{Environment, fixtures};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::Value;
use std::{fs, path::Path, path::PathBuf};

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("saved-work/checked-in-files-export", || {
            exports().map_err(Into::into)
        }),
        transcript_trial("saved-work/export-database-access", || {
            export_database_access().map_err(Into::into)
        }),
        transcript_trial("saved-work/data-folder-shared-with-cache", || {
            shared_folder().map_err(Into::into)
        }),
        transcript_trial("saved-work/changed-two-recorded-days", || {
            two_days().map_err(Into::into)
        }),
    ]
}

fn export_database_access() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let database = saved_file(&env);
    let empty: Value = serde_json::from_slice(&run(&env, &["saved", "export"])?)
        .map_err(|error| error.to_string())?;
    if empty.get("status").and_then(Value::as_str) != Some("complete")
        || empty.get("result") != Some(&serde_json::json!({}))
        || database.exists()
    {
        return Err(format!(
            "missing database should export empty without creating a file: {empty}"
        ));
    }
    run(
        &env,
        &["saved", "list", "add", "genes", "--entity", "gene", "BRAF"],
    )?;
    let before = run(&env, &["saved", "export"])?;
    let readable: Value = serde_json::from_slice(&before).map_err(|error| error.to_string())?;
    if readable.pointer("/result/lists/0/items/0/ref/id") != Some(&Value::from("BRAF")) {
        return Err(format!("readable database lost its list: {readable}"));
    }
    #[cfg(unix)]
    check_denied_export(&env, &database, &before).map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(unix)]
fn check_denied_export(env: &Environment, database: &Path, before: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let folder = database
        .parent()
        .ok_or_else(|| std::io::Error::other("no data folder"))?;
    let permissions = fs::metadata(folder)?.permissions();
    let args = ["saved", "export"].map(String::from);
    let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
    fs::set_permissions(folder, fs::Permissions::from_mode(0o600))?;
    let denied = if database.try_exists().is_err() {
        let output = command.output();
        fs::set_permissions(folder, permissions)?;
        output?
    } else {
        // A privileged runner can traverse this directory. A symlink loop still fails inspection.
        fs::set_permissions(folder, permissions)?;
        let loop_path = env.root().join("uninspectable");
        symlink(&loop_path, &loop_path)?;
        command.env("XDG_DATA_HOME", loop_path).output()?
    };
    let after = run(env, &["saved", "export"]).map_err(std::io::Error::other)?;
    let reply: Value = serde_json::from_slice(&denied.stdout)?;
    if after != before {
        return Err(std::io::Error::other(
            "restored database changed its export",
        ));
    }
    if denied.status.code() != Some(5)
        || reply.pointer("/error/code") != Some(&Value::from("local.failure"))
    {
        return Err(std::io::Error::other(format!(
            "readable and restored exports have one list; inaccessible export exited {:?}: {reply}",
            denied.status.code()
        )));
    }
    Ok(())
}

/// Where the product resolves saved.sqlite inside an isolated test environment.
pub(super) fn saved_file(env: &Environment) -> PathBuf {
    if cfg!(windows) {
        env.root().join("config/biomcp/saved.sqlite")
    } else {
        env.root().join("home/.local/share/biomcp/saved.sqlite")
    }
}

pub(super) fn run(env: &Environment, args: &[&str]) -> Result<Vec<u8>, String> {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stdout)
        ));
    }
    Ok(output.stdout)
}

#[expect(
    clippy::disallowed_methods,
    reason = "The fixture writer is selected only by an explicit job variable"
)]
fn requested_output() -> Option<PathBuf> {
    std::env::var_os("BIOMCP_WRITE_SAVED_FIXTURE").map(PathBuf::from)
}

/// Build this release's file through the commands a user runs.
fn write(out: &Path) -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let replay = fixtures().join("replies/trial/condition");
    let mut search = vec![
        "search",
        "trial",
        "--condition",
        "melanoma",
        "--save-as",
        "melanoma-trials",
    ];
    let globals = env.globals(Some(replay.as_path()), false);
    search.extend(globals.iter().map(String::as_str));
    run(&env, &search)?;
    let mut check = vec!["saved", "changed", "melanoma-trials"];
    check.extend(globals.iter().map(String::as_str));
    run(&env, &check)?;
    run(
        &env,
        &[
            "saved",
            "list",
            "add",
            "melanoma-picks",
            "--entity",
            "trial",
            "--note",
            "Recruiting in the US",
            "NCT04631731",
            "NCT05355701",
        ],
    )?;
    run(
        &env,
        &[
            "saved",
            "list",
            "add",
            "braf-genes",
            "--entity",
            "gene",
            "BRAF",
            "NRAS",
        ],
    )?;
    for note in [
        &[
            "saved",
            "note",
            "melanoma-trials",
            "Recheck before the tumor board",
        ][..],
        &[
            "saved",
            "note",
            "braf-genes",
            "--item",
            "BRAF",
            "V600E first",
        ],
        &["saved", "note", "--project", "default", "Melanoma work"],
    ] {
        run(&env, note)?;
    }
    let folder = out.join(env!("CARGO_PKG_VERSION"));
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    fs::copy(saved_file(&env), folder.join("saved.sqlite")).map_err(|error| error.to_string())?;
    let export: Value = serde_json::from_slice(&run(&env, &["saved", "export"])?)
        .map_err(|error| error.to_string())?;
    let mut text = serde_json::to_string_pretty(&export).map_err(|error| error.to_string())?;
    text.push('\n');
    fs::write(folder.join("export.json"), text).map_err(|error| error.to_string())
}

fn exports() -> Result<(), String> {
    if let Some(out) = requested_output() {
        write(&out)?;
    }
    let root = fixtures().join("fixtures/saved");
    let mut folders: Vec<PathBuf> = fs::read_dir(&root)
        .map_err(|error| format!("{}: {error}", root.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|error| error.to_string())?;
    folders.sort();
    if folders.is_empty() {
        return Err("no checked-in saved files".into());
    }
    for folder in folders {
        let env = Environment::new().map_err(|error| error.to_string())?;
        let target = saved_file(&env);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::copy(folder.join("saved.sqlite"), &target).map_err(|error| error.to_string())?;
        let actual: Value = serde_json::from_slice(&run(&env, &["saved", "export"])?)
            .map_err(|error| error.to_string())?;
        let expected: Value = serde_json::from_str(
            &fs::read_to_string(folder.join("export.json")).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        if actual != expected {
            return Err(format!(
                "{}: export differs\nactual: {actual}\nexpected: {expected}",
                folder.display()
            ));
        }
    }
    Ok(())
}

/// With the data folder set to the cache folder, store clean still keeps saved.sqlite.
fn shared_folder() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let cache = env.root().join("cache");
    let run_shared = |args: &[&str]| -> Result<Value, String> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let output = env
            .command(env!("CARGO_BIN_EXE_biomcp"), &args)
            .env("XDG_DATA_HOME", &cache)
            .env("APPDATA", &cache)
            .output()
            .map_err(|error| error.to_string())?;
        if !output.status.success() {
            return Err(format!(
                "{args:?} failed: {}",
                String::from_utf8_lossy(&output.stdout)
            ));
        }
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
    };
    let saved = cache.join("biomcp/saved.sqlite");
    run_shared(&["saved", "delete", "--all"])?;
    run_shared(&["saved", "show"])?;
    if saved.exists() {
        return Err("reads and an empty delete created saved.sqlite".into());
    }
    run_shared(&[
        "saved",
        "list",
        "add",
        "braf-genes",
        "--entity",
        "gene",
        "BRAF",
    ])?;
    if !saved.exists() {
        return Err("saved.sqlite is not in the shared cache folder".into());
    }
    run_shared(&["store", "clean"])?;
    let shown = run_shared(&["saved", "show", "braf-genes"])?;
    if !saved.exists()
        || shown.pointer("/result/lists/0/items/0/ref/id") != Some(&Value::from("BRAF"))
    {
        return Err(format!("store clean lost the list: {shown}"));
    }
    Ok(())
}

/// One saved-changed call against a replay folder: its exit code and reply.
fn changed(env: &Environment, name: &str, replay: &Path) -> Result<(i32, Value), String> {
    let mut args = vec!["saved".to_owned(), "changed".to_owned()];
    if !name.is_empty() {
        args.push(name.to_owned());
    }
    args.extend(env.globals(Some(replay), false));
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|error| error.to_string())?;
    let reply = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    Ok((output.status.code().unwrap_or(-1), reply))
}

/// Move the last check back past the once-an-hour floor, as time passing would.
fn age(env: &Environment, sql: &str) -> Result<(), String> {
    let connection =
        rusqlite::Connection::open(saved_file(env)).map_err(|error| error.to_string())?;
    connection
        .execute_batch(&format!(
            "UPDATE saved_search SET checked=checked-{}; {sql}",
            3_601
        ))
        .map_err(|error| error.to_string())
}

fn ids(report: &Value, field: &str) -> Vec<String> {
    let mut ids: Vec<String> = report
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|reference| reference.get("id")?.as_str().map(str::to_owned))
        .collect();
    ids.sort();
    ids
}

fn expect_state<'a>(reply: &'a Value, state: &str) -> Result<&'a Value, String> {
    let report = reply
        .pointer("/result/changes/0")
        .ok_or_else(|| format!("no change report: {reply}"))?;
    if report.get("state") != Some(&Value::from(state)) {
        return Err(format!("expected {state}: {reply}"));
    }
    Ok(report)
}

/// The hand-counted IDs of one report field, sorted.
fn hand(count: &Value, field: &str) -> Vec<String> {
    let mut ids: Vec<String> = count
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_str().map(str::to_owned))
        .collect();
    ids.sort();
    ids
}

fn save(env: &Environment, words: &[String], name: &str, replay: &Path) -> Result<(), String> {
    let mut args = words.to_vec();
    args.extend(["--save-as".into(), name.into()]);
    args.extend(env.globals(Some(replay), false));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run(env, &args).map(|_| ())
}

/// Two recorded days of one trial search: the report equals the hand count in
/// tests/replies/saved/changed/hand-count.json, inside the floor nothing runs, a snapshot
/// under another row schema rebaselines, and one failing search keeps the others' reports.
fn two_days() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let folder = fixtures().join("replies/saved/changed");
    let count: Value = serde_json::from_str(
        &fs::read_to_string(folder.join("hand-count.json")).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    let (day1, day2) = (folder.join("day1"), folder.join("day2"));
    let words: Vec<String> = count
        .get("args")
        .and_then(Value::as_array)
        .ok_or("hand count names no search words")?
        .iter()
        .filter_map(|word| word.as_str().map(str::to_owned))
        .collect();
    save(&env, &words, "watched", &day1)?;
    let (_, first) = changed(&env, "watched", &day1)?;
    let report = expect_state(&first, "first")?;
    if report.pointer("/to/total") != count.get("day1_total") {
        return Err(format!(
            "day one total differs from the hand count: {first}"
        ));
    }
    // Nothing is due, so an empty replay folder, which answers no request, is never read.
    let empty = env.root().join("no-replies");
    fs::create_dir_all(&empty).map_err(|error| error.to_string())?;
    let (code, not_due) = changed(&env, "watched", &empty)?;
    expect_state(&not_due, "not_due")?;
    if code != 0 {
        return Err(format!("not_due exited {code}"));
    }
    age(&env, "")?;
    let (_, second) = changed(&env, "watched", &day2)?;
    let report = expect_state(&second, "changed")?;
    if report.pointer("/to/total") != count.get("day2_total") {
        return Err(format!(
            "day two total differs from the hand count: {second}"
        ));
    }
    for field in ["new", "gone", "changed"] {
        if ids(report, field) != hand(&count, field) {
            return Err(format!("{field} differs from the hand count: {second}"));
        }
    }
    rebaseline(&env, &count, &day1)?;
    let export: Value = serde_json::from_slice(&run(&env, &["saved", "export"])?)
        .map_err(|error| error.to_string())?;
    let kept = export
        .pointer("/result/snapshots")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if kept != 2 {
        return Err(format!("kept {kept} snapshots, not the two newest"));
    }
    retired(&env, &words, &day2)
}

/// Snapshots an older build fingerprinted under another row schema: going back to day one
/// lists the hand count's new and gone the other way round by ID, and no changed rows.
fn rebaseline(env: &Environment, count: &Value, day1: &Path) -> Result<(), String> {
    age(
        env,
        "UPDATE saved_snapshot SET row_schema='biomcp.trial-page/16#0000000000000000';",
    )?;
    let (_, rebaselined) = changed(env, "watched", day1)?;
    let report = expect_state(&rebaselined, "rebaselined")?;
    if ids(report, "new") != hand(count, "gone")
        || ids(report, "gone") != hand(count, "new")
        || !ids(report, "changed").is_empty()
    {
        return Err(format!(
            "a rebaseline must list IDs, not rows: {rebaselined}"
        ));
    }
    age(env, "")?;
    let (_, unchanged) = changed(env, "watched", day1)?;
    expect_state(&unchanged, "unchanged").map(|_| ())
}

/// A saved search whose words no longer parse runs nothing: checked with the others it
/// reports failed while they keep their reports; checked by name it answers the usage error.
fn retired(env: &Environment, words: &[String], replay: &Path) -> Result<(), String> {
    save(env, words, "zz-retired", replay)?;
    age(
        env,
        "UPDATE saved_search SET args='[\"search\",\"trial\",\"--no-such-filter\",\"x\"]' \
         WHERE name='zz-retired';",
    )?;
    let (code, all) = changed(env, "", replay)?;
    let states: Vec<_> = ["0", "1"]
        .iter()
        .map(|index| {
            let report = all.pointer(&format!("/result/changes/{index}"));
            (
                report.and_then(|r| r.get("search")).and_then(Value::as_str),
                report.and_then(|r| r.get("state")).and_then(Value::as_str),
            )
        })
        .collect();
    if code != 0
        || states
            != [
                (Some("watched"), Some("changed")),
                (Some("zz-retired"), Some("failed")),
            ]
    {
        return Err(format!("a failing search hid another's report: {all}"));
    }
    let (code, reply) = changed(env, "zz-retired", replay)?;
    let usage = reply
        .pointer("/error/code")
        .and_then(Value::as_str)
        .is_some_and(|code| code.starts_with("usage"));
    if code != 2 || !usage {
        return Err(format!("a saved search that no longer parses ran: {reply}"));
    }
    Ok(())
}
