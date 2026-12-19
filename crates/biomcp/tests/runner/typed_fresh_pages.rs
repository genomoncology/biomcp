//! Outside-in checks for CLI batch continuation globals and typed MCP `--fresh` page steps.
use crate::runner::{
    http::Server,
    launch::{Environment, fixtures},
    mcp::{exchange_with_globals, request},
    transcript::trial,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        trial("drug-approvals/cli-globals-and-exclusions", || {
            cli_drug_globals_and_exclusions()?;
            explicit_batch_limits_override_cli_and_mcp().map_err(Into::into)
        }),
        trial("mcp-parity/typed-fresh-batch-pages", || {
            typed_stdio_fresh_trial_pages()?;
            typed_stdio_fresh_drug_pages()?;
            hosted_still_refuses_fresh_pages().map_err(Into::into)
        }),
    ]
}

fn cli_drug_globals_and_exclusions() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let config_path = env.root().join("batch-policy.json");
    fs::write(&config_path, br#"{"drug_batch_bytes":4096}"#).map_err(|error| error.to_string())?;
    let config_str = config_path.to_string_lossy().into_owned();

    // 1. Verify `--config` (small drug_batch_bytes) and `--disable-sources` stay intact across follow.
    let budget_replay = fixtures().join("replies/drug/batch-drugsfda-budget");
    let first = run_cli(
        &env,
        &budget_replay,
        &[
            "--config",
            &config_str,
            "--disable-sources",
            "chembl",
            "get",
            "drug",
            "NDA201001",
            "NDA201002",
            "NDA201003",
            "approvals",
        ],
    )?;
    expect(&first, "/page/returned", &json!(1))?;
    expect(&first, "/page/total", &json!(3))?;
    expect(&first, "/page/truncated", &json!(true))?;
    let step_args = page_cli_args(&first)?;
    assert_flag_pair(&step_args, "--config", &config_str)?;
    assert_flag_pair(&step_args, "--disable-sources", "chembl")?;

    let second = run_cli_vec(&env, &budget_replay, &step_args)?;
    // If `--config` were dropped, default 16 KiB would return both NDA201002 and NDA201003.
    expect(&second, "/page/returned", &json!(1))?;
    expect(&second, "/page/total", &json!(2))?;
    expect(&second, "/page/truncated", &json!(true))?;
    expect(&second, "/result/items/0/input", &json!("NDA201002"))?;

    // 2. Verify an excluded source (`drugsfda`) stays disabled on the followed page.
    let markets_replay = fixtures().join("replies/drug/markets");
    let first_markets = run_cli(
        &env,
        &markets_replay,
        &[
            "--config",
            &config_str,
            "--disable-sources",
            "drugsfda",
            "get",
            "drug",
            "dolutegravir",
            "imatinib",
            "dolutegravir",
            "imatinib",
            "dolutegravir",
            "imatinib",
            "markets",
        ],
    )?;
    expect(&first_markets, "/page/truncated", &json!(true))?;
    assert_source_disabled(&first_markets, "drugsfda")?;
    let markets_args = page_cli_args(&first_markets)?;
    assert_flag_pair(&markets_args, "--config", &config_str)?;
    assert_flag_pair(&markets_args, "--disable-sources", "drugsfda")?;

    let second_markets = run_cli_vec(&env, &markets_replay, &markets_args)?;
    assert_source_disabled(&second_markets, "drugsfda")?;
    Ok(())
}

fn explicit_batch_limits_override_cli_and_mcp() -> Result<(), String> {
    explicit_batch_limits_override_cli()?;
    explicit_batch_limits_override_mcp()
}

fn explicit_batch_limits_override_cli() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let cap_16k = env.root().join("cap-16k.json");
    fs::write(
        &cap_16k,
        br#"{"trial_batch_bytes":16384,"drug_batch_bytes":16384}"#,
    )
    .map_err(|error| error.to_string())?;
    let cap_16k_str = cap_16k.to_string_lossy().into_owned();

    let trial_replay = fixtures().join("replies/trial/get/synthetic-batch-flow");
    let cli_trials = run_cli(
        &env,
        &trial_replay,
        &[
            "--config",
            &cap_16k_str,
            "get",
            "trial",
            "NCT04184622",
            "NCT04657003",
            "NCT04657016",
            "NCT04660643",
            "NCT05412004",
            "NCT05556512",
            "NCT05822830",
            "flow",
        ],
    )?;
    expect(&cli_trials, "/page/returned", &json!(3))?;
    expect(&cli_trials, "/page/total", &json!(7))?;
    expect(&cli_trials, "/page/truncated", &json!(true))?;

    let drug_replay = fixtures().join("replies/drug/batch-drugsfda-budget");
    let cli_drugs = run_cli(
        &env,
        &drug_replay,
        &[
            "--config",
            &cap_16k_str,
            "get",
            "drug",
            "NDA201001",
            "NDA201002",
            "NDA201003",
            "NDA201004",
            "NDA201005",
            "approvals",
        ],
    )?;
    expect(&cli_drugs, "/page/returned", &json!(2))?;
    expect(&cli_drugs, "/page/total", &json!(5))?;
    expect(&cli_drugs, "/page/truncated", &json!(true))
}

fn explicit_batch_limits_override_mcp() -> Result<(), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let cap_40k = env.root().join("cap-40k.json");
    fs::write(
        &cap_40k,
        br#"{"trial_batch_bytes":40960,"drug_batch_bytes":40960}"#,
    )
    .map_err(|error| error.to_string())?;
    let cap_40k_str = cap_40k.to_string_lossy().into_owned();

    let (trial_env, trial_globals) = stdio_replay(
        "trial/get/synthetic-batch-flow",
        &["--config", &cap_40k_str],
    )?;
    let mcp_trials = stdio_call(
        &trial_env,
        &trial_globals,
        json!({
            "name": "trial",
            "arguments": {
                "action": "get",
                "get": {
                    "input": [
                        "NCT04184622", "NCT04657003", "NCT04657016", "NCT04660643",
                        "NCT05412004", "NCT05556512", "NCT05822830"
                    ],
                    "section": ["flow"]
                }
            }
        }),
    )?;
    expect(&mcp_trials, "/page/returned", &json!(7))?;
    expect(&mcp_trials, "/page/total", &json!(7))?;

    let (drug_env, drug_globals) =
        stdio_replay("drug/batch-drugsfda-budget", &["--config", &cap_40k_str])?;
    let mcp_drugs = stdio_call(
        &drug_env,
        &drug_globals,
        json!({
            "name": "drug",
            "arguments": {
                "action": "get",
                "get": {
                    "id": ["NDA201001", "NDA201002", "NDA201003", "NDA201004", "NDA201005"],
                    "section": ["approvals"]
                }
            }
        }),
    )?;
    expect(&mcp_drugs, "/page/returned", &json!(5))?;
    expect(&mcp_drugs, "/page/total", &json!(5))
}

fn typed_stdio_fresh_trial_pages() -> Result<(), String> {
    let ids = [
        "NCT04184622",
        "NCT04657003",
        "NCT04657016",
        "NCT04660643",
        "NCT05412004",
        "NCT05556512",
        "NCT05822830",
    ];
    // Case A: explicit `--fresh` via `biomcp` tool in typed stdio MCP.
    let (env, globals) = stdio_replay("trial/get/synthetic-batch-flow", &[])?;
    let mut args = vec!["--fresh", "get", "trial"];
    args.extend(ids);
    args.push("flow");
    let first = stdio_call(
        &env,
        &globals,
        json!({"name": "biomcp", "arguments": {"args": args}}),
    )?;
    let step = fresh_page_step(&first, "NCT04660643")?;
    let next = follow_stdio(&env, &globals, step)?;
    expect(&next, "/status", &json!("complete"))?;
    expect(&next, "/result/items/0/input", &json!("NCT04660643"))?;

    // Case B: stdio server launched with `--fresh` global + typed `trial` entity tool.
    let (env, globals) = stdio_replay("trial/get/synthetic-batch-flow", &["--fresh"])?;
    let first = stdio_call(
        &env,
        &globals,
        json!({"name": "trial", "arguments": {"action": "get", "get": {"input": ids, "section": ["flow"]}}}),
    )?;
    let step = fresh_page_step(&first, "NCT04660643")?;
    let next = follow_stdio(&env, &globals, step)?;
    expect(&next, "/status", &json!("complete"))?;
    expect(&next, "/result/items/0/input", &json!("NCT04660643"))?;
    Ok(())
}

fn typed_stdio_fresh_drug_pages() -> Result<(), String> {
    let ids = [
        "NDA201001",
        "NDA201002",
        "NDA201003",
        "NDA201004",
        "NDA201005",
    ];
    // Case A: explicit `--fresh` via `biomcp` tool in typed stdio MCP.
    let (env, globals) = stdio_replay("drug/batch-drugsfda-budget", &[])?;
    let mut args = vec!["--fresh", "get", "drug"];
    args.extend(ids);
    args.push("approvals");
    let first = stdio_call(
        &env,
        &globals,
        json!({"name": "biomcp", "arguments": {"args": args}}),
    )?;
    let step = fresh_page_step(&first, "NDA201003")?;
    let next = follow_stdio(&env, &globals, step)?;
    expect(&next, "/status", &json!("complete"))?;
    expect(&next, "/result/items/0/input", &json!("NDA201003"))?;

    // Case B: stdio server launched with `--fresh` global + typed `drug` entity tool.
    let (env, globals) = stdio_replay("drug/batch-drugsfda-budget", &["--fresh"])?;
    let first = stdio_call(
        &env,
        &globals,
        json!({"name": "drug", "arguments": {"action": "get", "get": {"id": ids, "section": ["approvals"]}}}),
    )?;
    let step = fresh_page_step(&first, "NDA201003")?;
    let next = follow_stdio(&env, &globals, step)?;
    expect(&next, "/status", &json!("complete"))?;
    expect(&next, "/result/items/0/input", &json!("NDA201003"))?;
    Ok(())
}

fn hosted_still_refuses_fresh_pages() -> Result<(), String> {
    let replay = fixtures().join("replies/drug/batch-drugsfda-budget");
    let server = Server::configured_globals(
        "127.0.0.1:0",
        Some(json!({"mcp_tool_mode": "typed"})),
        Some(replay),
        None,
        None,
        &["--hosted".into()],
    )?;
    let refused_frame = request(
        json!(1),
        "tools/call",
        json!({
            "name": "biomcp",
            "arguments": {"args": ["--fresh", "get", "drug", "NDA201001", "NDA201002", "NDA201003", "approvals"]}
        }),
    );
    let (_, refused_reply) = server.request("POST", "/mcp", &refused_frame.to_string())?;
    let refused = refused_reply
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("missing hosted refusal reply: {refused_reply}"))?;
    expect(refused, "/status", &json!("usage"))?;
    expect(refused, "/error/code", &json!("usage.mcp_unavailable"))?;

    let normal_frame = request(
        json!(2),
        "tools/call",
        json!({
            "name": "drug",
            "arguments": {
                "action": "get",
                "get": {
                    "id": ["NDA201001", "NDA201002", "NDA201003", "NDA201004", "NDA201005"],
                    "section": ["approvals"]
                }
            }
        }),
    );
    let (_, normal_reply) = server.request("POST", "/mcp", &normal_frame.to_string())?;
    let normal = normal_reply
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("missing hosted batch reply: {normal_reply}"))?;
    expect(normal, "/status", &json!("complete"))?;
    let step = normal
        .pointer("/next/0")
        .ok_or_else(|| format!("hosted batch missing page step: {normal}"))?;
    expect(step, "/kind", &json!("page"))?;
    expect(step, "/name", &json!("drug"))?;
    if step.to_string().contains("--fresh") {
        return Err(format!("hosted page step leaked --fresh: {step}"));
    }
    Ok(())
}

fn run_cli(env: &Environment, replay: &std::path::Path, args: &[&str]) -> Result<Value, String> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    run_cli_vec(env, replay, &owned)
}

fn run_cli_vec(
    env: &Environment,
    replay: &std::path::Path,
    args: &[String],
) -> Result<Value, String> {
    let mut full = env.globals(Some(replay), false);
    full.extend(args.iter().cloned());
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &full)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "CLI failed ({:?}) for {args:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout)
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
}

fn page_cli_args(reply: &Value) -> Result<Vec<String>, String> {
    let step = reply
        .pointer("/next/0")
        .ok_or_else(|| format!("missing next[0] page step: {reply}"))?;
    expect(step, "/kind", &json!("page"))?;
    step.get("args")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing args on page step: {step}"))?
        .iter()
        .map(|word| {
            word.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("non-string arg: {word}"))
        })
        .collect()
}

fn assert_flag_pair(args: &[String], flag: &str, expected: &str) -> Result<(), String> {
    let found = args
        .windows(2)
        .any(|pair| matches!(pair, [a, b] if a == flag && b == expected));
    if !found {
        return Err(format!(
            "expected {flag} {expected} in continuation args, got {args:?}"
        ));
    }
    Ok(())
}

fn assert_source_disabled(reply: &Value, source_name: &str) -> Result<(), String> {
    let items = reply
        .pointer("/result/items")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing batch items: {reply}"))?;
    if items.is_empty() {
        return Err(format!("empty batch items: {reply}"));
    }
    for item in items {
        let disabled = item
            .get("sources")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|row| {
                row.get("source").and_then(Value::as_str) == Some(source_name)
                    && row.get("state").and_then(Value::as_str) == Some("skipped")
                    && row.get("reason").and_then(Value::as_str) == Some("disabled")
            });
        if !disabled {
            return Err(format!(
                "expected {source_name} skipped/disabled on batch item: {item}"
            ));
        }
    }
    Ok(())
}

fn stdio_replay(path: &str, extra: &[&str]) -> Result<(Environment, Vec<String>), String> {
    let env = Environment::new().map_err(|error| error.to_string())?;
    let mut globals = env.globals(Some(&fixtures().join("replies").join(path)), false);
    globals.extend(["--tool-mode", "typed"].map(str::to_owned));
    globals.extend(extra.iter().map(|arg| (*arg).to_owned()));
    Ok((env, globals))
}

fn stdio_call(env: &Environment, globals: &[String], params: Value) -> Result<Value, String> {
    let replies = exchange_with_globals(env, &[request(json!(1), "tools/call", params)], globals)?;
    replies
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .cloned()
        .ok_or_else(|| format!("missing structured reply: {replies:?}"))
}

fn follow_stdio(env: &Environment, globals: &[String], step: &Value) -> Result<Value, String> {
    let name = step.get("name").ok_or("continuation tool name")?;
    let arguments = step.get("arguments").ok_or("continuation arguments")?;
    stdio_call(env, globals, json!({"name": name, "arguments": arguments}))
}

fn fresh_page_step<'a>(reply: &'a Value, expected_id: &str) -> Result<&'a Value, String> {
    let step = reply
        .pointer("/next/0")
        .ok_or_else(|| format!("missing --fresh page step in typed stdio MCP reply: {reply}"))?;
    expect(step, "/kind", &json!("page"))?;
    expect(step, "/name", &json!("biomcp"))?;
    let args = step
        .pointer("/arguments/args")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing arguments.args on page step: {step}"))?;
    let has_fresh = args.iter().any(|word| word.as_str() == Some("--fresh"));
    let has_id = args.iter().any(|word| word.as_str() == Some(expected_id));
    if !has_fresh || !has_id {
        return Err(format!(
            "expected --fresh and {expected_id} in page step args, got {step}"
        ));
    }
    Ok(step)
}

fn expect(reply: &Value, path: &str, expected: &Value) -> Result<(), String> {
    let actual = reply.pointer(path);
    if actual != Some(expected) {
        return Err(format!(
            "{path} should be {expected}, got {actual:?} in {reply}"
        ));
    }
    Ok(())
}
