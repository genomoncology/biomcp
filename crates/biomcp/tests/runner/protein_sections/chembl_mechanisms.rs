use super::{Environment, Stub, Value, call, json, setup};
use std::collections::BTreeMap;

const FOURTEEN: &[(&str, &str, Option<&str>)] = &[
    ("P48067", "SLC6A9", Some("CHEMBL2337")),
    ("P13196", "ALAS1", None),
    ("P22557", "ALAS2", None),
    ("P13716", "ALAD", Some("CHEMBL3126")),
    ("P08397", "HMBS", Some("CHEMBL3988601")),
    ("P10746", "UROS", Some("CHEMBL4433")),
    ("P06132", "UROD", Some("CHEMBL1681619")),
    ("P36551", "CPOX", Some("CHEMBL1681618")),
    ("P50336", "PPOX", Some("CHEMBL1926488")),
    ("P22830", "FECH", Some("CHEMBL3879831")),
    ("O75417", "POLQ", Some("CHEMBL6025")),
    ("P09874", "PARP1", Some("CHEMBL3105")),
    ("Q8N726", "CDKN2A", None),
    ("P00533", "EGFR", Some("CHEMBL203")),
];

pub(super) fn single_and_paging() -> Result<(), String> {
    let stub = chembl_stub(false)?;
    let env = setup(&stub)?;
    let one = call(&env, None, &["get", "protein", "P48067", "chembl"], 0)?;
    check_bitopertin(&one, "cli")?;
    let mcp_one = mcp_protein(&env, json!({"id": "P48067", "section": "chembl"}))?;
    check_bitopertin(&mcp_one, "mcp")?;

    let page1 = call(
        &env,
        None,
        &["get", "protein", "P48067", "chembl", "--section-limit", "2"],
        0,
    )?;
    if page1.pointer("/result/items/0/sections/chembl/data/mechanisms/data/total")
        != Some(&json!(3))
        || page1.pointer("/result/items/0/sections/chembl/data/mechanisms/data/offset")
            != Some(&json!(0))
        || page1
            .pointer("/result/items/0/sections/chembl/data/mechanisms/data/items")
            .and_then(Value::as_array)
            .map(Vec::len)
            != Some(2)
    {
        return Err(format!("first mechanism page wrong: {page1}"));
    }
    let next = super::super::action(&page1, "page")?;
    let next_words: Vec<_> = next.iter().map(String::as_str).collect();
    let page2 = call(&env, None, &next_words, 0)?;
    if page2.pointer("/result/items/0/sections/chembl/data/mechanisms/data/total")
        != Some(&json!(3))
        || page2.pointer("/result/items/0/sections/chembl/data/mechanisms/data/offset")
            != Some(&json!(2))
        || page2.pointer("/result/items/0/sections/chembl/data/mechanisms/data/items/0/drug")
            != Some(&json!("ORG-25935"))
        || page2.pointer(
            "/result/items/0/sections/chembl/data/mechanisms/data/items/0/molecule_chembl_id",
        ) != Some(&json!("CHEMBL4228124"))
    {
        return Err(format!("second mechanism page wrong: {page2}"));
    }
    let mcp_page2 = mcp_protein(
        &env,
        json!({"id": "P48067", "section": "chembl", "section_limit": 2, "section_offset": 2}),
    )?;
    if mcp_page2.pointer("/result/items/0/sections/chembl/data/mechanisms/data/items/0/drug")
        != Some(&json!("ORG-25935"))
    {
        return Err(format!("mcp second mechanism page wrong: {mcp_page2}"));
    }

    let zero = call(&env, None, &["get", "protein", "O75417", "chembl"], 0)?;
    if zero.pointer("/status") != Some(&json!("complete"))
        || zero.pointer("/result/items/0/sections/chembl/data/mechanisms/state")
            != Some(&json!("data"))
        || zero.pointer("/result/items/0/sections/chembl/data/mechanisms/data/total")
            != Some(&json!(0))
    {
        return Err(format!("zero-mechanism protein wrong: {zero}"));
    }

    let absent = call(&env, None, &["get", "protein", "Q8N726", "chembl"], 0)?;
    if absent.pointer("/status") != Some(&json!("complete"))
        || absent.pointer("/result/items/0/sections/chembl/state") != Some(&json!("empty"))
        || !has_filter_notice(&absent)
    {
        return Err(format!(
            "no-target protein wrong or missing filter notice: {absent}"
        ));
    }

    let refusal = call(&env, None, &["search", "drug", "--target", "CHEMBL2337"], 2)?;
    let msg = refusal
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !msg.contains("get protein") || !msg.contains("chembl") {
        return Err(format!(
            "search drug --target refusal did not name protein chembl route: {refusal}"
        ));
    }
    stub.finish()?;
    Ok(())
}

pub(super) fn failed_mechanisms_distinct_from_zero() -> Result<(), String> {
    let stub = chembl_stub(true)?;
    let env = setup(&stub)?;
    let failed = call(&env, None, &["get", "protein", "O75417", "chembl"], 0)?;
    if failed.pointer("/status") != Some(&json!("partial"))
        || failed.pointer("/result/items/0/sections/chembl/state") != Some(&json!("data"))
        || failed.pointer("/result/items/0/sections/chembl/data/items/0/id")
            != Some(&json!("CHEMBL6025"))
        || failed.pointer("/result/items/0/sections/chembl/data/mechanisms/state")
            != Some(&json!("unavailable"))
        || failed
            .pointer("/result/items/0/sections/chembl/data/mechanisms/data")
            .is_some()
    {
        return Err(format!(
            "failed mechanism read was not distinct from zero mechanisms: {failed}"
        ));
    }
    stub.finish()?;
    Ok(())
}

pub(super) fn fourteen_proteins_in_one_call() -> Result<(), String> {
    let stub = chembl_stub(false)?;
    let env = setup(&stub)?;
    let mut cli_args = vec!["get", "protein"];
    cli_args.extend(FOURTEEN.iter().map(|(acc, _, _)| *acc));
    cli_args.push("chembl");
    let cli = call(&env, None, &cli_args, 0)?;
    check_fourteen(&cli, "cli")?;

    let ids: Vec<_> = FOURTEEN.iter().map(|(acc, _, _)| *acc).collect();
    let mcp = mcp_protein(&env, json!({"id": ids, "section": "chembl"}))?;
    check_fourteen(&mcp, "mcp")?;

    let requests = stub.finish()?;
    let mech_calls = requests
        .iter()
        .filter(|(_, req)| req.contains("/chembl/api/data/mechanism.json"))
        .count();
    let mol_calls = requests
        .iter()
        .filter(|(_, req)| req.contains("/chembl/api/data/molecule.json"))
        .count();
    if mech_calls != 1 || mol_calls != 1 {
        return Err(format!(
            "14-protein call did not batch mechanisms/molecules (mech={mech_calls}, mol={mol_calls})"
        ));
    }
    Ok(())
}

fn check_bitopertin(reply: &Value, mode: &str) -> Result<(), String> {
    let chembl = reply
        .pointer("/result/items/0/sections/chembl/data")
        .ok_or_else(|| format!("{mode}: missing chembl data: {reply}"))?;
    if chembl.get("target_type") != Some(&json!("SINGLE PROTEIN"))
        || chembl.get("organism") != Some(&json!("Homo sapiens"))
        || chembl.get("total") != Some(&json!(1))
        || chembl.pointer("/mechanisms/state") != Some(&json!("data"))
        || chembl.pointer("/mechanisms/data/total") != Some(&json!(3))
        || chembl.pointer("/mechanisms/data/items/0/drug") != Some(&json!("BITOPERTIN"))
        || chembl.pointer("/mechanisms/data/items/0/molecule_chembl_id")
            != Some(&json!("CHEMBL1171829"))
        || chembl.pointer("/mechanisms/data/items/0/action_type") != Some(&json!("INHIBITOR"))
        || chembl.pointer("/mechanisms/data/items/0/mechanism")
            != Some(&json!("Glycine transporter 1 inhibitor"))
        || chembl.pointer("/mechanisms/data/items/0/max_phase") != Some(&json!("3"))
    {
        return Err(format!(
            "{mode}: unexpected bitopertin chembl reply: {reply}"
        ));
    }
    Ok(())
}

fn check_fourteen(reply: &Value, mode: &str) -> Result<(), String> {
    let items = reply
        .pointer("/result/items")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{mode}: missing items: {reply}"))?;
    if reply.pointer("/status") != Some(&json!("complete")) || items.len() != 14 {
        return Err(format!("{mode}: expected 14 complete items: {reply}"));
    }
    if !has_filter_notice(reply) {
        return Err(format!("{mode}: missing ChEMBL filter notice: {reply}"));
    }
    // P48067 (index 0) has 3 mechanisms; P13196 (index 1) has no target; O75417 (index 10) has 0 mechanisms; P09874 (index 11) has 2 mechanisms.
    let p48067 = items.first().ok_or("index 0")?;
    let p13196 = items.get(1).ok_or("index 1")?;
    let o75417 = items.get(10).ok_or("index 10")?;
    let p09874 = items.get(11).ok_or("index 11")?;
    if p48067.pointer("/sections/chembl/data/target_type") != Some(&json!("SINGLE PROTEIN"))
        || p48067.pointer("/sections/chembl/data/organism") != Some(&json!("Homo sapiens"))
        || p48067.pointer("/sections/chembl/data/mechanisms/data/total") != Some(&json!(3))
        || p48067.pointer("/sections/chembl/data/mechanisms/data/items/0/drug")
            != Some(&json!("BITOPERTIN"))
        || p13196.pointer("/sections/chembl/state") != Some(&json!("empty"))
        || o75417.pointer("/sections/chembl/data/mechanisms/data/total") != Some(&json!(0))
        || p09874.pointer("/sections/chembl/data/mechanisms/data/total") != Some(&json!(2))
        || p09874.pointer("/sections/chembl/data/mechanisms/data/items/0/drug")
            != Some(&json!("OLAPARIB"))
    {
        return Err(format!(
            "{mode}: 14-protein chembl assertions failed: {reply}"
        ));
    }
    Ok(())
}

fn has_filter_notice(reply: &Value) -> bool {
    reply
        .pointer("/sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|source| source.get("source") == Some(&json!("chembl")))
        .flat_map(|source| {
            source
                .get("notices")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .filter_map(|notice| notice.get("message").and_then(Value::as_str))
        .any(|message| message.contains("SINGLE PROTEIN") && message.contains("Homo sapiens"))
}

fn mcp_protein(env: &Environment, get_args: Value) -> Result<Value, String> {
    let mut globals = env.globals(None, false);
    globals.extend(["--tool-mode".into(), "typed".into()]);
    let replies = super::super::mcp::exchange_with_globals(
        env,
        &[super::super::mcp::request(
            json!(1),
            "tools/call",
            json!({"name": "call_tool", "arguments": {"name": "protein", "arguments": {"action": "get", "get": get_args}}}),
        )],
        &globals,
    )?;
    let reply = replies.first().ok_or("missing mcp reply")?;
    let result = reply
        .get("result")
        .ok_or_else(|| format!("mcp error: {reply}"))?;
    if result.get("isError") == Some(&json!(true)) {
        return Err(format!("mcp tool returned error: {reply}"));
    }
    super::super::mcp::one_value(result)
}

fn chembl_stub(fail_mechanisms: bool) -> Result<Stub, String> {
    let by_acc: BTreeMap<&str, (&str, Option<&str>)> = FOURTEEN
        .iter()
        .map(|(acc, gene, tid)| (*acc, (*gene, *tid)))
        .collect();
    Stub::with_headers(
        &["rest.uniprot.org", "www.ebi.ac.uk"],
        |_| "application/json",
        move |request| {
            if let Some(rest) = request.strip_prefix("GET /uniprotkb/")
                && let Some(acc) = rest.split(".json").next()
            {
                let gene = by_acc.get(acc).map_or("GENE", |(g, _)| *g);
                return Ok(uniprot_entry(acc, gene).to_string());
            }
            if request.contains("/chembl/api/data/target.json?") {
                return target_reply(request, &by_acc);
            }
            if request.contains("/chembl/api/data/assay.json?") {
                return count_reply(request, "assays", 12);
            }
            if request.contains("/chembl/api/data/activity.json?") {
                return count_reply(request, "activities", 34);
            }
            if request.contains("/chembl/api/data/mechanism.json?") {
                if fail_mechanisms {
                    return Ok(json!({"error": "upstream"}).to_string());
                }
                return mechanism_reply(request);
            }
            if request.contains("/chembl/api/data/molecule.json?") {
                return molecule_reply(request);
            }
            Err(format!("unexpected request: {request}"))
        },
        |_, bytes| bytes,
        move |request| {
            if fail_mechanisms && request.contains("/chembl/api/data/mechanism.json?") {
                500
            } else {
                200
            }
        },
        |_| String::new(),
    )
}

fn uniprot_entry(acc: &str, gene: &str) -> Value {
    json!({
        "primaryAccession": acc,
        "uniProtkbId": format!("{gene}_HUMAN"),
        "entryType": "UniProtKB reviewed (Swiss-Prot)",
        "organism": {"taxonId": 9606},
        "genes": [{"geneName": {"value": gene}}],
        "proteinDescription": {"recommendedName": {"fullName": {"value": format!("{gene} protein")}}},
        "sequence": {"length": 10, "value": "AAAAAAAAAA"}
    })
}

fn query_param(request: &str, key: &str) -> Option<String> {
    let path = request.split_whitespace().nth(1)?;
    let (_, query) = path.split_once('?')?;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v.replace("%20", " ").replace("%2C", ","));
        }
    }
    None
}

fn target_reply(
    request: &str,
    by_acc: &BTreeMap<&str, (&str, Option<&str>)>,
) -> Result<String, String> {
    let acc = query_param(request, "target_components__accession").ok_or("missing accession")?;
    let limit: u64 = query_param(request, "limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    let targets = match by_acc.get(acc.as_str()).and_then(|(_, tid)| *tid) {
        Some(tid) => vec![json!({
            "target_chembl_id": tid,
            "target_type": "SINGLE PROTEIN",
            "pref_name": format!("Target for {acc}"),
            "organism": "Homo sapiens",
            "target_components": [{"accession": acc}]
        })],
        None => Vec::new(),
    };
    Ok(json!({
        "targets": targets,
        "page_meta": {"limit": limit, "offset": 0, "total_count": targets.len(), "next": null, "previous": null}
    })
    .to_string())
}

fn count_reply(request: &str, key: &str, total: u64) -> Result<String, String> {
    let tid = query_param(request, "target_chembl_id").ok_or("missing target_chembl_id")?;
    let next = (total > 1).then(|| format!("/chembl/api/data/{key}.json?limit=1&offset=1"));
    Ok(json!({
        key: [{"target_chembl_id": tid}],
        "page_meta": {"limit": 1, "offset": 0, "total_count": total, "next": next, "previous": null}
    })
    .to_string())
}

fn all_mechanisms() -> Vec<Value> {
    vec![
        json!({
            "mec_id": 5726,
            "target_chembl_id": "CHEMBL2337",
            "molecule_chembl_id": "CHEMBL1171829",
            "parent_molecule_chembl_id": "CHEMBL1171829",
            "action_type": "INHIBITOR",
            "mechanism_of_action": "Glycine transporter 1 inhibitor",
            "max_phase": 3,
            "mechanism_refs": []
        }),
        json!({
            "mec_id": 8270,
            "target_chembl_id": "CHEMBL2337",
            "molecule_chembl_id": "CHEMBL563251",
            "parent_molecule_chembl_id": "CHEMBL563251",
            "action_type": "INHIBITOR",
            "mechanism_of_action": "Glycine transporter 1 inhibitor",
            "max_phase": 2,
            "mechanism_refs": []
        }),
        json!({
            "mec_id": 8506,
            "target_chembl_id": "CHEMBL2337",
            "molecule_chembl_id": "CHEMBL4228124",
            "parent_molecule_chembl_id": "CHEMBL4228124",
            "action_type": "INHIBITOR",
            "mechanism_of_action": "Glycine transporter 1 inhibitor",
            "max_phase": 2,
            "mechanism_refs": []
        }),
        json!({
            "mec_id": 1001,
            "target_chembl_id": "CHEMBL3105",
            "molecule_chembl_id": "CHEMBL521686",
            "parent_molecule_chembl_id": "CHEMBL521686",
            "action_type": "INHIBITOR",
            "mechanism_of_action": "Poly [ADP-ribose] polymerase-1 inhibitor",
            "max_phase": 4,
            "mechanism_refs": []
        }),
        json!({
            "mec_id": 1002,
            "target_chembl_id": "CHEMBL3105",
            "molecule_chembl_id": "CHEMBL1094636",
            "parent_molecule_chembl_id": "CHEMBL1094636",
            "action_type": "INHIBITOR",
            "mechanism_of_action": "Poly [ADP-ribose] polymerase-1 inhibitor",
            "max_phase": 4,
            "mechanism_refs": []
        }),
    ]
}

fn mechanism_reply(request: &str) -> Result<String, String> {
    let limit: usize = query_param(request, "limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let offset: usize = query_param(request, "offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let targets: Vec<String> = if let Some(list) = query_param(request, "target_chembl_id__in") {
        list.split(',').map(str::to_owned).collect()
    } else if let Some(one) = query_param(request, "target_chembl_id") {
        vec![one]
    } else {
        return Err(format!("missing target filter: {request}"));
    };
    let matching: Vec<Value> = all_mechanisms()
        .into_iter()
        .filter(|row| {
            row.get("target_chembl_id")
                .and_then(Value::as_str)
                .is_some_and(|tid| targets.iter().any(|wanted| wanted == tid))
        })
        .collect();
    let total = matching.len();
    let page: Vec<Value> = matching.into_iter().skip(offset).take(limit).collect();
    let next = (offset + limit < total).then(|| {
        format!(
            "/chembl/api/data/mechanism.json?limit={limit}&offset={}",
            offset + limit
        )
    });
    let previous = (offset > 0).then(|| {
        format!(
            "/chembl/api/data/mechanism.json?limit={limit}&offset={}",
            offset.saturating_sub(limit)
        )
    });
    Ok(json!({
        "mechanisms": page,
        "page_meta": {"limit": limit, "offset": offset, "total_count": total, "next": next, "previous": previous}
    })
    .to_string())
}

fn molecule_reply(request: &str) -> Result<String, String> {
    let names = BTreeMap::from([
        ("CHEMBL1171829", "BITOPERTIN"),
        ("CHEMBL563251", "PF-03463275"),
        ("CHEMBL4228124", "ORG-25935"),
        ("CHEMBL521686", "OLAPARIB"),
        ("CHEMBL1094636", "NIRAPARIB"),
    ]);
    let limit: usize = query_param(request, "limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    let ids = query_param(request, "molecule_chembl_id__in").ok_or("missing molecule ids")?;
    let molecules: Vec<Value> = ids
        .split(',')
        .filter_map(|id| {
            names
                .get(id)
                .map(|name| json!({"molecule_chembl_id": id, "pref_name": name}))
        })
        .collect();
    Ok(json!({
        "molecules": molecules,
        "page_meta": {"limit": limit, "offset": 0, "total_count": molecules.len(), "next": null, "previous": null}
    })
    .to_string())
}
