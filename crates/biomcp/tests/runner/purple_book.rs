//! Feature drug-purple-book: a failed manual update leaves the active FDA release readable,
//! every name and BLA in the shipped release finds its own license, and a licence type FDA
//! adds later, or leaves empty, keeps its row.
use crate::runner::{
    launch,
    launch::Environment,
    mcp::{call_text_hosted, exchange_with_globals, one_value, request},
    transcript_trial,
    trial_get::command,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

pub(super) fn trials() -> [Trial; 4] {
    [
        transcript_trial("drug-purple-book/unlisted-licence-type", || {
            unlisted_licence().map_err(|error| error.to_string().into())
        }),
        transcript_trial("drug-purple-book/manual-release-import", || {
            import().map_err(|error| error.to_string().into())
        }),
        transcript_trial("drug-purple-book/every-shipped-name", || {
            every_name().map_err(|error| error.to_string().into())
        }),
        transcript_trial("drug-purple-book/hosted-and-fresh-notice", || {
            hosted_and_fresh().map_err(|error| error.to_string().into())
        }),
    ]
}

/// Lowercase name to its spelling in the file and the BLAs it names.
type Names = BTreeMap<String, (String, BTreeSet<String>)>;

/// A proper name without the four-letter ending FDA gives newer biologics, at its end or before a
/// comma.
fn without_ending(name: &str) -> Option<String> {
    let mut parts: Vec<_> = name.split(',').map(str::to_owned).collect();
    let part = parts.iter_mut().find(|part| {
        part.rsplit_once('-').is_some_and(|(_, end)| {
            end.len() == 4 && end.bytes().all(|byte| byte.is_ascii_lowercase())
        })
    })?;
    part.truncate(part.len() - 5);
    Some(parts.join(","))
}

/// Each proprietary name, proper name with and without its ending, and BLA in the shipped file.
fn shipped_names() -> Result<Names, Box<dyn std::error::Error>> {
    let seed = launch::proof_input("crates/biomcp-adapters/src/purple_book/seed.csv");
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(seed)?;
    let (mut headings, mut names) = (0, Names::new());
    for record in reader.records() {
        let record = record?;
        if record.get(0) == Some("N/R/U") {
            headings += 1;
        } else if headings == 2 && record.iter().any(|cell| !cell.is_empty()) {
            let field = |index| record.get(index).unwrap_or_default();
            let bla = format!("BLA{}", field(1));
            let base = without_ending(field(3)).unwrap_or_default();
            for name in [bla.as_str(), field(2), field(3), &base] {
                if !name.is_empty() {
                    let entry = names.entry(name.to_ascii_lowercase()).or_default();
                    name.clone_into(&mut entry.0);
                    entry.1.insert(bla.clone());
                }
            }
        }
    }
    Ok(names)
}

fn every_name() -> Result<(), Box<dyn std::error::Error>> {
    let names: Vec<_> = shipped_names()?.into_values().collect();
    if names.len() < 1000 {
        return Err(format!("the shipped release lists only {} names", names.len()).into());
    }
    let bases: BTreeSet<_> = names
        .iter()
        .filter_map(|(name, _)| without_ending(name))
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let mut failed = Vec::new();
    let env = Environment::new()?;
    // Keep this sweep within one harness worker and its queue short under coverage.
    // A queued call waits no longer than the command budget, so both are raised for a busy machine.
    env.config(&json!({"mcp_max_calls": 1, "mcp_queue_wait_seconds": 120,
        "command_timeout_seconds": 120}))?;
    for batch in names.chunks(16) {
        let frames: Vec<_> = batch
            .iter()
            .enumerate()
            .map(|(id, (name, _))| {
                let args = ["search", "drug", name, "--source", "purple-book"];
                request(
                    json!(id),
                    "tools/call",
                    json!({"name":"biomcp","arguments":{"args":args}}),
                )
            })
            .collect();
        let mut pending: BTreeMap<_, _> = batch.iter().enumerate().collect();
        for reply in exchange_with_globals(&env, &frames, &["--offline".into()])? {
            let (name, owners) = reply
                .get("id")
                .and_then(Value::as_u64)
                .and_then(|id| usize::try_from(id).ok())
                .and_then(|id| pending.remove(&id))
                .ok_or("unknown or duplicate MCP reply id")?;
            let value = one_value(
                reply
                    .get("result")
                    .ok_or_else(|| format!("{name}: {reply}"))?,
            )?;
            let found: BTreeSet<_> = ["/result/items", "/result/references"]
                .into_iter()
                .filter_map(|path| value.pointer(path).and_then(Value::as_array))
                .flatten()
                .flat_map(|item| {
                    let candidates = item.get("bla_candidates").and_then(Value::as_array);
                    item.get("bla")
                        .into_iter()
                        .chain(candidates.into_iter().flatten())
                })
                .filter_map(Value::as_str)
                .collect();
            if let Some(missing) = owners.iter().find(|bla| !found.contains(bla.as_str())) {
                failed.push(format!("{name} did not find {missing}"));
            }
            // A name that is some product's proper name without its ending finds only products
            // that share it. A brand or a full name can also name a reference product's roster.
            if bases.contains(&name.to_ascii_lowercase())
                && let Some(other) = found.iter().find(|bla| !owners.contains(**bla))
            {
                failed.push(format!("{name} also found {other}"));
            }
        }
        if let Some((name, _)) = pending.into_values().next() {
            return Err(format!("missing MCP reply for {name}").into());
        }
    }
    if !failed.is_empty() {
        return Err(format!("{} wrong answers: {}", failed.len(), failed.join("; ")).into());
    }
    Ok(())
}

fn import() -> Result<(), Box<dyn std::error::Error>> {
    let env = Environment::new()?;
    let offline = ["--offline".into()];
    let mut sync = ["sync", "purple-book"].map(str::to_owned).to_vec();
    let manual = command(&env, &sync, &offline, 4)?;
    let guidance = notice(&manual);
    if !guidance.contains("FDA does not allow automatic download")
        || !guidance.contains("https://purplebooksearch.fda.gov/downloads")
        || !guidance.contains("November 2026")
    {
        return Err(format!(
            "plain sync did not explain the manual update or active snapshot: {manual}"
        )
        .into());
    }
    let file = env.root().join("monthly.csv");
    let release = fs::read_to_string(launch::fixtures().join("fixtures/purple-book/newer.csv"))?;
    fs::write(&file, &release)?;
    sync.extend(["--file".into(), "monthly.csv".into()]);
    let imported = command(&env, &sync, &offline, 0)?;
    if imported
        .pointer("/result/data_date")
        .and_then(Value::as_str)
        != Some("2026-12")
    {
        return Err(format!("import did not report the FDA release month: {imported}").into());
    }
    // A newer report containing only the change section is not a complete replacement.
    let incomplete = release
        .split_once("\n\n")
        .ok_or("fixture's full roster is missing")?
        .0
        .replace("December 2026", "January 2027");
    fs::write(&file, incomplete)?;
    let failed = command(&env, &sync, &offline, 4)?;
    if !notice(&failed).contains("release is unavailable")
        || !notice(&failed).contains("December 2026")
    {
        return Err(format!("failed import did not name the retained release: {failed}").into());
    }
    let search = ["search", "drug", "etanercept", "--source", "purple-book"].map(str::to_owned);
    let retained = command(&env, &search, &offline, 0)?;
    if retained
        .pointer("/result/release_month")
        .and_then(Value::as_str)
        != Some("December 2026")
        || retained.pointer("/page/total").and_then(Value::as_u64) != Some(1)
        || retained
            .pointer("/result/items/0/applicant")
            .and_then(Value::as_str)
            != Some("Samsung Bioepis Co., Ltd.")
    {
        return Err(format!("failed import changed the active full roster: {retained}").into());
    }
    let search = ["search", "drug", "761066", "--source", "purple-book"].map(str::to_owned);
    let product = command(&env, &search, &offline, 0)?;
    if product
        .pointer("/result/items/0/bla")
        .and_then(Value::as_str)
        != Some("BLA761066")
        || product.pointer("/page/total").and_then(Value::as_u64) != Some(1)
    {
        return Err(format!("the import did not index the biosimilar BLA: {product}").into());
    }
    older_index(&env, &offline)?;
    legacy_import(&env, &file, &release, &sync, &offline)
}

/// Up to 1.0.3 an import stored no key for a proper name without its ending. A search finds the
/// product in such a list too, without a new import.
fn older_index(env: &Environment, offline: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let db = crate::runner::bundle_sync::database(env)?;
    db.execute(
        "DELETE FROM bundle_key WHERE bundle='purple-book' AND key='teclistamab'",
        [],
    )?;
    drop(db);
    let search = ["search", "drug", "teclistamab", "--source", "purple-book"].map(str::to_owned);
    let found = command(env, &search, offline, 0)?;
    if found.pointer("/result/release_month") != Some(&json!("December 2026"))
        || found.pointer("/result/items/0/name") != Some(&json!("Tecvayli"))
    {
        return Err(format!("a list with older keys hid a product: {found}").into());
    }
    Ok(())
}

/// A synthetic monthly release adds one presentation of a licence type outside the listed
/// three and one whose licence cell is empty: the import keeps both rows as printed.
fn unlisted_licence() -> Result<(), Box<dyn std::error::Error>> {
    const PRINTED: &str = "351(z) Synthetic Pathway";
    let env = Environment::new()?;
    let offline = ["--offline".into()];
    let release = fs::read_to_string(launch::fixtures().join("fixtures/purple-book/newer.csv"))?;
    let release = format!(
        "{}\n,900003,Synthica-Z,synthimab-zzzz,{PRINTED},10MG/ML,Intravenous,Vial,,,,,001,,\n\
,900004,Synthica-E,synthimab-eeee,,10MG/ML,Intravenous,Vial,,,,,001,,\n",
        release.trim_end()
    );
    fs::write(env.root().join("monthly.csv"), release)?;
    let sync = ["sync", "purple-book", "--file", "monthly.csv"].map(str::to_owned);
    let imported = command(&env, &sync, &offline, 0)?;
    if imported
        .pointer("/result/data_date")
        .and_then(Value::as_str)
        != Some("2026-12")
    {
        return Err(format!("an unlisted licence type refused the release: {imported}").into());
    }
    let search = |name: &str, extra: &[&str]| {
        let args: Vec<String> = ["search", "drug", name, "--source", "purple-book"]
            .iter()
            .chain(extra)
            .map(|arg| (*arg).to_owned())
            .collect();
        command(&env, &args, &offline, 0)
    };
    let product = search("Synthica-Z", &[])?;
    let designations = product.pointer("/result/items/0/designations");
    if designations != Some(&json!([{"unlisted_license_type": PRINTED, "count": 1}])) {
        return Err(format!("the count did not name the printed type: {product}").into());
    }
    let references = product
        .pointer("/result/references")
        .and_then(Value::as_array);
    if references
        .into_iter()
        .flatten()
        .any(|reference| reference.get("name") == Some(&json!("")))
    {
        return Err(
            format!("a row naming no reference added an empty reference: {product}").into(),
        );
    }
    let row = search("Synthica-Z", &["--presentations"])?;
    let item = row
        .pointer("/result/items/0")
        .ok_or("the unlisted row is missing")?;
    if item.get("license_type").is_some()
        || item.get("unlisted_license_type") != Some(&json!(PRINTED))
        || item.get("interchangeable") != Some(&json!(false))
    {
        return Err(format!("the row did not keep the printed type: {row}").into());
    }
    let empty = search("synthimab-eeee", &[])?;
    if empty.pointer("/result/items/0/designations") != Some(&json!([{"count": 1}])) {
        return Err(format!("an empty licence cell dropped its row: {empty}").into());
    }
    Ok(())
}

/// An earlier version stored only biosimilars, dated by month and indexed by
/// reference names. Its rows stay readable, and the same month can replace them.
fn legacy_import(
    env: &Environment,
    file: &std::path::Path,
    release: &str,
    sync: &[String],
    offline: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let db = crate::runner::bundle_sync::database(env)?;
    db.execute_batch(
        "DELETE FROM bundle_row WHERE bundle='purple-book' AND row->>'$.row.license_type'='351(a)';
         UPDATE bundle_row SET row=json_set(row,'$.date','2026-12') WHERE bundle='purple-book';
         DELETE FROM bundle_key WHERE bundle='purple-book';",
    )?;
    drop(db);
    let search = ["search", "drug", "etanercept", "--source", "purple-book"].map(str::to_owned);
    let legacy = command(env, &search, offline, 0)?;
    if legacy.pointer("/page/total").and_then(Value::as_u64) != Some(1)
        || !notice(&legacy).contains("This import contains only biosimilars")
    {
        return Err(
            format!("a biosimilar-only import did not ask for a reimport: {legacy}").into(),
        );
    }
    fs::write(file, release)?;
    let reimported = command(env, sync, offline, 0)?;
    if reimported
        .pointer("/result/data_date")
        .and_then(Value::as_str)
        != Some("2026-12")
    {
        return Err(format!(
            "the same month did not replace a biosimilar-only import: {reimported}"
        )
        .into());
    }
    let full = command(env, &search, offline, 0)?;
    if notice(&full).contains("only biosimilars") {
        return Err(format!("a complete reimport still reads as biosimilar-only: {full}").into());
    }
    Ok(())
}

fn hosted_and_fresh() -> Result<(), Box<dyn std::error::Error>> {
    let env = Environment::new()?;
    let offline = ["--offline".into()];
    let empty_args = [
        "search",
        "drug",
        "no-such-purple-book-product",
        "--source",
        "purple-book",
    ]
    .map(str::to_owned);
    let (hosted, _) = call_text_hosted(&env, &empty_args, false, &offline)?;
    let hosted_msg = notice(&hosted);
    if hosted.pointer("/page/total") != Some(&json!(0))
        || !hosted_msg.contains("November 2026")
        || !hosted_msg
            .contains("Products approved or designated after November 2026 are not included")
        || hosted.to_string().contains("biomcp sync")
    {
        return Err(
            format!("hosted Purple Book empty notice should omit sync command: {hosted}").into(),
        );
    }
    let fresh_args = [
        "search",
        "drug",
        "Enbrel",
        "--source",
        "purple-book",
        "--fresh",
    ]
    .map(str::to_owned);
    let fresh = command(&env, &fresh_args, &[], 0)?;
    let fresh_msg = notice(&fresh);
    if fresh
        .pointer("/page/total")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        == 0
        || !fresh_msg.contains("November 2026")
        || !fresh_msg.contains("not refreshed")
    {
        return Err(format!(
            "--fresh Purple Book notice did not say the copy was not refreshed: {fresh}"
        )
        .into());
    }
    Ok(())
}

fn notice(value: &Value) -> &str {
    value
        .pointer("/sources/0/notices/0/message")
        .and_then(Value::as_str)
        .unwrap_or_default()
}
