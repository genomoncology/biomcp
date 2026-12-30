//! Feature diagnostic-cdx: synthetic stored companion rows retain owned identities,
//! and every reply says when the copy was taken and the newest row date in it.
use super::{
    bundle_sync::database,
    configuration::invoke,
    launch::{Environment, fixtures},
    mcp,
    network_stub::Stub,
    trial_get::command,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

type Check = Result<(), String>;

/// 2026-12-02T12:00:00Z in Unix seconds.
const COPY_RETRIEVED_2026_12_02: i64 = 1_796_212_800;

pub(super) fn seed(env: &Environment) -> Result<PathBuf, String> {
    let source = fixtures().join("replies/diagnostic/fda-cdx-synthetic/fda-cdx");
    let replay = env.root().join("replay");
    fs::create_dir_all(replay.join("fda-cdx")).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        fs::copy(entry.path(), replay.join("fda-cdx").join(entry.file_name()))
            .map_err(|e| e.to_string())?;
    }
    Ok(replay)
}

pub(super) fn trials() -> [Trial; 4] {
    [
        super::transcript::trial("diagnostic-cdx/literal-markers", || {
            literal_markers().map_err(Into::into)
        }),
        super::transcript::trial("diagnostic-cdx/copy-currency-match-and-empty", || {
            match_and_empty().map_err(Into::into)
        }),
        super::transcript::trial(
            "diagnostic-cdx/fresh-refreshes-or-reports-unrefreshed",
            || fresh_behavior().map_err(Into::into),
        ),
        super::transcript::trial("diagnostic-cdx/offline-uses-copy-and-never-fetches", || {
            offline_behavior().map_err(Into::into)
        }),
    ]
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|word| (*word).to_owned()).collect()
}

/// Compare the CLI with literal words and phrases in the unfiltered FDA rows.
/// FDA breaks ERBB2 and (HER2) across lines. Query each printed line and each
/// individual token, including hyphenated names, without passing a control character.
fn literal_markers() -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let replay = fixtures().join("replies/diagnostic/cdx-group-join");
    let globals = env.globals(Some(&replay), false);
    command(&env, &words(&["sync", "fda-cdx"]), &globals, 0)?;
    let search = |args: &[&str]| {
        let mut request = words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--limit",
            "50",
        ]);
        request.extend(words(args));
        command(&env, &request, &globals, 0)
    };
    let mut cells = Vec::new();
    for offset in (0..244).step_by(50) {
        let page = search(&["--offset", &offset.to_string()])?;
        for row in marker_rows(&page)? {
            if let Some(text) = row.get("biomarker").and_then(Value::as_str) {
                cells.push((
                    row.get("index").ok_or("missing index")?.clone(),
                    text.trim().to_uppercase(),
                ));
            }
        }
    }
    if cells.len() != 235 {
        return Err(format!(
            "expected 235 individual markers, got {}",
            cells.len()
        ));
    }
    let delimiter = |c: char| !c.is_alphanumeric() && c != '-';
    let mut names = std::collections::BTreeSet::new();
    for (_, cell) in &cells {
        names.extend(cell.lines().map(str::trim).filter(|line| !line.is_empty()));
        names.extend(cell.split(delimiter).filter(|word| !word.is_empty()));
    }
    names.extend(["MSI-H", "CLDN18.2", "BRCA", "ANTI-A", "CLDN18.3"]);
    for name in names {
        let expected: Vec<_> = cells
            .iter()
            .filter(|(_, cell)| {
                let has = |word: &str| cell.split(delimiter).any(|token| token == word);
                match name {
                    "MSI-H" => has("MSI-HIGH"),
                    "CLDN18.2" => has("CLDN18"),
                    "BRCA" => has("BRCA1") || has("BRCA2"),
                    phrase if phrase.contains(delimiter) => cell.contains(phrase),
                    word => has(word),
                }
            })
            .map(|(index, _)| index)
            .collect();
        let page = search(&["--biomarker", name]).map_err(|e| format!("{name:?}: {e}"))?;
        let actual: Vec<_> = marker_rows(&page)?
            .iter()
            .map(|row| row.get("index").ok_or("missing index"))
            .collect::<Result<_, _>>()?;
        if actual != expected || page.pointer("/page/total") != Some(&json!(expected.len())) {
            return Err(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    Ok(())
}

fn marker_rows(page: &Value) -> Result<&[Value], String> {
    page.pointer("/result/items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| "missing companion rows".to_owned())
}

fn single_copy_notice(reply: &Value) -> Result<&str, String> {
    let notices: Vec<&str> = reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|notice| notice.get("message").and_then(Value::as_str))
        .filter(|message| message.starts_with("Local copy retrieved "))
        .collect();
    match notices.as_slice() {
        [only] => Ok(only),
        _ => Err(format!(
            "expected one copy notice, got {notices:?}: {reply}"
        )),
    }
}

fn configure_stub(env: &Environment, stub: &Stub, extra: Value) -> Check {
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let mut config = json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "disable_sources": ["hgnc"],
    });
    if let (Some(config), Some(extra)) = (config.as_object_mut(), extra.as_object()) {
        config.extend(extra.clone());
    }
    env.config(&config).map_err(|e| e.to_string())
}

fn pin_retrieved(db: &rusqlite::Connection, seconds: i64) -> Check {
    db.execute(
        "UPDATE bundle_content SET retrieved_at=?1 WHERE name='fda-cdx'",
        [seconds],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn check_empty_local(env: &Environment, globals: &[String]) -> Check {
    let reply = command(
        env,
        &words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--device-id",
            "P999999",
        ]),
        globals,
        0,
    )?;
    let notice = single_copy_notice(&reply)?;
    if reply.pointer("/page/total") != Some(&json!(0))
        || !notice.contains("2026-12-02")
        || !notice.contains("2026-10-20")
        || !notice.contains("newer approval")
        || !notice.contains("biomcp sync fda-cdx")
    {
        return Err(format!("empty local copy notice wrong: {reply}"));
    }
    Ok(())
}

fn check_empty_hosted(env: &Environment, globals: &[String]) -> Check {
    let (reply, _) = mcp::call_text_hosted(
        env,
        &words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--device-id",
            "P999999",
        ]),
        false,
        globals,
    )?;
    let notice = single_copy_notice(&reply)?;
    if reply.pointer("/page/total") != Some(&json!(0))
        || !notice.contains("2026-12-02")
        || !notice.contains("2026-10-20")
        || !notice.contains("newer approval")
        || reply.to_string().contains("biomcp sync")
    {
        return Err(format!("empty hosted copy notice wrong: {reply}"));
    }
    Ok(())
}

/// Every reply names the copy's retrieval date and newest row date; empty local replies say a
/// newer approval may be missing and give `biomcp sync fda-cdx`; hosted replies omit that command.
fn match_and_empty() -> Check {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"disable_sources": ["hgnc"]}))
        .map_err(|e| e.to_string())?;
    let replay = fixtures().join("replies/diagnostic/cdx-group-join");
    let replay_globals = env.globals(Some(&replay), false);
    command(&env, &words(&["sync", "fda-cdx"]), &replay_globals, 0)?;
    let db = rusqlite::Connection::open(env.root().join("case-cache/replay.sqlite"))
        .map_err(|e| e.to_string())?;
    pin_retrieved(&db, COPY_RETRIEVED_2026_12_02)?;
    drop(db);

    let offline_globals = env.globals(None, true);
    // Match by device ID must still report the newest row date across the entire copy (2026-10-20),
    // not just the matched row's date.
    let matched = command(
        &env,
        &words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--device-id",
            "P170019",
        ]),
        &offline_globals,
        0,
    )?;
    let notice = single_copy_notice(&matched)?;
    if !notice.contains("2026-12-02")
        || !notice.contains("2026-10-20")
        || notice.contains("newer approval")
        || notice.contains("biomcp sync")
    {
        return Err(format!("match copy notice wrong: {matched}"));
    }
    check_empty_local(&env, &offline_globals)?;
    check_empty_hosted(&env, &offline_globals)
}

fn synthetic_table(rows: &str) -> String {
    format!(
        "<html><body>\
         <table><thead><tr>\
         <th>Diagnostic Name (Manufacturer)</th>\
         <th>Indication - Sample Type</th>\
         <th>Drug Trade Name (Generic) NDA / BLA</th>\
         <th>Biomarker(s)</th>\
         <th>Biomarker(s) (Details)</th>\
         <th>PMA / 510(k) /<br>513(f)(2) / HDE (Approval / Clearance / Grant Date)</th>\
         </tr></thead><tbody>{rows}</tbody></table>\
         <table><thead><tr>\
         <th>Diagnostic Name<br>(Manufacturer)</th>\
         <th>Indication(s) - Sample Type</th>\
         <th>PMA (Approval Date)</th>\
         <th>Device Indication for a Specific Group of Oncology Therapeutic Products and Trade Name (Generic) \u{2013} NDA/BLA</th>\
         </tr></thead><tbody>\
         <tr><td>Group Test</td><td>Solid Tumors</td><td><a href=\"https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfpma/pma.cfm?id=P200010\">P200010</a><br>(07/30/2025)</td><td><a href=\"https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&amp;ApplNo=208065\">NDA 208065</a></td></tr>\
         </tbody></table>\
         </body></html>"
    )
}

/// `--fresh` refreshes the stored copy when the download fits the bundle time limit, and otherwise
/// keeps the existing copy and says it was not refreshed.
fn fresh_behavior() -> Check {
    let old_row = "<tr><td>Existing Assay</td><td>NSCLC - Tissue</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&amp;ApplNo=208065\">Tagrisso NDA 208065</a></td>\
        <td>EGFR</td><td>Exon 19</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfpma/pma.cfm?id=P170019S060\">P170019/S060</a><br>(12/02/2026)</td></tr>";
    let new_row = "<tr><td>FoundationOne CDx</td><td>NSCLC - Tissue</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&amp;ApplNo=219713\">IBTROZI (taletrectinib) NDA 219713</a></td>\
        <td>ROS1</td><td>ROS1 rearrangements</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfpma/pma.cfm?id=P170019S070\">P170019/S070</a><br>(12/14/2026)</td></tr>";
    let older_page = synthetic_table(old_row);
    let newer_page = synthetic_table(&format!("{old_row}{new_row}"));
    fresh_refreshes_within_limit(older_page.clone(), newer_page)?;
    fresh_timeout_retains_copy(older_page)
}

fn fresh_refreshes_within_limit(first_body: String, second_body: String) -> Check {
    let mut served = 0_u32;
    let stub = Stub::for_source("www.fda.gov", "text/html", move |_| {
        served += 1;
        Ok(if served == 1 {
            first_body.clone()
        } else {
            second_body.clone()
        })
    })?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    configure_stub(&env, &stub, json!({}))?;

    let initial = invoke(
        &env,
        words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--biomarker",
            "ROS1",
        ]),
        0,
    )?;
    let notice = single_copy_notice(&initial)?;
    if initial.pointer("/page/total") != Some(&json!(0))
        || !notice.contains("2026-12-02")
        || !notice.contains("biomcp sync fda-cdx")
    {
        return Err(format!("initial empty search wrong: {initial}"));
    }

    let refreshed = invoke(
        &env,
        words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--biomarker",
            "ROS1",
            "--fresh",
        ]),
        0,
    )?;
    let requests = stub.finish()?;
    let notice = single_copy_notice(&refreshed)?;
    if requests.len() != 2
        || refreshed.get("status") != Some(&json!("complete"))
        || refreshed.pointer("/page/total") != Some(&json!(1))
        || refreshed.pointer("/result/items/0/device_ids/0") != Some(&json!("P170019/S070"))
        || !notice.contains("2026-12-14")
        || notice.contains("not refreshed")
    {
        return Err(format!(
            "--fresh did not refresh the companion list ({} requests): {refreshed}",
            requests.len()
        ));
    }
    Ok(())
}

fn fresh_timeout_retains_copy(older_page: String) -> Check {
    let mut held_calls = 0_u32;
    let stub = Stub::for_source_with_held_response("www.fda.gov", "text/html", move |_| {
        held_calls += 1;
        Ok(if held_calls == 1 {
            Some(older_page.clone())
        } else {
            None
        })
    })?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    configure_stub(&env, &stub, json!({"command_timeout_seconds": 2}))?;
    invoke(&env, words(&["sync", "fda-cdx"]), 0)?;
    let db = database(&env)?;
    pin_retrieved(&db, COPY_RETRIEVED_2026_12_02)?;
    drop(db);

    let timed_out = invoke(
        &env,
        words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--biomarker",
            "ROS1",
            "--fresh",
        ]),
        0,
    )?;
    let requests = stub.finish()?;
    let notice = single_copy_notice(&timed_out)?;
    if requests.len() != 2
        || timed_out.get("status") != Some(&json!("partial"))
        || timed_out.pointer("/sources/0/state") != Some(&json!("stale"))
        || timed_out.pointer("/page/total") != Some(&json!(0))
        || !notice.contains("2026-12-02")
        || !notice.contains("not refreshed")
        || !notice.contains("biomcp sync fda-cdx")
        || timed_out.pointer("/next/0/args") != Some(&json!(["sync", "fda-cdx"]))
    {
        return Err(format!(
            "timed-out --fresh did not retain copy and explain it was not refreshed: {timed_out}"
        ));
    }
    Ok(())
}

/// Offline reads never touch the network, including with `--fresh`, and report copy dates and unrefreshed status.
fn offline_behavior() -> Check {
    let row = "<tr><td>Existing Assay</td><td>NSCLC - Tissue</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&amp;ApplNo=208065\">Tagrisso NDA 208065</a></td>\
        <td>EGFR</td><td>Exon 19</td>\
        <td><a href=\"https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfpma/pma.cfm?id=P170019S060\">P170019/S060</a><br>(12/02/2026)</td></tr>";
    let page = synthetic_table(row);
    let stub = Stub::for_source("www.fda.gov", "text/html", move |_| Ok(page.clone()))?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    configure_stub(&env, &stub, json!({}))?;
    invoke(&env, words(&["sync", "fda-cdx"]), 0)?;
    let db = database(&env)?;
    pin_retrieved(&db, COPY_RETRIEVED_2026_12_02)?;
    drop(db);

    let search = |extra: &[&str], biomarker: &str| {
        let mut args = words(extra);
        args.extend(words(&[
            "search",
            "diagnostic",
            "--source",
            "fda-cdx",
            "--biomarker",
            biomarker,
        ]));
        invoke(&env, args, 0)
    };
    let matched = search(&["--offline"], "EGFR")?;
    let empty = search(&["--offline"], "ROS1")?;
    let offline_fresh = search(&["--offline", "--fresh"], "ROS1")?;
    let requests = stub.finish()?;
    if requests.len() != 1 {
        return Err(format!(
            "offline searches contacted the network ({} total requests)",
            requests.len()
        ));
    }
    check_offline_replies(&matched, &empty, &offline_fresh)
}

fn check_offline_replies(matched: &Value, empty: &Value, offline_fresh: &Value) -> Check {
    let m = single_copy_notice(matched)?;
    if matched.pointer("/page/total") != Some(&json!(1)) || !m.contains("2026-12-02") {
        return Err(format!("offline match missing copy date: {matched}"));
    }
    let e = single_copy_notice(empty)?;
    if empty.pointer("/page/total") != Some(&json!(0))
        || !e.contains("2026-12-02")
        || !e.contains("newer approval")
        || !e.contains("biomcp sync fda-cdx")
    {
        return Err(format!("offline empty missing currency notice: {empty}"));
    }
    let f = single_copy_notice(offline_fresh)?;
    if offline_fresh.pointer("/page/total") != Some(&json!(0))
        || !f.contains("2026-12-02")
        || !f.contains("not refreshed")
        || !f.contains("biomcp sync fda-cdx")
    {
        return Err(format!(
            "offline --fresh did not say the copy was not refreshed: {offline_fresh}"
        ));
    }
    Ok(())
}
