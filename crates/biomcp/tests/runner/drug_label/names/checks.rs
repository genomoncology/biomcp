use super::{Check, Environment, Value, args, invoke, json, selector, setup};
pub(super) fn complete() -> Check {
    let (env, stub) = setup(0, json!({}))?;
    let literal = invoke(&env, args(false), 0)?;
    if literal.pointer("/page/total") != Some(&json!(1)) {
        return Err(format!("literal changed {literal}"));
    }
    let mut words = args(true);
    words.extend(["--indication".into(), "Synthetic indication".into()]);
    let first = invoke(&env, words.clone(), 0)?;
    let mcp = crate::runner::mcp::call_with_globals(&env, &words, false, &[])?;
    for value in [&first, &mcp] {
        if value.pointer("/page/total") != Some(&json!(2))
            || !selector(value)?.contains("Brand name")
            || !selector(value)?.contains("indications_and_usage:\"Synthetic indication\"")
            || value.pointer("/query/name_snapshot").is_none()
            || !value.to_string().contains("drug-name-search")
        {
            return Err(format!(
                "expanded native union or disclosure missing {value}"
            ));
        }
    }
    typed(&env)?;
    let second = invoke(&env, crate::runner::action(&first, "page")?, 0)?;
    if selector(&first)? != selector(&second)?
        || second.pointer("/page/offset") != Some(&json!(1))
        || first.pointer("/result/items/0/id") == second.pointer("/result/items/0/id")
        || second.pointer("/result/items/0/matched_name").is_some()
        || second
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(|steps| steps.iter().any(|s| s.get("kind") == Some(&json!("page"))))
    {
        return Err(format!(
            "native identity or exhausted page changed {second}"
        ));
    }
    identities(&env, &first, &second)?;
    snapshots(&env, &first)?;
    native(&stub.finish()?, selector(&first)?)?;
    Ok(())
}
fn snapshots(env: &Environment, first: &Value) -> Check {
    let next = crate::runner::action(first, "page")?;
    let index = next
        .iter()
        .position(|s| s == "--name-snapshot")
        .ok_or("snapshot")?;
    // A later page typed without its snapshot looks the names up again.
    let mut missing = next.clone();
    missing.drain(index..=index + 1);
    let fresh = invoke(env, missing, 0)?;
    if selector(&fresh)? != selector(first)? {
        return Err(format!(
            "a page without its snapshot searched other names: {fresh}"
        ));
    }
    let mut bad = next.clone();
    *bad.get_mut(index + 1).ok_or("value")? = "0".repeat(64);
    let failed = invoke(env, bad, 3)?;
    crate::runner::action(&failed, "restart")?;
    for disabled in ["mychem", "drugcentral", "openfda-label"] {
        let mut bad = next.clone();
        bad.extend(["--disable-sources".into(), disabled.into()]);
        let failed = invoke(env, bad, 3)?;
        crate::runner::action(&failed, "restart")?;
    }
    let mut changed = next;
    let field = changed
        .iter()
        .position(|word| word == "--indication")
        .ok_or("indication")?;
    *changed.get_mut(field + 1).ok_or("indication value")? = "Changed".into();
    let failed = invoke(env, changed, 3)?;
    crate::runner::action(&failed, "restart")?;
    let mut bad = args(false);
    bad.extend(["--name-snapshot".into(), "synthetic-missing".into()]);
    invoke(env, bad, 2)?;
    Ok(())
}
pub(super) fn controls() -> Check {
    for mode in [1, 2, 3, 4, 5, 6] {
        let (env, stub) = setup(mode, json!({}))?;
        let value = invoke(&env, args(true), if mode == 6 { 4 } else { 0 })?;
        if mode == 6 && value.get("status") != Some(&json!("failed")) {
            return Err("lookup hid primary failure".into());
        }
        if mode != 6 {
            let expression = selector(&value)?;
            // A lookup cut short (1) or unreadable (3) did not finish, so the typed-name search
            // is partial at the label's name notice.
            let unfinished = [1, 3].contains(&mode);
            let status = if unfinished { "partial" } else { "complete" };
            let incomplete = unfinished.then_some("openfda-label");
            if expression.len() > 4096
                || mode == 4 && expression.contains("Long alias")
                || [1, 2, 3].contains(&mode) && expression.contains("Brand name")
                || value.get("status") != Some(&json!(status))
                || value
                    .pointer("/incomplete/0/source")
                    .and_then(Value::as_str)
                    != incomplete
                || mode == 5 && !expression.contains(r#"Brand \"quoted\" \\name"#)
            {
                return Err(format!("uncertainty or bound dishonest {value}"));
            }
        }
        stub.finish()?;
    }
    let (env, stub) = setup(0, json!({"drug_search_name_limit":1}))?;
    let value = invoke(&env, args(true), 0)?;
    if selector(&value)?.contains("Brand name") {
        return Err("configured name cap ignored".into());
    }
    stub.finish()?;
    let (env, stub) = setup(0, json!({"disable_sources":["mychem","chembl"]}))?;
    let value = invoke(&env, args(true), 0)?;
    if selector(&value)?.contains("Brand name") {
        return Err("disabled discovery supplied names".into());
    }
    stub.finish()?;
    Ok(())
}
pub(super) fn tier() -> Check {
    // No label states either name, so the typed name's own search would reach label text;
    // the widened search takes the same step and keeps it on the next page.
    let (env, stub) = setup(7, json!({}))?;
    let first = invoke(&env, args(true), 0)?;
    if selector(&first)?.contains("openfda.") || first.pointer("/page/total") != Some(&json!(2)) {
        return Err(format!(
            "empty name step did not advance to label text: {first}"
        ));
    }
    let mut next = crate::runner::action(&first, "page")?;
    next.push("--fresh".into());
    let second = invoke(&env, next, 0)?;
    if selector(&first)? != selector(&second)? {
        return Err("selected native step changed".into());
    }
    let requests = stub.finish()?;
    // One resolution: the phrase lookup and the read of the record it found by key (1420).
    if requests
        .iter()
        .filter(|(_, s)| s.contains("/v1/query?") || s.contains("/v1/chem/"))
        .count()
        != 2
    {
        return Err("continuation re-resolved names".into());
    }
    // Only the brand's indication wording matches. The drug's names choose the step, not the
    // typed name alone, so the search stops at the brand's indication hits, as it would had the
    // brand been typed (1420 review).
    let (env, stub) = setup(9, json!({}))?;
    let first = invoke(&env, args(true), 0)?;
    if !selector(&first)?.contains("indications_and_usage")
        || first.pointer("/page/total") != Some(&json!(2))
    {
        return Err(format!(
            "the drug's names did not choose the brand's indication step: {first}"
        ));
    }
    stub.finish()?;
    Ok(())
}

fn typed(env: &Environment) -> Check {
    let path = env.root().join("config/biomcp/config.json");
    let mut config: Value =
        serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    config
        .as_object_mut()
        .ok_or("fixture config object")?
        .insert("mcp_tool_mode".into(), json!("typed"));
    env.config(&config).map_err(|e| e.to_string())?;
    let replies = crate::runner::mcp::exchange_with_globals(
        env,
        &[crate::runner::mcp::request(
            json!(1),
            "tools/call",
            json!({
                "name":"drug", "arguments":{"action":"search", "search":{
                    "query":"Typed drug", "source":"openfda-label", "limit":1,
                    "indication":"Synthetic indication"
                }}
            }),
        )],
        &[],
    )?;
    let value = replies
        .first()
        .and_then(|value| value.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("no typed label result: {replies:?}"))?;
    if value.pointer("/page/total") != Some(&json!(2)) || !selector(value)?.contains("Brand name") {
        return Err(format!("typed expansion differs: {value}"));
    }
    Ok(())
}

fn identities(env: &Environment, first: &Value, second: &Value) -> Check {
    for (value, id, version, date) in [
        (
            first,
            "095a08ac-cf0e-497e-a682-ddef38d6b29c",
            "7",
            "2021-06-15",
        ),
        (
            second,
            "a454cd24-0c6d-46e8-b1e4-197388606175",
            "38",
            "2026-04-24",
        ),
    ] {
        if value.pointer("/result/items/0/id") != Some(&json!(id))
            || value.pointer("/result/items/0/version") != Some(&json!(version))
        {
            return Err(format!("native SPL identity or version changed: {value}"));
        }
        let get = crate::runner::action(value, "disambiguate")?;
        if get.get(2).map(String::as_str) != Some(id) {
            return Err(format!("SPL read was expanded: {get:?}"));
        }
        let card = invoke(env, get, 0)?;
        if card.pointer("/result/updated") != Some(&json!(date))
            || card.pointer("/result/header/version") != Some(&json!(version))
        {
            return Err(format!("SPL revisions were conflated: {card}"));
        }
    }
    Ok(())
}
fn native(requests: &[(String, String)], expected: &str) -> Check {
    let mut exact_pages = 0;
    for (_, request) in requests {
        let target = request.split_whitespace().nth(1).ok_or("native request")?;
        if !target.starts_with("/drug/label.json?") {
            continue;
        }
        let url = url::Url::parse(&format!("https://synthetic.test{target}"))
            .map_err(|e| e.to_string())?;
        let selector = url
            .query_pairs()
            .find(|(key, _)| key == "search")
            .ok_or("native selector")?
            .1;
        if !selector.contains("Brand name") {
            continue;
        }
        if !selector.contains("indications_and_usage:\"Synthetic indication\"") {
            return Err(format!(
                "widened label request lost the indication: {selector}"
            ));
        }
        if selector == expected || selector.contains(" AND NOT ") {
            continue;
        }
        exact_pages += 1;
        // Exact name fields compare letter case as stored, so each name is asked in each case.
        if !selector.contains("openfda.brand_name.exact:\"BRAND NAME\"")
            || !selector.contains("openfda.generic_name.exact:\"typed drug\"")
        {
            return Err(format!(
                "widened exact names were not asked in each letter case: {selector}"
            ));
        }
    }
    if exact_pages != 2 {
        return Err(format!(
            "expected initial and following exact-name pages; got {exact_pages}"
        ));
    }
    Ok(())
}
pub(super) fn refused() -> Check {
    let (env, stub) = setup(8, json!({}))?;
    let first = invoke(&env, args(true), 0)?;
    if first.get("status") != Some(&json!("complete"))
        || selector(&first)?.contains("Brand name")
        || !first
            .to_string()
            .contains("provider rejected the other names; typed only")
    {
        return Err(format!(
            "refused widening did not fall back to the typed name {first}"
        ));
    }
    stub.finish()?;
    Ok(())
}
