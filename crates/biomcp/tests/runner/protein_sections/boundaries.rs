use super::{Environment, Stub, Value, call, entry, json, setup};
pub(super) fn features() -> Result<(), String> {
    let stub = Stub::for_sources(
        &[
            "rest.uniprot.org",
            "www.ebi.ac.uk",
            "version-12-5.string-db.org",
        ],
        |_| "application/json",
        |request| {
            if request.contains("/interpro/") {
                Ok(json!({"count":0,"next":null,"results":[]}).to_string())
            } else if request.contains("/interaction_partners") {
                Ok("[]".to_owned())
            } else if request.contains("/chembl/") {
                Ok(json!({"page_meta":{"limit":5,"offset":0,"total_count":0,"next":null,"previous":null},"targets":[]}).to_string())
            } else if request.contains("/complex-ws/") {
                Ok(json!({"size":0,"totalNumberOfResults":0,"elements":[]}).to_string())
            } else {
                Ok(entry().to_string())
            }
        },
    )?;
    let env = setup(&stub)?;
    let first = call(
        &env,
        None,
        &["protein", "features", "P00533", "--limit", "1"],
        0,
    )?;
    super::super::protein_budgets::check(&first, "section-boundary/first", "cli")?;
    super::super::protein_coordinates::check(
        &env,
        &["protein", "features", "P00533", "--limit", "1"],
        &first,
    )?;
    coordinates(&env)?;
    retained(&env, &first)?;
    section_context(&env)?;
    retained_relations(&env)?;
    usage(&env)?;
    // One request per source, plus InterPro's count of unintegrated signatures.
    if stub.finish()?.len() != 6 {
        return Err("retained entry sections repeated provider requests".into());
    }
    Ok(())
}
fn coordinates(env: &Environment) -> Result<(), String> {
    for (position, expected) in [(9, 0), (10, 1), (20, 1), (21, 0)] {
        let value = call(
            env,
            None,
            &[
                "protein",
                "features",
                "P00533",
                "--type",
                "Domain",
                "--position",
                &position.to_string(),
            ],
            0,
        )?;
        super::super::protein_budgets::check(
            &value,
            &format!("section-boundary/position-{position}"),
            "cli",
        )?;
        if value.pointer("/page/total") != Some(&json!(expected)) {
            return Err(format!(
                "inclusive native coordinate or sequence identity changed: {value}"
            ));
        }
    }
    let uncertain = call(
        env,
        None,
        &[
            "protein",
            "features",
            "P00533",
            "--type",
            "Region",
            "--position",
            "15",
        ],
        0,
    )?;
    super::super::protein_budgets::check(&uncertain, "section-boundary/uncertain", "cli")?;
    if uncertain.pointer("/page/total") != Some(&json!(1)) {
        return Err("uncertain containment was guessed or a proved interval was lost".into());
    }
    Ok(())
}
fn retained(env: &Environment, first: &Value) -> Result<(), String> {
    let repeated = call(
        env,
        None,
        &["protein", "features", "P00533", "--limit", "1"],
        0,
    )?;
    if first.pointer("/page/pool/id") != repeated.pointer("/page/pool/id")
        || first.pointer("/result/items") != repeated.pointer("/result/items")
    {
        return Err(format!("healthy protein window was rebuilt: {repeated}"));
    }
    let pool = first
        .pointer("/page/pool/id")
        .and_then(Value::as_str)
        .ok_or("feature pool")?;
    let mismatch = call(
        env,
        None,
        &[
            "protein",
            "structures",
            "P00533",
            "--limit",
            "1",
            "--pool",
            pool,
        ],
        2,
    )?;
    super::super::protein_budgets::check(&mismatch, "section-boundary/mismatched-pool", "cli")?;
    if mismatch.pointer("/error/code") != Some(&json!("usage.pool_mismatch")) {
        return Err("section pool accepted another selector".into());
    }
    // A page past the end of a pooled collection is empty with its total (1061).
    let past = call(
        env,
        None,
        &[
            "protein", "features", "P00533", "--limit", "1", "--pool", pool, "--offset", "100",
        ],
        0,
    )?;
    if past.pointer("/page/returned") != Some(&json!(0))
        || past.pointer("/page/offset") != Some(&json!(100))
    {
        return Err("a page past the end was not empty".into());
    }
    let next = super::super::action(first, "page")?;
    let words: Vec<_> = next.iter().map(String::as_str).collect();
    let page = call(env, None, &words, 0)?;
    super::super::protein_budgets::check(&page, "section-boundary/next", "cli")?;
    if page.pointer("/result/items/0/feature/kind/label") != Some(&json!("Region"))
        || page.pointer("/page/pool/id").and_then(Value::as_str) != Some(pool)
    {
        return Err("feature continuation lost source order or retained identity".into());
    }
    Ok(())
}
fn section_context(env: &Environment) -> Result<(), String> {
    let all = call(env, None, &["get", "protein", "P00533", "all"], 0)?;
    super::super::protein_budgets::check(&all, "section-boundary/all", "cli")?;
    if all.pointer("/result/items/0/sections/structures/data/items/0/id") != Some(&json!("1ABC"))
        || all.pointer("/result/items/0/sections/function/data/items/1/molecule")
            != Some(&json!("Isoform 2"))
        || all.pointer("/result/items/0/sections/isoforms/data/items/0/ids/0")
            != Some(&json!("Q8N726"))
        // An isoform status outside UniProt's list is kept as written, never dropped.
        || all.pointer("/result/items/0/sections/isoforms/data/items/0/unlisted_sequence_status")
            != Some(&json!("Synthetic later status"))
        || all
            .pointer("/result/items/0/sections/isoforms/data/items/0/sequence_status")
            .is_some()
        || all
            .pointer("/result/items/0/sections/structures/data/items/0/properties")
            .is_some()
        || all.pointer("/result/coordinate_note").is_none()
    {
        return Err("native section facts were dropped or invented".into());
    }
    Ok(())
}
fn usage(env: &Environment) -> Result<(), String> {
    let past = call(
        env,
        None,
        &["protein", "features", "P00533", "--position", "31"],
        4,
    )?;
    super::super::protein_budgets::check(&past, "section-boundary/past-length", "cli")?;
    if past.pointer("/problems/0/field") != Some(&json!("position")) || past.get("result").is_some()
    {
        return Err("out-of-range position was admitted".into());
    }
    for args in [
        vec!["protein", "features", "P00533", "--position", "0"],
        vec!["protein", "features", "P00533-2", "--position", "10"],
    ] {
        call(env, None, &args, 2)?;
    }
    Ok(())
}

tool_only! {}

fn retained_relations(env: &Environment) -> Result<(), String> {
    for (section, pointer, expected) in [
        ("isoforms", "/result/items/0/ids/0", "Q8N726"),
        ("structures", "/result/items/0/id", "1ABC"),
    ] {
        let first = call(
            env,
            None,
            &["protein", section, "P00533", "--limit", "1"],
            0,
        )?;
        let pool = first
            .pointer("/page/pool/id")
            .and_then(Value::as_str)
            .ok_or("relation pool")?;
        let kept = call(
            env,
            None,
            &[
                "protein", section, "P00533", "--limit", "1", "--pool", pool, "--offset", "0",
            ],
            0,
        )?;
        if kept.pointer(pointer) != Some(&json!(expected))
            || kept.pointer("/page/pool/id").and_then(Value::as_str) != Some(pool)
        {
            return Err(format!(
                "retained {section} changed its source identity: {kept}"
            ));
        }
    }
    Ok(())
}
