//! A stale phrase read still opens the record it names, so the search keeps the record's names.
use super::super::{
    configuration::{cached, invoke},
    launch::{Environment, fixtures},
};
use serde_json::json;
use std::fs;

const NAME_QUERY: &str = "q=%22metformin%22";

pub(super) fn trial() -> libtest_mimic::Trial {
    super::super::transcript::trial(
        "drug-name-search/stale-phrase-read-keeps-record-names",
        || stale_lookup().map_err(Into::into),
    )
}

fn stale_lookup() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"disable_sources": ["openfda-label"]}))
        .map_err(|e| e.to_string())?;
    let case = env.root().join("case");
    let replies = fixtures().join("replies/drug");
    let command = [
        "search",
        "drug",
        "metformin",
        "--source",
        "fda-drug-recall",
        "--limit",
        "3",
    ];
    // MyChem's phrase read finds metformin's structure and the record read by key gives the names.
    let recorded = replies.join("recall-widened-names");
    let first = invoke(&env, cached(&command, &case, Some(&recorded)), 0)?;
    if first.get("status") != Some(&json!("complete")) {
        return Err(format!("recorded search was not complete: {first}"));
    }
    let db = rusqlite::Connection::open(case.join("replay.sqlite")).map_err(|e| e.to_string())?;
    let expired = db
        .execute(
            "UPDATE reply SET fresh_until=unixepoch()-1 WHERE source='mychem' AND instr(url, ?1)",
            [NAME_QUERY],
        )
        .map_err(|e| e.to_string())?;
    if expired != 1 {
        return Err(format!(
            "expected one cached MyChem name reply, expired {expired}"
        ));
    }
    // The same search again, with MyChem's phrase request answering 503, so its reply is served
    // stale; the record it names is still read by key, so the names do not change (1420 review).
    let outage = env.root().join("outage");
    fs::create_dir_all(outage.join("mychem")).map_err(|e| e.to_string())?;
    let unavailable = fs::read_dir(replies.join("search-unfinished-names/mychem"))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| fs::read_to_string(path).is_ok_and(|text| text.contains(NAME_QUERY)))
        .ok_or("authored MyChem name outage")?;
    let name = unavailable.file_name().ok_or("outage file name")?;
    for source in ["fda-drug-recall", "mychem"] {
        let to = outage.join(source);
        fs::create_dir_all(&to).map_err(|e| e.to_string())?;
        for entry in fs::read_dir(recorded.join(source)).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.file_name() != Some(name) {
                fs::copy(&path, to.join(path.file_name().ok_or("file name")?))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    fs::copy(&unavailable, outage.join("mychem").join(name)).map_err(|e| e.to_string())?;
    let second = invoke(&env, cached(&command, &case, Some(&outage)), 0)?;
    if second.get("status") != Some(&json!("complete"))
        || second.pointer("/sources/0/notices/1/names")
            != first.pointer("/sources/0/notices/1/names")
        || second.pointer("/page/total") != first.pointer("/page/total")
    {
        return Err(format!(
            "the stale phrase read changed the recovered search: {second}"
        ));
    }
    Ok(())
}
