//! Combination products expand only to names for the same active-ingredient set,
//! single-ingredient searches state that combination products are counted, and an unmatched
//! reaction on a drug with reports explains MedDRA British spelling and offers reaction counts.
use super::{Check, Value, invoke, json, query};
use crate::runner::{launch::Environment, network_stub::Stub};

pub(super) fn check() -> Check {
    soliqua()?;
    symbicort_and_unestablished()?;
    single_ingredient_and_unmatched_reaction()
}

fn env_with_stub(
    handler: impl Fn(&str) -> Result<String, String> + Send + Sync + 'static,
    status: impl Fn(&str) -> u16 + Send + Sync + 'static,
) -> Result<(Environment, Stub), String> {
    let stub = Stub::with_headers(
        &["mychem.info", "api.fda.gov"],
        |_| "application/json",
        handler,
        |_, bytes| bytes,
        status,
        |_| String::new(),
    )?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    stub.retain(env.shared_root());
    let ca = env.root().join("source-ca.pem");
    std::fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "disable_sources": ["openfda-label"],
    }))
    .map_err(|e| e.to_string())?;
    Ok((env, stub))
}

fn faers_page(total: u64) -> String {
    if total == 0 {
        return json!({"error": {"code": "NOT_FOUND", "message": "No matches found!"}}).to_string();
    }
    json!({
        "meta": {"last_updated": "2026-10-28", "results": {"skip": 0, "limit": 1, "total": total}},
        "results": [{
            "safetyreportid": "9000001",
            "safetyreportversion": "1",
            "receivedate": "20261001",
            "serious": "1",
            "patient": {"drug": [], "reaction": []}
        }]
    })
    .to_string()
}

fn notices(value: &Value) -> Vec<String> {
    value
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|notice| notice.get("message").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn drug_notice(value: &Value) -> Option<&Value> {
    value
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)?
        .iter()
        .find(|notice| notice.get("kind") == Some(&json!("drug-name-search")))
}

fn soliqua_fixtures() -> (Value, Value) {
    let glargine = json!({
        "_id": "COCFEDIXXNGUNL-RFKWWTKHSA-N",
        "drugbank": {"name": "Insulin glargine", "synonyms": ["Insulin glargine", "Lantus", "Toujeo"]},
        "drugcentral": {"synonyms": ["soliqua", "lantus", "toujeo"]}
    });
    let phrase = json!({
        "total": 4,
        "hits": [
            {
                "_id": "0024-5761",
                "ndc": {
                    "producttypename": "HUMAN PRESCRIPTION DRUG",
                    "proprietaryname": "Soliqua 100/33",
                    "nonproprietaryname": "insulin glargine and lixisenatide"
                }
            },
            {
                "_id": "CHEMBL2108336",
                "chembl": {
                    "molecule_chembl_id": "CHEMBL2108336",
                    "pref_name": "LIXISENATIDE",
                    "molecule_synonyms": [{"molecule_synonym": "Lixisenatide component of soliqua 100/33"}]
                }
            },
            glargine.clone(),
            {
                "_id": "CHEMBL1201497",
                "chembl": {
                    "molecule_chembl_id": "CHEMBL1201497",
                    "pref_name": "INSULIN GLARGINE",
                    "molecule_synonyms": [{"molecule_synonym": "Insulin glargine component of soliqua 100/33"}]
                }
            }
        ]
    });
    (glargine, phrase)
}

fn soliqua_stub() -> Result<(Environment, Stub), String> {
    let (glargine, phrase) = soliqua_fixtures();
    env_with_stub(
        move |request| {
            if request.contains("/v1/query?") {
                return Ok(phrase.to_string());
            }
            if request.contains("/v1/chem/COCFEDIXXNGUNL-RFKWWTKHSA-N") {
                return Ok(glargine.to_string());
            }
            if request.contains("/drug/event.json?") {
                if request.contains("count=") {
                    return Ok(json!({
                        "meta": {"last_updated": "2026-10-28"},
                        "results": [{"term": "BLOOD GLUCOSE INCREASED", "count": 471}]
                    })
                    .to_string());
                }
                let has_glargine_only = request.contains("Lantus") || request.contains("Toujeo");
                let has_reaction = request.contains("reactionmeddrapt");
                let total = match (has_glargine_only, has_reaction) {
                    (true, true) => 60,
                    (true, false) => 260041,
                    (false, true) => 0,
                    (false, false) => 3688,
                };
                return Ok(faers_page(total));
            }
            Err(format!("unexpected request: {request}"))
        },
        move |request| {
            if request.contains("/drug/event.json?")
                && !request.contains("count=")
                && request.contains("reactionmeddrapt")
                && !request.contains("Lantus")
                && !request.contains("Toujeo")
            {
                404
            } else {
                200
            }
        },
    )
}

fn soliqua() -> Check {
    let (env, stub) = soliqua_stub()?;
    let args = ["search", "adverse-event", "Soliqua", "--limit", "1"]
        .map(str::to_owned)
        .to_vec();
    let reply = invoke(&env, args.clone(), 0)?;
    let expr = query(&reply)?;
    if reply.get("status") != Some(&json!("complete"))
        || reply.pointer("/page/total") != Some(&json!(3688))
        || expr.contains("Lantus")
        || expr.contains("Toujeo")
        || expr.contains("\"Insulin glargine\"")
        || !expr.contains("\"Soliqua\"")
        || !expr.contains("\"insulin glargine and lixisenatide\"")
    {
        return Err(format!("Soliqua expanded to a single ingredient: {reply}"));
    }
    let notice = drug_notice(&reply).ok_or_else(|| format!("missing drug-name-search: {reply}"))?;
    let msg = notice
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !msg.contains("insulin glargine") || !msg.contains("lixisenatide") {
        return Err(format!(
            "Soliqua notice did not state its active ingredients: {notice}"
        ));
    }
    let mcp = super::super::mcp::call_with_globals(&env, &args, false, &[])?;
    if query(&mcp)? != expr || mcp.pointer("/page/total") != Some(&json!(3688)) {
        return Err(format!("MCP Soliqua reply differed: {mcp}"));
    }
    let zero = invoke(
        &env,
        [
            "search",
            "adverse-event",
            "Soliqua",
            "--reaction",
            "optic ischaemic neuropathy",
            "--limit",
            "1",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    if zero.pointer("/page/total") != Some(&json!(0)) || query(&zero)?.contains("Lantus") {
        return Err(format!(
            "Soliqua reaction search counted plain insulin glargine: {zero}"
        ));
    }
    stub.finish()?;
    Ok(())
}

fn symbicort_fixtures() -> (Value, Value, Value, Value) {
    let budesonide = json!({
        "_id": "VOVIALXJUBGFJZ-KWVAZRHASA-N",
        "drugbank": {"name": "Budesonide", "synonyms": ["Budesonide", "Pulmicort"]},
        "chembl": {
            "molecule_chembl_id": "CHEMBL1370",
            "pref_name": "BUDESONIDE",
            "molecule_synonyms": [
                {"molecule_synonym": "Symbicort"},
                {"molecule_synonym": "Budesonide component of symbicort"},
                {"molecule_synonym": "Pulmicort"}
            ]
        },
        "ndc": [{
            "proprietaryname": "SYMBICORT",
            "nonproprietaryname": "Budesonide and Formoterol Fumarate Dihydrate"
        }]
    });
    let symbicort_phrase = json!({
        "total": 2,
        "hits": [
            budesonide.clone(),
            {
                "_id": "BPZSYCZIITTYBL-UHFFFAOYSA-N",
                "drugbank": {"name": "Formoterol"},
                "ndc": [{
                    "proprietaryname": "SYMBICORT",
                    "nonproprietaryname": "Budesonide and Formoterol Fumarate Dihydrate"
                }]
            }
        ]
    });
    let guaifenesin = json!({
        "_id": "HSRJKNPTNIJEKV-UHFFFAOYSA-N",
        "drugbank": {"name": "Guaifenesin", "synonyms": ["Guaifenesin", "Mucinex"]},
        "chembl": {
            "molecule_chembl_id": "CHEMBL1200523",
            "pref_name": "GUAIFENESIN",
            "molecule_synonyms": [{"molecule_synonym": "Robitussin"}, {"molecule_synonym": "Mucinex"}]
        },
        "ndc": [
            {"proprietaryname": "Robitussin", "nonproprietaryname": "dextromethorphan HBr and guaifenesin"},
            {"proprietaryname": "Robitussin", "nonproprietaryname": "chlorpheniramine maleate and dextromethorphan HBr"}
        ]
    });
    let robitussin_phrase = json!({"total": 1, "hits": [guaifenesin.clone()]});
    (budesonide, symbicort_phrase, guaifenesin, robitussin_phrase)
}

fn symbicort_stub() -> Result<(Environment, Stub), String> {
    let (budesonide, symbicort_phrase, guaifenesin, robitussin_phrase) = symbicort_fixtures();
    let empty_phrase = json!({"total": 0, "hits": []});
    env_with_stub(
        move |request| {
            if request.contains("/v1/query?") {
                if request.contains("Symbicort") {
                    return Ok(symbicort_phrase.to_string());
                }
                if request.contains("Robitussin") {
                    return Ok(robitussin_phrase.to_string());
                }
                return Ok(empty_phrase.to_string());
            }
            if request.contains("/v1/chem/VOVIALXJUBGFJZ-KWVAZRHASA-N") {
                return Ok(budesonide.to_string());
            }
            if request.contains("/v1/chem/HSRJKNPTNIJEKV-UHFFFAOYSA-N") {
                return Ok(guaifenesin.to_string());
            }
            if request.contains("/drug/event.json?") {
                let total = if request.contains("Pulmicort") || request.contains("\"Budesonide\"") {
                    191398
                } else if request.contains("Symbicort") {
                    100974
                } else if request.contains("Mucinex") || request.contains("Guaifenesin") {
                    99999
                } else {
                    42
                };
                return Ok(faers_page(total));
            }
            Err(format!("unexpected request: {request}"))
        },
        |_| 200,
    )
}

fn symbicort_and_unestablished() -> Check {
    let (env, stub) = symbicort_stub()?;
    let sym = invoke(
        &env,
        ["search", "adverse-event", "Symbicort", "--limit", "1"]
            .map(str::to_owned)
            .to_vec(),
        0,
    )?;
    let sym_expr = query(&sym)?;
    if sym.get("status") != Some(&json!("complete"))
        || sym.pointer("/page/total") != Some(&json!(100974))
        || sym_expr.contains("Pulmicort")
        || sym_expr.contains("\"Budesonide\"")
        || !sym_expr.contains("\"Symbicort\"")
        || !sym_expr.contains("\"Budesonide and Formoterol Fumarate Dihydrate\"")
    {
        return Err(format!("Symbicort expanded to Budesonide: {sym}"));
    }
    let robi = invoke(
        &env,
        ["search", "adverse-event", "Robitussin", "--limit", "1"]
            .map(str::to_owned)
            .to_vec(),
        0,
    )?;
    let robi_expr = query(&robi)?;
    let robi_msg = drug_notice(&robi)
        .and_then(|n| n.get("message"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if robi_expr.contains("Guaifenesin")
        || robi_expr.contains("Mucinex")
        || !robi_msg.contains("typed only")
    {
        return Err(format!(
            "product line with multiple ingredient sets did not stay typed only: {robi}"
        ));
    }
    let unknown = invoke(
        &env,
        ["search", "adverse-event", "Unlistedcombo", "--limit", "1"]
            .map(str::to_owned)
            .to_vec(),
        0,
    )?;
    let unknown_msg = drug_notice(&unknown)
        .and_then(|n| n.get("message"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !unknown_msg.contains("ingredient set") || !unknown_msg.contains("typed only") {
        return Err(format!(
            "unestablished drug did not say ingredient set was not established: {unknown}"
        ));
    }
    stub.finish()?;
    Ok(())
}

fn semaglutide_stub() -> Result<(Environment, Stub), String> {
    let sema = json!({
        "_id": "DLSWIYLPEUIQAV-CCUURXOWSA-N",
        "drugbank": {"name": "Semaglutide", "synonyms": ["Semaglutide"]},
        "gtopdb": {"name": "semaglutide", "synonyms": "Ozempic&reg;|Wegovy&reg;"},
        "ndc": [{"proprietaryname": "Ozempic", "nonproprietaryname": "semaglutide"}]
    });
    let sema_phrase = json!({"total": 1, "hits": [sema.clone()]});
    let empty_phrase = json!({"total": 0, "hits": []});
    env_with_stub(
        move |request| {
            if request.contains("/v1/query?") {
                if request.contains("semaglutide") {
                    return Ok(sema_phrase.to_string());
                }
                return Ok(empty_phrase.to_string());
            }
            if request.contains("/v1/chem/DLSWIYLPEUIQAV-CCUURXOWSA-N") {
                return Ok(sema.to_string());
            }
            if request.contains("/drug/event.json?") {
                if request.contains("count=") {
                    return Ok(json!({
                        "meta": {"last_updated": "2026-10-28"},
                        "results": [
                            {"term": "NAUSEA", "count": 12276},
                            {"term": "OPTIC ISCHAEMIC NEUROPATHY", "count": 885}
                        ]
                    })
                    .to_string());
                }
                let has_drug = request.contains("semaglutide");
                let has_us_reaction = request.contains("ischemic");
                let total = if !has_drug || has_us_reaction {
                    0
                } else {
                    86061
                };
                return Ok(faers_page(total));
            }
            Err(format!("unexpected request: {request}"))
        },
        move |request| {
            if request.contains("/drug/event.json?")
                && !request.contains("count=")
                && (!request.contains("semaglutide") || request.contains("ischemic"))
            {
                404
            } else {
                200
            }
        },
    )
}

fn single_ingredient_and_unmatched_reaction() -> Check {
    let (env, stub) = semaglutide_stub()?;
    let single = invoke(
        &env,
        ["search", "adverse-event", "semaglutide", "--limit", "1"]
            .map(str::to_owned)
            .to_vec(),
        0,
    )?;
    let single_expr = query(&single)?;
    let single_msg = drug_notice(&single)
        .and_then(|n| n.get("message"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if single.pointer("/page/total") != Some(&json!(86061))
        || !single_expr.contains("\"Ozempic\"")
        || !single_expr.contains("\"Wegovy\"")
        || !single_msg.contains("combination products")
    {
        return Err(format!(
            "single-ingredient search lost widening or combination disclosure: {single}"
        ));
    }
    check_unmatched_reaction(&env)?;
    stub.finish()?;
    Ok(())
}

fn check_unmatched_reaction(env: &Environment) -> Check {
    let miss = invoke(
        env,
        [
            "search",
            "adverse-event",
            "semaglutide",
            "--reaction",
            "optic ischemic neuropathy",
            "--limit",
            "1",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    let miss_notes = notices(&miss);
    if miss.get("status") != Some(&json!("complete"))
        || miss.pointer("/page/total") != Some(&json!(0))
        || query(&miss)?.contains("ischaemic")
        || !miss_notes
            .iter()
            .any(|m| m.contains("MedDRA") && m.contains("British"))
    {
        return Err(format!(
            "unmatched reaction did not explain MedDRA British spelling without guessing: {miss}"
        ));
    }
    let next = super::super::action(&miss, "configure")?;
    if !next.iter().any(|arg| arg == "reactions") || next.iter().any(|arg| arg == "--reaction") {
        return Err(format!(
            "next command did not list reported reactions: {next:?}"
        ));
    }
    let listed = invoke(env, next, 0)?;
    if listed.pointer("/result/reaction_counts/items/1/term")
        != Some(&json!("OPTIC ISCHAEMIC NEUROPATHY"))
    {
        return Err(format!(
            "following next command did not list reported reactions: {listed}"
        ));
    }
    let empty_drug = invoke(
        env,
        [
            "search",
            "adverse-event",
            "NoSuchDrug",
            "--reaction",
            "optic ischemic neuropathy",
            "--limit",
            "1",
        ]
        .map(str::to_owned)
        .to_vec(),
        0,
    )?;
    if notices(&empty_drug).iter().any(|m| m.contains("British"))
        || empty_drug
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(|steps| !steps.is_empty())
    {
        return Err(format!(
            "drug with zero reports should not emit MedDRA British spelling hint: {empty_drug}"
        ));
    }
    Ok(())
}
