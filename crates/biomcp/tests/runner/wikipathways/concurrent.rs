//! Concurrent readers retain one complete catalog while replacement is admitted.
use super::{Check, Environment, GET, Value, budgets, call, catalog, fs, json, recording, seed};
use biomcp_test_support::wait::machine_wait;
pub(super) fn run() -> Check {
    use std::time::{Duration, Instant};
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = seed(&env, catalog(true, false), catalog(false, false), 200)?;
    call(
        "wikipathways/concurrent/1",
        &env,
        &replay,
        &["sync", "wikipathways"],
        0,
    )?;
    seed(&env, catalog(true, true), catalog(false, true), 200)?;
    let (mut writer, observed, mut command, diagnostics) = writer(&env, &replay)?;
    let until = Instant::now() + machine_wait(Duration::from_secs(30));
    while fs::metadata(&observed).map_or(true, |m| m.len() == 0) {
        if Instant::now() > until || writer.try_wait().map_err(|e| e.to_string())?.is_some() {
            let _ = writer.kill();
            let _ = writer.wait();
            return Err("replacement never admitted its first catalog".into());
        }
        std::thread::yield_now();
    }
    let results = std::thread::scope(|scope| {
        let one = scope.spawn(|| {
            call(
                "wikipathways/concurrent/2",
                &env,
                &replay,
                &["search", "pathway", "Atlas", "--source", "wikipathways"],
                0,
            )
        });
        let two = scope.spawn(|| {
            call(
                "wikipathways/concurrent/3",
                &env,
                &replay,
                &["search", "pathway", "Atlas", "--source", "wikipathways"],
                0,
            )
        });
        [one.join(), two.join()]
    });
    let receipt = finish(writer, &mut command, &diagnostics)?;
    budgets::check(
        &receipt,
        "wikipathways/concurrent/1: sync wikipathways",
        "cli",
    )?;
    for result in results {
        let result = result.map_err(|_| "reader panicked")??;
        check_reader(&result)?;
    }
    Ok(())
}
// A reader saving its search snapshot holds the cache's write lock when the replacement
// reaches publication. The replacement waits its turn within its budget and completes.
pub(super) fn held_reader() -> Check {
    use std::time::{Duration, Instant};
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = seed(&env, catalog(true, false), catalog(false, false), 200)?;
    let first = &["sync", "wikipathways"];
    call("wikipathways/concurrent/1", &env, &replay, first, 0)?;
    seed(&env, catalog(true, true), catalog(false, true), 200)?;
    let reader = rusqlite::Connection::open(env.root().join("case-cache/replay.sqlite"))
        .map_err(|e| e.to_string())?;
    reader
        .execute_batch("BEGIN IMMEDIATE")
        .map_err(|e| e.to_string())?;
    let (mut writer, observed, mut command, diagnostics) = writer(&env, &replay)?;
    // Held from before the writer starts, the lock is always met at publication. A
    // writer that refuses at once exits within this hold; one that waits is released.
    let hold = machine_wait(Duration::from_millis(500));
    let until = Instant::now() + machine_wait(Duration::from_secs(30));
    let mut fetched = None;
    while writer.try_wait().map_err(|e| e.to_string())?.is_none() {
        let now = Instant::now();
        if fetched.is_none()
            && fs::read_to_string(&observed).is_ok_and(|text| text.contains("getPathwayInfo"))
        {
            fetched = Some(now);
        }
        if fetched.is_some_and(|at: Instant| now > at + hold) {
            break;
        }
        if now > until {
            let _ = writer.kill();
            let _ = writer.wait();
            return Err("replacement never fetched its second catalog".into());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    reader.execute_batch("COMMIT").map_err(|e| e.to_string())?;
    let receipt = finish(writer, &mut command, &diagnostics)?;
    budgets::check(
        &receipt,
        "wikipathways/concurrent/1: sync wikipathways",
        "cli",
    )?;
    let search = &["search", "pathway", "Atlas", "--source", "wikipathways"];
    let result = call("wikipathways/concurrent/2", &env, &replay, search, 0)?;
    check_reader(&result)?;
    let name = result
        .pointer("/result/items/0/name")
        .and_then(Value::as_str);
    if !name.is_some_and(|name| name.starts_with("New Atlas")) {
        return Err(format!(
            "replacement did not publish the new catalog: {result}"
        ));
    }
    Ok(())
}
fn finish(
    writer: std::process::Child,
    command: &mut super::super::capture::Capture,
    diagnostics: &std::path::Path,
) -> Result<Value, String> {
    let finished = writer.wait_with_output().map_err(|e| e.to_string())?;
    command
        .record(finished.status, &finished.stdout, "cli")
        .map_err(|e| e.to_string())?;
    if !finished.status.success() {
        return Err(format!(
            "replacement failed {:?}: stdout={} stderr={} sqlite={}",
            finished.status.code(),
            String::from_utf8_lossy(&finished.stdout),
            String::from_utf8_lossy(&finished.stderr),
            fs::read_to_string(diagnostics).unwrap_or_default()
        ));
    }
    serde_json::from_slice(&finished.stdout).map_err(|e| e.to_string())
}
fn check_reader(result: &Value) -> Check {
    let names = result
        .pointer("/result/items")
        .and_then(Value::as_array)
        .ok_or("items")?
        .iter()
        .filter_map(|r| r.get("name").and_then(Value::as_str))
        .collect::<Vec<_>>();
    if names.len() != 5
        || !(names.iter().all(|n| n.starts_with("Literal Atlas"))
            || names.iter().all(|n| n.starts_with("New Atlas")))
    {
        return Err(format!("reader observed partial replacement: {result}"));
    }
    Ok(())
}

fn writer(
    env: &Environment,
    replay: &std::path::Path,
) -> Result<
    (
        std::process::Child,
        std::path::PathBuf,
        super::super::capture::Capture,
        std::path::PathBuf,
    ),
    String,
> {
    use std::process::Stdio;
    let path = recording(replay, GET);
    let mut reply: Value = serde_json::from_slice(&fs::read(&path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    *reply.pointer_mut("/exchanges/0/delay_ms").ok_or("delay")? = json!(1500);
    fs::write(path, reply.to_string()).map_err(|e| e.to_string())?;
    let observed = env.root().join("replacement-observations.jsonl");
    let mut args = env.globals(Some(replay), false);
    args.extend([
        "sync".into(),
        "wikipathways".into(),
        "--observe".into(),
        observed.to_string_lossy().into_owned(),
    ]);
    let diagnostics = env.root().join("replacement-sqlite-errors.jsonl");
    fs::write(&diagnostics, []).map_err(|e| e.to_string())?;
    let mut command = env.command(env!("CARGO_BIN_EXE_biomcp"), &args);
    command.env(biomcp_fetch::SQLITE_DIAGNOSTICS, &diagnostics);
    let writer = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok((writer, observed, command, diagnostics))
}
