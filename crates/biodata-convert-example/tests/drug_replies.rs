//! Drug sources: a program that is not BioMCP turns a saved reply or downloaded file into BioData
//! records by calling one public function, with no network and no BioMCP settings.
use crate::support;

use biomcp_adapters::{
    chembl, ddinter, drugsfda, ema, fda_drug_recall, fda_dsc, fda_signals, fda_withdrawals, mychem,
    openfda_label, opentargets, purple_book, who_eml, who_pq,
};
use serde_json::{Value, json};
use support::{Failure, record, reply};

/// The names a record lists, each list by its key.
fn names<'a>(record: &'a Value, list: &str) -> Vec<&'a str> {
    record
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// A drug record lists each name once, across all four lists.
fn partitioned(record: &Value) -> bool {
    let all: Vec<&str> = [
        "official_names",
        "brand_names",
        "code_names",
        "alternate_names",
    ]
    .into_iter()
    .flat_map(|list| names(record, list))
    .collect();
    let distinct: std::collections::BTreeSet<&str> = all.iter().copied().collect();
    distinct.len() == all.len()
}

/// One part of the first record a conversion returns as a tuple.
fn part(records: &Value, index: usize) -> &Value {
    records
        .pointer(&format!("/0/{index}"))
        .unwrap_or(&Value::Null)
}

/// The identity IDs of a record's links in one list.
fn ids<'a>(record: &'a Value, list: &str) -> Vec<&'a str> {
    record
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|link| link.pointer("/identity/id").and_then(Value::as_str))
        .collect()
}

#[test]
fn chembl_molecule_becomes_one_drug_record() -> Result<(), Failure> {
    let drug = record(chembl::to_drug(&reply(
        "drug/native-chembl/chembl/0b06fa8bc2d99cafefa3f7004a6edd25317e40fef0c480b98887ef8db15de05b.json",
    )?)?)?;
    assert_eq!(drug["identity"]["id"], "CHEMBL1201585", "{drug:#}");
    assert_eq!(drug["identity"]["name"], "TRASTUZUMAB", "{drug:#}");
    assert!(
        names(&drug, "brand_names").contains(&"Herceptin"),
        "{drug:#}"
    );
    assert!(names(&drug, "code_names").contains(&"4D5V8"), "{drug:#}");
    assert!(partitioned(&drug), "each name is listed once: {drug:#}");
    assert_eq!(ids(&drug, "parents"), ["CHEMBL1201585"], "{drug:#}");
    assert!(!ids(&drug, "cross_references").is_empty(), "{drug:#}");
    assert!(
        chembl::to_drug(br#"{"molecule_chembl_id":"SYNTH-1"}"#).is_err(),
        "a reply without a ChEMBL molecule ID is refused"
    );
    Ok(())
}

#[test]
fn mychem_record_becomes_one_drug_record() -> Result<(), Failure> {
    let drug = record(mychem::to_drug(&reply(
        "drug/brand-lookup-cut-short/mychem/dd91a0fde4240774b8ec6849925af79b724da567aac8622526349200b4884604.json",
    )?)?)?;
    assert_eq!(
        drug["identity"]["id"], "KTGRHKOEFSJQNS-BDQAORGHSA-N",
        "{drug:#}"
    );
    assert!(
        names(&drug, "official_names").contains(&"Escitalopram oxalate"),
        "{drug:#}"
    );
    // ChEMBL types the name as official and as a trade name; it is listed once, as official.
    assert!(names(&drug, "brand_names").contains(&"Lexapro"), "{drug:#}");
    assert!(partitioned(&drug), "each name is listed once: {drug:#}");
    assert!(
        names(&drug, "code_names").contains(&"LU 26-054-0"),
        "{drug:#}"
    );
    assert!(
        ids(&drug, "cross_references").contains(&"5U85DBW7LO"),
        "{drug:#}"
    );
    assert!(ids(&drug, "parents").contains(&"CHEMBL1508"), "{drug:#}");
    Ok(())
}

/// A component MyChem's declaration does not list never reaches the record, whatever it holds.
#[test]
fn mychem_conversion_reads_only_the_declared_components() -> Result<(), Failure> {
    let synthetic = serde_json::json!({"_id": "SYNTH-RECORD",
        "sider": {"name": "Synthetic Name", "synonyms": ["SYN-1"], "xrefs": {"chembl_id": "CHEMBL9"}},
        "unii": {"unii": "SYNTH0UNII", "display_name": "SYNTHAMIDE"}});
    let drug = record(mychem::to_drug(&serde_json::to_vec(&synthetic)?)?)?;
    assert_eq!(drug["identity"]["name"], "SYNTHAMIDE", "{drug:#}");
    assert!(names(&drug, "alternate_names").is_empty(), "{drug:#}");
    assert_eq!(ids(&drug, "cross_references"), ["SYNTH0UNII"], "{drug:#}");
    assert_eq!(
        mychem::DEFAULT_COMPONENTS,
        [
            "drugbank",
            "chembl",
            "drugcentral",
            "gtopdb",
            "unii",
            "ndc",
            "openfda"
        ],
        "the default policy reads the declared components"
    );
    Ok(())
}

#[test]
fn openfda_label_becomes_drug_records() -> Result<(), Failure> {
    let labels = record(openfda_label::to_drugs(&reply(
        "drug/brand-product-lines/openfda-label/fbd840c44b31bf17bc3f1728f915c4c4010bec5bd374663fe2e35e192c8ae313.json",
    )?)?)?;
    let drug = labels.get(0).unwrap_or(&Value::Null);
    assert_eq!(
        drug["identity"]["id"], "485ff360-32c8-11df-928b-0002a5d5c51b",
        "{labels:#}"
    );
    assert_eq!(drug["identity"]["identity_level"], "spl_set", "{labels:#}");
    assert_eq!(drug["version"], "27", "{labels:#}");
    assert_eq!(drug["updated"], "2025-11-10", "{labels:#}");
    assert_eq!(
        names(drug, "brand_names"),
        ["Contrave Extended-Release"],
        "{labels:#}"
    );
    assert_eq!(
        names(drug, "alternate_names"),
        ["NALTREXONE HYDROCHLORIDE AND BUPROPION HYDROCHLORIDE"],
        "the brand is listed once, among the brands: {labels:#}"
    );
    let none = br#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;
    assert_eq!(
        openfda_label::to_drugs(none)?,
        [],
        "a no-match reply has none"
    );
    Ok(())
}

#[test]
fn drugsfda_application_becomes_its_approval_records() -> Result<(), Failure> {
    let approvals = record(drugsfda::to_approvals(&reply(
        "drug/approvals-generic-name/drugsfda/6c4008991db68e9e4c7f501cdc9dd24bb3c49b38b7a3a3b5366caf7fe3878543.json",
    )?)?)?;
    let [identity, products, latest, original, submissions] =
        [0, 1, 2, 3, 4].map(|i| part(&approvals, i));
    assert_eq!(identity["id"], "NDA209936", "{approvals:#}");
    assert_eq!(products[0]["brand_name"], "ALIQOPA", "{approvals:#}");
    assert_eq!(latest["submission_number"], "12", "{approvals:#}");
    assert_eq!(latest["date"], "2023-09-07", "{approvals:#}");
    assert_eq!(original["date"], "2017-09-14", "{approvals:#}");
    let first = submissions.get(0).unwrap_or(&Value::Null);
    assert_eq!(
        submissions.as_array().map(Vec::len),
        Some(8),
        "{approvals:#}"
    );
    assert_eq!(
        first.pointer("/0/submission_number"),
        Some(&Value::from("12")),
        "{approvals:#}"
    );
    assert!(
        first.to_string().contains("BAYER HEALTHCARE"),
        "{approvals:#}"
    );
    assert_eq!(
        first.pointer("/1/0/id"),
        Some(&Value::from("75369")),
        "{approvals:#}"
    );
    assert_eq!(original["submission_number"], "1", "{approvals:#}");
    // Submission 6 has no document list, which is not an empty one.
    assert_eq!(
        submissions.pointer("/2/1"),
        Some(&Value::Null),
        "{approvals:#}"
    );
    Ok(())
}

/// A submission row a live read refuses is left out and the rest of its application kept, as
/// BioMCP's approvals rows keep them; an empty document list stays a list.
#[test]
fn drugsfda_conversion_leaves_out_only_a_refused_row() -> Result<(), Failure> {
    let mut page: Value = serde_json::from_slice(&reply(
        "drug/approvals-generic-name/drugsfda/6c4008991db68e9e4c7f501cdc9dd24bb3c49b38b7a3a3b5366caf7fe3878543.json",
    )?)?;
    if let Some(submissions) = page.pointer_mut("/results/0/submissions") {
        if let Some(Value::Object(newest)) = submissions.get_mut(0) {
            newest.remove("submission_number");
        }
        if let Some(Value::Object(next)) = submissions.get_mut(1) {
            next.insert("application_docs".into(), Value::Array(Vec::new()));
        }
    }
    let approvals = record(drugsfda::to_approvals(&serde_json::to_vec(&page)?)?)?;
    let [identity, latest, submissions] = [0, 2, 4].map(|i| part(&approvals, i));
    assert_eq!(identity["id"], "NDA209936", "{approvals:#}");
    assert_eq!(
        submissions.as_array().map(Vec::len),
        Some(7),
        "{approvals:#}"
    );
    assert_eq!(latest["submission_number"], "11", "{approvals:#}");
    assert_eq!(
        submissions.pointer("/0/1"),
        Some(&Value::Array(Vec::new())),
        "{approvals:#}"
    );
    Ok(())
}

#[test]
fn ema_medicines_file_becomes_authorization_records() -> Result<(), Failure> {
    let file = reply(
        "drug/ema-synthetic/ema/1854254ba57f4597bd03970bf3664f62fac42eda059bf0022aaf32367297a317.json",
    )?;
    let medicines = record(ema::to_authorizations(&file)?)?;
    assert_eq!(medicines.as_array().map(Vec::len), Some(6), "{medicines:#}");
    let [identity, event, roles] = [0, 1, 2].map(|i| part(&medicines, i));
    assert_eq!(identity["id"], "EMEA/H/C/000406", "{medicines:#}");
    assert_eq!(identity["name"], "Glivec", "{medicines:#}");
    assert_eq!(event["status"], "Authorised", "{medicines:#}");
    assert!(
        roles.as_array().is_some_and(|roles| roles
            .iter()
            .any(|r| r.get("role") == Some(&Value::from("marketing_authorisation_date")))),
        "{medicines:#}"
    );
    let mut wrong_total: Value = serde_json::from_slice(&file)?;
    if let Some(total) = wrong_total.pointer_mut("/meta/total_records") {
        *total = 7.into();
    }
    assert!(
        ema::to_authorizations(&serde_json::to_vec(&wrong_total)?).is_err(),
        "a file whose rows differ from its own total is refused"
    );
    Ok(())
}

#[test]
fn who_eml_recommendation_becomes_a_listing() -> Result<(), Failure> {
    let page = reply(
        "drug/who-eml-name-matching/who-eml/094ac3c4893b87b45460cd976eb36f2f5cc60524e31a5e0a35b0a57ac7e40740.json",
    )?;
    let listing = record(who_eml::to_listing(&page)?)?;
    assert_eq!(listing["id"], "372", "{listing:#}");
    assert_eq!(
        listing["url"], "https://list.essentialmeds.org/recommendations/372",
        "{listing:#}"
    );
    assert_eq!(listing["list"], "complementary", "{listing:#}");
    assert_eq!(listing["icd11"], "4A44.5", "{listing:#}");
    assert_eq!(listing["atc"][0], "N02BA01", "{listing:#}");
    let mut rejected: Value = serde_json::from_slice(&page)?;
    if let Some(status) = rejected.pointer_mut("/statusForIndication") {
        *status = "RejectedForEml".into();
    }
    assert_eq!(
        who_eml::to_listing(&serde_json::to_vec(&rejected)?)?,
        None,
        "a recommendation not on the Model List is no listing"
    );
    Ok(())
}

#[test]
fn ddinter_partition_becomes_interaction_claims() -> Result<(), Failure> {
    let file = reply(
        "drug/ddinter-synthetic/ddinter/ab8a43a5baef4ab68d915b5d00232703730dff6c3205756437e5027d0e8bdf9a.json",
    )?;
    let claims = record(ddinter::to_interactions("A", &file)?)?;
    assert_eq!(claims[0]["anchor"]["id"], "DDInter9001", "{claims:#}");
    assert_eq!(claims[0]["partner"]["id"], "DDInter9002", "{claims:#}");
    assert_eq!(claims[0]["level"], "Moderate", "{claims:#}");
    assert_eq!(
        claims[0]["attribution"]["record"], "ddinter_downloads_code_A.csv:2",
        "{claims:#}"
    );
    // The same pair stated again, in the other order and with a level DDInter adds later, is one
    // claim with a further origin; the level kept is the first row's.
    let repeated = b"DDInterID_A,Drug_A,DDInterID_B,Drug_B,Level\r\n\
        DDInter9001,Synthetic Anchor One,DDInter9002,Synthetic PartnerTwo,Synthetic later level\r\n\
        DDInter9002,Synthetic PartnerTwo,DDInter9001,Synthetic Anchor One,Moderate\r\n";
    let claims = record(ddinter::to_interactions("B", repeated)?)?;
    assert_eq!(claims.as_array().map(Vec::len), Some(1), "{claims:#}");
    assert_eq!(claims[0]["level"], "Synthetic later level", "{claims:#}");
    assert_eq!(
        claims[0]["additional_attributions"][0]["record"], "ddinter_downloads_code_B.csv:3",
        "{claims:#}"
    );
    assert!(
        ddinter::to_interactions("Z", &file).is_err(),
        "a partition DDInter does not publish is refused"
    );
    Ok(())
}

#[test]
fn opentargets_drug_becomes_indications_and_targets() -> Result<(), Failure> {
    let evidence = record(opentargets::to_drug(&reply(
        "drug/opentargets-target-member-optional/opentargets/18cdb0a5c7e35a1500e7838e7faa70cb04c13d2591fbe703799fbacad642fbc1.json",
    )?)?)?;
    let [identity, indications, targets] =
        [0, 1, 2].map(|i| evidence.get(i).unwrap_or(&Value::Null));
    assert_eq!(identity["id"], "CHEMBL3301579", "{evidence:#}");
    let indication = indications.get(0).map(Value::to_string).unwrap_or_default();
    assert!(
        indication.contains("urothelial carcinoma") && indication.contains("MONDO_0040679"),
        "{evidence:#}"
    );
    assert!(
        targets
            .get(0)
            .is_some_and(|target| target.to_string().contains("ENSG00000107485")),
        "{evidence:#}"
    );
    assert_eq!(
        opentargets::to_drug(br#"{"data":{"drug":null}}"#)?,
        None,
        "an ID Open Targets does not hold has no drug"
    );
    assert!(
        opentargets::to_drug(br#"{"data":{"drug":null},"errors":[{"message":"bad"}]}"#).is_err(),
        "a reply stating GraphQL errors is refused"
    );
    Ok(())
}

#[test]
fn purple_book_report_becomes_presentations() -> Result<(), Failure> {
    // FDA's November 2026 monthly CSV as BioMCP ships it: public domain.
    let file = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../biomcp-adapters/src/purple_book/seed.csv"),
    )?;
    let rows = record(purple_book::to_presentations(&file)?)?;
    assert_eq!(
        rows.as_array().map(Vec::len),
        Some(2261),
        "every roster row"
    );
    let ogivri = rows
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["bla"] == "BLA761074" && row["product_number"] == "001")
        .unwrap_or(&Value::Null);
    assert_eq!(ogivri["license_type"], "351(k) Biosimilar", "{ogivri:#}");
    assert_eq!(ogivri["reference_name"], "Herceptin", "{ogivri:#}");
    assert_eq!(ogivri["reference_bla"], "BLA103792", "{ogivri:#}");
    assert_eq!(ogivri["applicant"], "Biocon Biologics Inc.", "{ogivri:#}");
    // A licence type FDA adds later is kept as printed, never refused or dropped.
    let header = "N/R/U,BLA Number,Proprietary Name,Proper Name,License Type,Strength,\
        Route of Administration,Product Presentation,Approval Date,Inter. Approval Date,\
        Ref. Product Proper Name,Ref. Product Proprietary Name,Product Number,\
        First Interchangeable Exclusivity Exp. Date,Applicant";
    let synthetic = format!(
        "Purple Book Monthly Historical Data Changes Report - March 2026,,,,,,,,,,,,,,\n\
         {header}\n{header}\n\
         ,900001,SYNTHREF,synthamab,351(a),10 mg,Intravenous,Vial,\"January 2, 2020\",,,,001,,Synthetic Labs\n\
         ,900002,SYNTHNEW,synthamab-syna,351(x) Synthetic,10 mg,Intravenous,Vial,\"March 3, 2026\",,synthamab,SYNTHREF,001,,Synthetic Bio\n"
    );
    let rows = record(purple_book::to_presentations(synthetic.as_bytes())?)?;
    let new = rows.get(1).unwrap_or(&Value::Null);
    assert_eq!(new["unlisted_license_type"], "351(x) Synthetic", "{rows:#}");
    assert_eq!(new["license_type"], Value::Null, "{rows:#}");
    assert_eq!(new["reference_bla"], "BLA900001", "{rows:#}");
    // FDA may leave a biosimilar's reference product blank. Half of one, or no name, is damage.
    let named = synthetic.replace("351(x) Synthetic", "351(k) Biosimilar");
    for (from, to, reads) in [
        ("synthamab,SYNTHREF,001", ",,001", true),
        ("synthamab,SYNTHREF,001", "synthamab,,001", false),
        ("synthamab,SYNTHREF,001", ",SYNTHREF,001", false),
        ("SYNTHNEW", "", false),
    ] {
        let changed = named.replace(from, to);
        assert_ne!(changed, named, "{from}");
        assert_eq!(
            purple_book::to_presentations(changed.as_bytes()).is_ok(),
            reads,
            "{from} as {to:?}"
        );
    }
    assert!(
        purple_book::to_presentations(b"not a Purple Book report").is_err(),
        "a file that is not a monthly report is refused"
    );
    Ok(())
}

#[test]
fn drug_enforcement_reply_becomes_recalls() -> Result<(), Failure> {
    let recalls = record(fda_drug_recall::to_recalls(&reply(
        "drug/recall-declined-records/fda-drug-recall/c3fdfa3083261df88227a536f2188ce02cd0c9125e9c7bbed22ac08cf9eafe63.json",
    )?)?)?;
    let recall = recalls.get(0).unwrap_or(&Value::Null);
    assert_eq!(
        recall["header"]["recall_number"], "D-502-2013",
        "{recalls:#}"
    );
    assert_eq!(
        recall["header"]["classification"], "Class II",
        "{recalls:#}"
    );
    assert_eq!(recall["header"]["initiated"], "2013-04-30", "{recalls:#}");
    assert_eq!(recall["code_info"], "Lot 11-309-KL", "{recalls:#}");
    // A classification FDA adds later is kept as published.
    let synthetic = br#"{"meta":{"results":{"skip":0,"limit":1,"total":1}},"results":[{
        "recall_number":"D-0001-2026","classification":"Class IV","status":"Synthetic status",
        "recalling_firm":"Synthetic Firm","recall_initiation_date":"20260105"}]}"#;
    let recalls = record(fda_drug_recall::to_recalls(synthetic)?)?;
    assert_eq!(
        recalls.pointer("/0/header/classification"),
        Some(&Value::from("Class IV")),
        "{recalls:#}"
    );
    // Olympia's page holds nine well-formed records and `D-751-013`, which a live page declines.
    let recalls = record(fda_drug_recall::to_recalls(&reply(
        "drug/recall-declined-records/fda-drug-recall/55a3b0fde3b9f568587cbb3b5649c554ba82229e7c60765b9383d96d0d91e13c.json",
    )?)?)?;
    let numbers: Vec<_> = recalls
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|recall| recall.pointer("/header/recall_number"))
        .collect();
    assert_eq!(numbers.len(), 9, "the good rows are kept: {recalls:#}");
    assert!(
        !numbers.contains(&&Value::from("D-751-013")),
        "a record without a well-formed recall number is left out: {recalls:#}"
    );
    Ok(())
}

#[test]
fn safety_communication_index_and_page_become_one_communication() -> Result<(), Failure> {
    let index = reply(
        "drug/fda-dsc/fda-dsc/8925ac0e841b8df31272450464b56636edf75de25eb1d3474a800a2e5bd0c3eb.json",
    )?;
    let page = reply(
        "drug/fda-dsc/fda-dsc/75480af8081f05d69471311776b9419236e0ca19299a25ea0178345567e1186d.json",
    )?;
    let id = "4ec3359d-b7fe-41ca-9724-9602b68d8ca6";
    let communication = record(fda_dsc::to_communication(&index, id, &page)?)?;
    assert_eq!(communication["id"], id, "{communication:#}");
    assert_eq!(
        communication["url"],
        concat!(
            "https://www.fda.gov/drugs/drug-safety-and-availability/",
            "fda-requires-warnings-about-increased-risk-serious-heart-related-events-cancer-",
            "blood-clots-and-death"
        ),
        "{communication:#}"
    );
    // The index spelling is preserved independently of the page's checked date.
    assert_eq!(
        communication["date"],
        json!({"kind": "source_text", "value": " 9-1-21 "}),
        "{communication:#}"
    );
    assert_eq!(communication["issued"], "2021-09-01", "{communication:#}");
    assert_eq!(communication["updated"], "2021-12-07", "{communication:#}");
    assert_eq!(
        communication["applications"],
        serde_json::json!(["203214", "208246", "207924", "211675"]),
        "{communication:#}"
    );
    assert_eq!(
        communication["drugs"],
        serde_json::json!(["Xeljanz", "Xeljanz XR", "Olumiant", "Rinvoq"]),
        "{communication:#}"
    );
    assert_eq!(
        fda_dsc::to_communication(&index, "not-an-fda-id", &page)?,
        None,
        "an ID the index does not list has no communication"
    );
    // An index table with no rows is refused, as a live read refuses it.
    let empty = br#"<table summary="Drug Safety Communications"><tr><th>Date</th></tr></table>"#;
    assert!(fda_dsc::to_communication(empty, id, &page).is_err());
    Ok(())
}

#[test]
fn signal_index_and_quarter_table_become_signals() -> Result<(), Failure> {
    let index = reply(
        "drug/fda-safety-signals/fda-safety-signals/fd8d024bece19a823275ce78a2601ad97759c9c00f0bbcdb8cd95ac8890d9a59.json",
    )?;
    let table = reply(
        "drug/fda-safety-signals/fda-safety-signals/31f3ee9b062d7e234178159ade639e03e1b8d768797338a7f39665f2a4d16e7c.json",
    )?;
    let url = "https://www.fda.gov/drugs/fda-adverse-event-monitoring-system-aems/july-september-2026-new-safety-information";
    let signals = record(fda_signals::to_signals(&index, url, &table)?)?;
    assert_eq!(signals.as_array().map(Vec::len), Some(4), "{signals:#}");
    assert_eq!(
        signals.pointer("/0/product"),
        Some(&Value::from("Drug class Example brand (examplemab)")),
        "{signals:#}"
    );
    assert_eq!(
        signals.pointer("/0/quarter"),
        Some(&Value::from("July - September 2026")),
        "{signals:#}"
    );
    assert_eq!(
        signals.pointer("/0/url"),
        Some(&Value::from(url)),
        "{signals:#}"
    );
    // A cell spanning two rows is repeated on each.
    assert_eq!(
        signals.pointer("/3/signal"),
        Some(&Value::from("Other signal")),
        "{signals:#}"
    );
    assert!(
        fda_signals::to_signals(&index, "/drugs/not-a-linked-report", &table).is_err(),
        "an address the index does not link is refused"
    );
    let dated_table = concat!(
        "<table><tr><th>Product Name</th><th>Potential Signal</th>",
        "<th>Additional Information(as of&nbsp;June 4, 2026)</th></tr>",
        "<tr><td>Drug A</td><td>Signal A</td><td>FDA is evaluating.</td></tr>",
        "<tr><td>Drug B</td><td>Signal B</td><td></td></tr></table>",
    );
    let dated = record(fda_signals::to_signals(
        &index,
        url,
        dated_table.as_bytes(),
    )?)?;
    assert_eq!(
        dated.pointer("/0/additional_information"),
        Some(&Value::from("FDA is evaluating. (as of June 4, 2026)")),
        "{dated:#}"
    );
    assert_eq!(
        dated.pointer("/1/additional_information"),
        Some(&Value::from("as of June 4, 2026")),
        "{dated:#}"
    );
    Ok(())
}

#[test]
fn withdrawn_approvals_page_becomes_withdrawals() -> Result<(), Failure> {
    let withdrawals = record(fda_withdrawals::to_withdrawals(&reply(
        "drug/fda-withdrawn-approvals/fda-withdrawn-approvals/5e494ccb9e8a9f928c1de46bf8497c5b439d667b2d9d270266236de2c573ed5f.json",
    )?)?)?;
    assert_eq!(
        withdrawals.as_array().map(Vec::len),
        Some(3),
        "{withdrawals:#}"
    );
    let tazverik = withdrawals.get(1).unwrap_or(&Value::Null);
    assert_eq!(
        tazverik["drug"], "Tazverik (tazemetostat)",
        "{withdrawals:#}"
    );
    assert_eq!(tazverik["approval_date"], "1/23/2020", "{withdrawals:#}");
    assert_eq!(tazverik["withdrawal_date"], "6/22/2026", "{withdrawals:#}");
    assert_eq!(
        tazverik["indication_url"],
        concat!(
            "https://wayback.archive-it.org/7993/20201222063544/https:/www.fda.gov/drugs/",
            "resources-information-approved-drugs/fda-approves-tazemetostat-advanced-epithelioid-sarcoma"
        ),
        "{withdrawals:#}"
    );
    assert!(
        fda_withdrawals::to_withdrawals(b"<p>No table</p>").is_err(),
        "a page without FDA's table is refused"
    );
    Ok(())
}

#[test]
fn who_prequalification_export_becomes_rows() -> Result<(), Failure> {
    // WHO PQ is noncommercial, so its replies are synthetic.
    let rows = record(who_pq::to_rows(&reply(
        "drug/who-synthetic/who-pq/cb08866b648e3cc07f70f0482c18ba375ca781dfae95d246f8cd7bbcd6dde597.json",
    )?)?)?;
    assert_eq!(rows.as_array().map(Vec::len), Some(4), "{rows:#}");
    assert_eq!(rows[0]["reference"], "SYN-0001", "{rows:#}");
    assert_eq!(rows[0]["prequalified_on"], "2019-12-23", "{rows:#}");
    assert_eq!(
        rows[1]["prequalified_on_status"], "not-published",
        "{rows:#}"
    );
    // A date WHO writes in a new form is kept as text, never refused or dropped.
    let synthetic = "WHO Reference Number,\"INN, Dosage Form and Strength\",Product Type,\
        Therapeutic Area,Applicant,Dosage Form,Basis of Listing,Date of Prequalification\n\
        SYN-0009,Synthamab 10 mg,Synthetic type,Synthetic area,Synthetic applicant,\
        Synthetic vial,Synthetic basis,Q3 2026\n";
    let rows = record(who_pq::to_rows(synthetic.as_bytes())?)?;
    assert_eq!(rows[0]["date_of_prequalification"], "Q3 2026", "{rows:#}");
    assert_eq!(rows[0]["prequalified_on_status"], "unreadable", "{rows:#}");
    assert_eq!(
        rows[0]["prequalified_on"],
        json!({"kind": "source_text", "value": "Q3 2026"})
    );
    Ok(())
}
