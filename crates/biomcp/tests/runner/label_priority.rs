//! Feature drug-label: native indication discovery precedes incidental text in both tool modes.
use super::super::{
    launch::{Environment, fixtures},
    mcp::{exchange_with_globals, request},
};
use crate::runner::transcript::trial as transcript_trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check = Result<(), String>;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("drug-label/native-name-fallback", || {
            display_names().map_err(Into::into)
        }),
        transcript_trial("drug-label/indication-priority-and-native-pages", || {
            check().map_err(Into::into)
        }),
    ]
}

fn check() -> Check {
    let mut failures = Vec::new();
    for mode in ["single", "typed"] {
        let env = Environment::new().map_err(|e| e.to_string())?;
        env.config(&json!({"mcp_tool_mode":mode}))
            .map_err(|e| e.to_string())?;
        for (query, offset, total, names) in [
            ("pancreatic", 0, 3, vec![Some("Indication therapy"), None]),
            ("pancreatic", 2, 3, vec![None]),
            ("pancreatic", 3, 3, vec![]),
            (
                "melanoma",
                0,
                1,
                vec![Some("Melanoma reference formulation")],
            ),
        ] {
            let reply = search(&env, mode, query, offset)?;
            let actual = reply
                .pointer("/result/items")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|row| row.get("name").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if actual != names
                || reply.pointer("/page/total") != Some(&json!(total))
                || reply.pointer("/result/total") != Some(&json!(total))
                || reply.pointer("/page/returned") != Some(&json!(names.len()))
                || reply.get("status") != Some(&json!("complete"))
            {
                failures.push(format!("{mode} {query} offset {offset}: expected names {names:?} and total {total}; got {reply}"));
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn search(env: &Environment, mode: &str, query: &str, offset: u32) -> Result<Value, String> {
    let params = if mode == "single" {
        json!({"name":"biomcp","arguments":{"args":["search","drug",query,"--source","openfda-label","--limit","2","--offset",offset.to_string()]}})
    } else {
        crate::runner::protocol::typed_catalog::entity(
            "search_drug",
            json!({"query":query,"source":"openfda-label","limit":2,"offset":offset}),
        )
    };
    let replay = fixtures().join("replies/drug/label-priority");
    let replies = exchange_with_globals(
        env,
        &[request(json!(1), "tools/call", params)],
        &env.globals(Some(&replay), false),
    )?;
    let reply = replies.first().ok_or("search reply missing")?;
    if reply.pointer("/result/isError") != Some(&json!(false)) {
        return Err(format!("search failed: {reply}"));
    }
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or("search envelope missing".into())
}

// Exact reported command, using its unchanged retained native ten-row page.
fn display_names() -> Check {
    let mut failures = Vec::new();
    for mode in ["single", "typed"] {
        let env = Environment::new().map_err(|e| e.to_string())?;
        env.config(&json!({"mcp_tool_mode":mode}))
            .map_err(|e| e.to_string())?;
        let params = if mode == "single" {
            json!({"name":"biomcp","arguments":{"args":["search","drug","chronic myeloid leukemia","--source","openfda-label"]}})
        } else {
            crate::runner::protocol::typed_catalog::entity(
                "search_drug",
                json!({"query":"chronic myeloid leukemia","source":"openfda-label"}),
            )
        };
        let replay = fixtures().join("replies/drug/label-display");
        let replies = exchange_with_globals(
            &env,
            &[request(json!(1), "tools/call", params)],
            &env.globals(Some(&replay), false),
        )?;
        let reply = replies.first().ok_or("display-name reply missing")?;
        let body = reply
            .pointer("/result/structuredContent")
            .ok_or("display-name envelope missing")?;
        if reply.pointer("/result/isError") != Some(&json!(false))
            || body.pointer("/page/returned") != Some(&json!(10))
            || body.pointer("/page/total") != Some(&json!(109))
        {
            return Err(format!("{mode} native label page changed: {reply}"));
        }
        let id = "4764f37b-c9e6-4ede-bcc2-8a03b7c521df";
        // The retained row has no brand or generic and no display panel or indications text
        // naming it, so it has no name rather than its set ID as one (1060).
        let name = body.pointer("/result/items/3/name");
        if body.pointer("/result/items/3/id") != Some(&json!(id)) || name.is_some() {
            failures.push(format!(
                "{mode}: SPL {id} without a name in its retained fields must omit the name; got {name:?}"
            ));
        }
        let kinds: Vec<_> = body
            .pointer("/next")
            .and_then(Value::as_array)
            .map(|steps| {
                steps
                    .iter()
                    .filter_map(|step| step.get("kind").and_then(Value::as_str))
                    .collect()
            })
            .unwrap_or_default();
        let expected: &[&str] = if mode == "single" {
            &["disambiguate", "page"]
        } else {
            &["disambiguate", "page", "save"]
        };
        if kinds != expected {
            failures.push(format!(
                "{mode}: ten-row openfda-label search page must bound next to {expected:?}; got {kinds:?}"
            ));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}
