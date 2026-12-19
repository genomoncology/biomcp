//! Five EMA name searches sent at once to one MCP server answer directly from EMA's local file
//! without waiting on MyChem or ChEMBL and label every brand match `brand` (1597).
use super::super::{
    configuration::invoke,
    launch::{Environment, fixtures},
    mcp::{exchange_with_globals, request},
};
use serde_json::{Value, json};

const NAMES: [(&str, &str); 5] = [
    ("Beqalzi", "EMEA/H/C/006770"),
    ("Romvimza", "EMEA/H/C/006363"),
    ("Turalio", "EMEA/H/C/004832"),
    ("Pimjetmi", "EMEA/H/C/006383"),
    ("Keytruda", "EMEA/H/C/003820"),
];

pub(super) fn trial() -> libtest_mimic::Trial {
    super::super::transcript::trial("drug-name-search/ema-five-searches-at-once", || {
        five_at_once().map_err(Into::into)
    })
}

fn five_at_once() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({
        "drug_name_lookup_seconds": 1,
        "mcp_tool_mode": "typed",
        "mcp_catalog": "full"
    }))
    .map_err(|e| e.to_string())?;
    let replay = fixtures().join("replies/drug/ema-flags-and-disease");
    let globals = env.globals(Some(&replay), false);
    let mut sync_args = globals.clone();
    sync_args.extend(["sync".into(), "ema".into()]);
    let synced = invoke(&env, sync_args, 0)?;
    if synced.get("status") != Some(&json!("complete")) {
        return Err(format!("sync ema did not complete: {synced}"));
    }

    let frames: Vec<Value> = NAMES
        .iter()
        .enumerate()
        .map(|(index, (name, _))| {
            request(
                json!(index + 1),
                "tools/call",
                json!({
                    "name": "drug",
                    "arguments": {
                        "action": "search",
                        "search": {
                            "query": name,
                            "source": "ema"
                        }
                    }
                }),
            )
        })
        .collect();

    let replies = exchange_with_globals(&env, &frames, &globals)?;
    if replies.len() != NAMES.len() {
        return Err(format!(
            "expected {} replies, got {}: {replies:?}",
            NAMES.len(),
            replies.len()
        ));
    }

    for (index, (name, expected_id)) in NAMES.iter().enumerate() {
        check_reply(&replies, index + 1, name, expected_id)?;
    }
    Ok(())
}

fn check_reply(replies: &[Value], id: usize, name: &str, expected_id: &str) -> Result<(), String> {
    let id = json!(id);
    let reply = replies
        .iter()
        .find(|frame| frame.get("id") == Some(&id))
        .ok_or_else(|| format!("missing reply for {name} (id {id})"))?;
    let body = reply
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("missing structuredContent for {name}: {reply}"))?;
    let sources = body
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing sources for {name}: {body}"))?;
    let first = sources.first();
    if body.get("status") != Some(&json!("complete"))
        || sources.len() != 1
        || first.and_then(|source| source.get("source")) != Some(&json!("ema"))
        || first.and_then(|source| source.get("state")) != Some(&json!("ok"))
        || body.pointer("/result/total") != Some(&json!(1))
        || body.pointer("/result/items/0/id") != Some(&json!(expected_id))
        || body.pointer("/result/items/0/matched_name") != Some(&json!("brand"))
    {
        return Err(format!(
            "parallel EMA search for {name} did not answer locally with brand label: {body}"
        ));
    }
    Ok(())
}
