//! Single-ingredient brands with sibling combination products, route words, or dosage-form words
//! expand to the same adverse-event and trial queries as their generics, while brands whose
//! single-ingredient products disagree or whose records do not match stay typed only.
use super::{Check, Value, invoke, json, query};
use crate::runner::{launch::Environment, network_stub::Stub};

pub(super) fn check() -> Check {
    brand_parity()?;
    multi_molecule_and_mismatch_stay_typed()
}

fn env_with_stub(
    handler: impl Fn(&str) -> Result<String, String> + Send + Sync + 'static,
) -> Result<(Environment, Stub), String> {
    let stub = Stub::with_headers(
        &["mychem.info", "api.fda.gov", "clinicaltrials.gov"],
        |_| "application/json",
        handler,
        |_, bytes| bytes,
        |_| 200,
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
    json!({
        "meta": {"last_updated": "2026-12-19", "results": {"skip": 0, "limit": 1, "total": total}},
        "results": [{
            "safetyreportid": "9100001",
            "safetyreportversion": "1",
            "receivedate": "20261201",
            "serious": "1",
            "patient": {"drug": [], "reaction": []}
        }]
    })
    .to_string()
}

fn tylenol_and_advil_fixtures() -> (Value, Value, Value, Value) {
    let acetaminophen = json!({
        "_id": "RZVAJINKPMORJF-UHFFFAOYSA-N",
        "_score": 50.0,
        "drugbank": {"name": "Acetaminophen", "synonyms": ["Acetaminophen", "Paracetamol", "Tylenol"]},
        "unii": {"unii": "362O9ITL9D", "display_name": "ACETAMINOPHEN"},
        "ndc": [
            {"proprietaryname": "TYLENOL", "nonproprietaryname": "Acetaminophen"},
            {"proprietaryname": "Tylenol", "nonproprietaryname": "Acetaminophen, Guaifenesin, and Phenylephrine Hydrochloride"}
        ]
    });
    let tylenol_phrase = json!({
        "total": 2,
        "hits": [
            acetaminophen.clone(),
            {
                "_id": "HSRJKNPTNIJEKV-UHFFFAOYSA-N",
                "_score": 20.0,
                "drugbank": {"name": "Guaifenesin"},
                "ndc": [{"proprietaryname": "Tylenol", "nonproprietaryname": "Acetaminophen, Guaifenesin, and Phenylephrine Hydrochloride"}]
            }
        ]
    });
    let ibuprofen = json!({
        "_id": "HEFNNWSXXWATRW-UHFFFAOYSA-N",
        "_score": 44.0,
        "drugbank": {"name": "Ibuprofen", "synonyms": ["Ibuprofen", "Advil"]},
        "unii": {"unii": "WK2XYI10QM", "display_name": "IBUPROFEN"},
        "ndc": [
            {"proprietaryname": "Advil", "nonproprietaryname": "Ibuprofen"},
            {"proprietaryname": "Advil", "nonproprietaryname": "ibuprofen sodium"},
            {"proprietaryname": "Advil", "nonproprietaryname": "Ibuprofen Tablets, coated"}
        ]
    });
    let advil_phrase = json!({
        "total": 2,
        "hits": [
            ibuprofen.clone(),
            {
                "_id": "ZZVUWRFHKOJYTH-UHFFFAOYSA-N",
                "_score": 31.0,
                "drugbank": {"name": "Diphenhydramine"},
                "ndc": [{"proprietaryname": "Advil PM", "nonproprietaryname": "Ibuprofen, Diphenhydramine Citrate"}]
            }
        ]
    });
    (acetaminophen, tylenol_phrase, ibuprofen, advil_phrase)
}

fn ozempic_fixtures() -> (Value, Value) {
    let semaglutide = json!({
        "_id": "DLSWIYLPEUIQAV-CCUURXOWSA-N",
        "_score": 33.0,
        "drugbank": {"name": "Semaglutide", "synonyms": ["Semaglutide"]},
        "gtopdb": {"name": "semaglutide", "synonyms": "Ozempic&reg; (injectable semaglutide)|Wegovy&reg;"},
        "unii": {"unii": "53AXN4NNHX", "display_name": "SEMAGLUTIDE"},
        "ndc": [{"proprietaryname": "Ozempic", "nonproprietaryname": "semaglutide"}]
    });
    let ozempic_phrase = json!({
        "total": 4,
        "hits": [
            semaglutide.clone(),
            {
                "_id": "0169-1709",
                "_score": 17.0,
                "ndc": {"proprietaryname": "OZEMPIC", "nonproprietaryname": "oral semaglutide"}
            },
            {
                "_id": "YAADDGYZMCRWRC-CIIFZSTISA-N",
                "_score": 7.0,
                "drugcentral": {"synonyms": ["semaglutide", "ozempic", "wegovy"]}
            },
            {
                "_id": "CHEMBL2108724",
                "_score": 4.0,
                "chembl": {
                    "molecule_chembl_id": "CHEMBL2108724",
                    "pref_name": "SEMAGLUTIDE",
                    "molecule_synonyms": [{"molecule_synonym": "Ozempic"}]
                }
            }
        ]
    });
    (semaglutide, ozempic_phrase)
}

fn brand_parity_stub() -> Result<(Environment, Stub), String> {
    let (acet, tylenol, ibu, advil) = tylenol_and_advil_fixtures();
    let (sema, ozempic) = ozempic_fixtures();
    env_with_stub(move |request| {
        if request.contains("/version") {
            return Ok(json!({"dataTimestamp": "2026-12-19T00:00:00Z"}).to_string());
        }
        if request.contains("/v1/chem/RZVAJINKPMORJF-UHFFFAOYSA-N") {
            return Ok(acet.to_string());
        }
        if request.contains("/v1/chem/HEFNNWSXXWATRW-UHFFFAOYSA-N") {
            return Ok(ibu.to_string());
        }
        if request.contains("/v1/chem/DLSWIYLPEUIQAV-CCUURXOWSA-N") {
            return Ok(sema.to_string());
        }
        if request.contains("/v1/query?") {
            let low = request.to_ascii_lowercase();
            if low.contains("tylenol") || low.contains("acetaminophen") {
                return Ok(tylenol.to_string());
            }
            if low.contains("advil") || low.contains("ibuprofen") {
                return Ok(advil.to_string());
            }
            if low.contains("ozempic") || low.contains("semaglutide") {
                return Ok(ozempic.to_string());
            }
            return Ok(json!({"total": 0, "hits": []}).to_string());
        }
        if request.contains("/drug/event.json?") {
            return Ok(faers_page(faers_total(&request.to_ascii_lowercase())));
        }
        if request.contains("/api/v2/studies?") {
            let total = trial_total(&request.to_ascii_lowercase());
            return Ok(json!({"totalCount": total, "studies": []}).to_string());
        }
        Err(format!("unexpected request: {request}"))
    })
}

fn faers_total(low: &str) -> u64 {
    if low.contains("guaifenesin") || low.contains("diphenhydramine") {
        999_999
    } else if low.contains("acetaminophen") {
        1_005_351
    } else if low.contains("tylenol") {
        519_181
    } else if low.contains("ibuprofen") {
        569_704
    } else if low.contains("advil") {
        267_333
    } else if low.contains("semaglutide") {
        111_489
    } else {
        70_863
    }
}

fn trial_total(low: &str) -> u64 {
    if low.contains("acetaminophen") {
        2_869
    } else if low.contains("tylenol") {
        2_164
    } else if low.contains("ibuprofen") {
        1_196
    } else if low.contains("advil") {
        1_133
    } else if low.contains("semaglutide") {
        838
    } else {
        106
    }
}

fn brand_parity() -> Check {
    let (env, stub) = brand_parity_stub()?;
    for (brand, generic, ae_total, trial_total, forbidden) in [
        ("Tylenol", "acetaminophen", 1_005_351, 2_869, "Guaifenesin"),
        ("Advil", "ibuprofen", 569_704, 1_196, "Diphenhydramine"),
        ("Ozempic", "semaglutide", 111_489, 838, "oral semaglutide"),
    ] {
        check_pair(&env, brand, generic, ae_total, trial_total, forbidden)?;
    }
    stub.finish()?;
    Ok(())
}

fn check_pair(
    env: &Environment,
    brand: &str,
    generic: &str,
    ae_total: u64,
    trial_total: u64,
    forbidden: &str,
) -> Check {
    let brand_ae_args = ["search", "adverse-event", brand, "--limit", "1"]
        .map(str::to_owned)
        .to_vec();
    let generic_ae_args = ["search", "adverse-event", generic, "--limit", "1"]
        .map(str::to_owned)
        .to_vec();
    let brand_ae = invoke(env, brand_ae_args.clone(), 0)?;
    let generic_ae = invoke(env, generic_ae_args, 0)?;
    let brand_ae_mcp = super::super::mcp::call_with_globals(env, &brand_ae_args, false, &[])?;
    let expr = query(&brand_ae)?;
    if brand_ae.get("status") != Some(&json!("complete"))
        || brand_ae.pointer("/page/total") != Some(&json!(ae_total))
        || generic_ae.pointer("/page/total") != Some(&json!(ae_total))
        || brand_ae_mcp.pointer("/page/total") != Some(&json!(ae_total))
        || expr.contains(forbidden)
        || !expr.to_ascii_lowercase().contains(generic)
    {
        return Err(format!(
            "{brand} adverse events did not match {generic}: brand={brand_ae} mcp={brand_ae_mcp}"
        ));
    }
    let brand_trial_args = ["search", "trial", "--intervention", brand, "--count-only"]
        .map(str::to_owned)
        .to_vec();
    let generic_trial_args = ["search", "trial", "--intervention", generic, "--count-only"]
        .map(str::to_owned)
        .to_vec();
    let brand_trial = invoke(env, brand_trial_args.clone(), 0)?;
    let generic_trial = invoke(env, generic_trial_args, 0)?;
    let brand_trial_mcp = super::super::mcp::call_with_globals(env, &brand_trial_args, false, &[])?;
    if brand_trial.get("status") != Some(&json!("complete"))
        || brand_trial.pointer("/page/total") != Some(&json!(trial_total))
        || generic_trial.pointer("/page/total") != Some(&json!(trial_total))
        || brand_trial_mcp.pointer("/page/total") != Some(&json!(trial_total))
    {
        return Err(format!(
            "{brand} trials did not match {generic}: brand={brand_trial} mcp={brand_trial_mcp}"
        ));
    }
    Ok(())
}

fn multi_molecule_fixtures() -> (Value, Value) {
    let dramamine = json!({
        "total": 2,
        "hits": [
            {
                "_id": "NFLLKCVHYJRNRH-UHFFFAOYSA-N",
                "drugbank": {"name": "Dimenhydrinate", "synonyms": ["Dimenhydrinate", "Dramamine"]},
                "ndc": [{"proprietaryname": "Dramamine", "nonproprietaryname": "Dimenhydrinate"}]
            },
            {
                "_id": "OCJYIGYOJCODJL-UHFFFAOYSA-N",
                "drugbank": {"name": "Meclizine"},
                "ndc": [{"proprietaryname": "DRAMAMINE", "nonproprietaryname": "MECLIZINE HYDROCHLORIDE"}]
            }
        ]
    });
    let neosporin = json!({
        "total": 3,
        "hits": [
            {
                "_id": "CHEMBL3989769",
                "chembl": {
                    "molecule_chembl_id": "CHEMBL3989769",
                    "pref_name": "NEOMYCIN SULFATE",
                    "molecule_synonyms": [{"molecule_synonym": "Neosporin"}]
                }
            },
            {
                "_id": "50090-0001",
                "ndc": {"proprietaryname": "Neosporin Original", "nonproprietaryname": "Bacitracin Zinc, Neomycin Sulfate, and Polymyxin B Sulfate"}
            },
            {
                "_id": "50090-0002",
                "ndc": {"proprietaryname": "Neosporin Lip Health", "nonproprietaryname": "Petrolatum"}
            }
        ]
    });
    (dramamine, neosporin)
}

fn multi_molecule_and_mismatch_stay_typed() -> Check {
    let (dramamine, neosporin) = multi_molecule_fixtures();
    let (env, stub) = env_with_stub(move |request| {
        if request.contains("/v1/query?") {
            let low = request.to_ascii_lowercase();
            if low.contains("dramamine") {
                return Ok(dramamine.to_string());
            }
            if low.contains("neosporin") {
                return Ok(neosporin.to_string());
            }
            return Ok(json!({"total": 0, "hits": []}).to_string());
        }
        if request.contains("/drug/event.json?") {
            let total = if request.contains("Dimenhydrinate")
                || request.contains("Meclizine")
                || request.contains("NEOMYCIN")
            {
                88_888
            } else {
                55
            };
            return Ok(faers_page(total));
        }
        Err(format!("unexpected request: {request}"))
    })?;
    for (brand, forbidden) in [("Dramamine", "Dimenhydrinate"), ("Neosporin", "NEOMYCIN")] {
        let reply = invoke(
            &env,
            ["search", "adverse-event", brand, "--limit", "1"]
                .map(str::to_owned)
                .to_vec(),
            0,
        )?;
        let expr = query(&reply)?;
        if expr.contains(forbidden) || reply.pointer("/page/total") != Some(&json!(55)) {
            return Err(format!("{brand} did not stay typed only: {reply}"));
        }
    }
    stub.finish()?;
    Ok(())
}
