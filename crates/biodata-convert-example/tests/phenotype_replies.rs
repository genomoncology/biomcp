//! Phenotype and pathway sources: a program that is not BioMCP turns a saved reply into BioData
//! records by calling one public function, with no network and no BioMCP settings.
use crate::support;

use biomcp_adapters::{hpo, monarch, wikipathways};
use serde_json::{Value, json};
use support::{Failure, record, reply};

#[test]
fn hpo_term_becomes_its_phenotype_card() -> Result<(), Failure> {
    // HPO answered a request for the retired HP:0000057 with its replacement term.
    let (card, synonyms, xrefs) = hpo::to_term(&reply(
        "phenotype/hpo-obsolete/hpo/a89b5180038dd8cdba2cad315ef8606429f9b3094a3426283811d69c253ca2ba.json",
    )?)?;
    let card = record(card)?;
    assert_eq!(card["source"], "hpo", "{card:#}");
    assert_eq!(card["returned_id"], "HP:0008665", "{card:#}");
    assert_eq!(card["requested_id"], "HP:0008665", "{card:#}");
    assert_eq!(card["label"], "Clitoral hypertrophy", "{card:#}");
    let synonyms = record(synonyms)?;
    let values: Vec<&Value> = synonyms
        .as_array()
        .ok_or("synonyms are a list")?
        .iter()
        .map(|synonym| &synonym["value"])
        .collect();
    assert_eq!(
        values,
        [
            &json!("Clitoral enlargement"),
            &json!("Clitoromegaly"),
            &json!("Enlarged clitoris"),
            &json!("Hypertrophic clitoris"),
            &json!("Prominent clitoris"),
        ],
        "{synonyms:#}"
    );
    assert!(
        xrefs.is_empty(),
        "HPO lists no cross-references for this term"
    );
    assert!(
        hpo::to_term(br#"{"name":"no identity"}"#).is_err(),
        "a term without an ID is refused"
    );
    Ok(())
}

#[test]
fn monarch_similarity_search_becomes_ranked_phenotype_matches() -> Result<(), Failure> {
    let terms = ["HP:0001263", "HP:0001252", "HP:0001250"]
        .map(str::parse::<biodata::HpId>)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let (matches, queried, method) = monarch::to_phenotype_matches(
        &terms,
        &reply(
            "phenotype/set-ranks/monarch/3d136591cf12306ee319a505e36a5ba8b0ba46243bb76209c242144551f00929.json",
        )?,
    )?;
    let matches = record(matches)?;
    let ids: Vec<&Value> = matches
        .as_array()
        .ok_or("matches are a list")?
        .iter()
        .map(|row| &row["id"])
        .collect();
    assert_eq!(
        ids,
        [
            &json!("HGNC:4226"),
            &json!("HGNC:29112"),
            &json!("HGNC:15505")
        ],
        "{matches:#}"
    );
    assert_eq!(matches[0]["rank"], 1, "{matches:#}");
    assert_eq!(matches[0]["label"], "GDI1", "{matches:#}");
    let best = matches[0]["best_matches"]
        .as_array()
        .ok_or("best matches are a list")?;
    assert_eq!(best.len(), 3, "one best match per queried term: {best:#?}");
    assert_eq!(best[0]["term"], "HP:0001263", "caller order: {best:#?}");
    let queried = record(queried)?;
    assert_eq!(queried[1]["id"], "HP:0001252", "{queried:#}");
    assert!(queried[1]["label"].is_string(), "{queried:#}");
    let method = record(method.ok_or("Monarch states its settings")?)?;
    assert_eq!(
        method["metric"], "ancestor_information_content",
        "{method:#}"
    );
    let (none, _, _) = monarch::to_phenotype_matches(&terms, b"[]")?;
    assert!(
        none.is_empty(),
        "Monarch returns no row when it knows none of the terms"
    );
    Ok(())
}

#[test]
fn wikipathways_catalog_becomes_human_pathways() -> Result<(), Failure> {
    // Synthetic catalogs: twelve human pathways and one mouse pathway.
    for path in [
        "pathway/examples-sync/wikipathways/39cfa8bc5b5014bfe1ff19e5702cdbe285f010bafdf455549591b0a043897a5f.json",
        "pathway/examples-sync/wikipathways/b60d7ce3e469216ae8f3eb9efd0485b713e84a75da74894498455da521bc6af5.json",
    ] {
        let pathways = record(wikipathways::to_pathways(&reply(path)?)?)?;
        let pathways = pathways.as_array().ok_or("pathways are a list")?;
        assert_eq!(pathways.len(), 12, "{path}: only human pathways");
        assert_eq!(
            pathways[0]["id"],
            json!({"namespace": "wikipathways", "id": "WP1"}),
            "{path}"
        );
        assert_eq!(pathways[0]["name"], "Literal Atlas 0", "{path}");
        assert_eq!(pathways[0]["species"], "Homo sapiens", "{path}");
        assert_eq!(pathways[0]["revision"], "2025-05-22", "{path}");
    }
    let repeated = br#"{"pathwayInfo":[
        {"id":"WP1","url":"https://www.wikipathways.org/instance/WP1","species":"Homo sapiens","name":"A"},
        {"id":"WP1","url":"https://www.wikipathways.org/instance/WP1","species":"Homo sapiens","name":"B"},
        {"id":"WP2","url":"https://www.wikipathways.org/instance/WP2","species":"Homo sapiens","name":"C"}]}"#;
    let kept = record(wikipathways::to_pathways(repeated)?)?;
    assert_eq!(
        kept.as_array().map(Vec::len),
        Some(1),
        "a repeated ID is refused: {kept:#}"
    );
    assert!(
        wikipathways::to_pathways(br#"{"pathwayInfo":[]}"#).is_err(),
        "an empty catalog is refused, as the stored catalog refuses it"
    );
    Ok(())
}
