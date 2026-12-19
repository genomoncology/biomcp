//! A program that is not BioMCP turns a saved source reply into its BioData record by calling one
//! public function, with no network and no BioMCP settings.
use crate::support;

use biomcp_adapters::{
    cbioportal, cellosaurus, chembl, ctgov, faers, fda_510k, fda_cdx, fda_device_recall, fda_pma,
    gnomad, gtr, gwas, hpa, maude, mydisease, nci, nih_reporter, ols, orphadata, pubmed, reactome,
    seer, string_db, vaers,
};
use serde_json::{Value, json};
use support::{record, reply};

#[test]
fn clinicaltrials_gov_study_becomes_a_trial_protocol() {
    let trial: biodata::TrialProtocol = ctgov::to_trial(&reply(
        "trial/arm-projection/ctgov/4432633850da6d9867496f3b30aabd5cf67858757e3c73e8d0db69e16a66e381.json",
    ).unwrap())
    .unwrap();
    let trial = record(trial).unwrap();
    assert_eq!(
        trial["id"],
        json!({"namespace": "nct", "id": "NCT09999999"}),
        "{trial:#}"
    );
    assert_eq!(trial["status"], "RECRUITING", "{trial:#}");
    assert!(
        trial["title"]
            .as_str()
            .unwrap()
            .starts_with("A Study to Compare Sacituzumab"),
        "{trial:#}"
    );
}

#[test]
fn clinicaltrials_gov_study_results_become_trial_result_records() {
    let records = ctgov::to_trial_results(&reply(
        "trial/get/NCT02987543/ctgov/845845c0e685d116ab6315211eb651ee1cc54d220706a209f4d979d28976b139.json",
    ).unwrap())
    .unwrap();
    let records = record(records).unwrap();
    assert_eq!(records[0]["record"], "outcome", "{records:#}");
    assert_eq!(
        records[0]["data"]["title"],
        "Confirmed Objective Response Rate (ORR) by Blinded Independent Central Review (BICR) - Cohort A Only",
        "{records:#}"
    );
    assert_eq!(records[10]["record"], "flow-period", "{records:#}");
    assert_eq!(
        records[10]["data"]["milestones"][0]["achievements"][0],
        json!({"groupId": "FG000", "numSubjects": "162"}),
        "{records:#}"
    );
}

#[test]
fn nci_trial_becomes_a_trial_protocol() {
    let trial: biodata::TrialProtocol = nci::to_trial(&reply(
        "trial/nci/get/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json",
    ).unwrap())
    .unwrap();
    let trial = record(trial).unwrap();
    assert_eq!(
        trial["id"],
        json!({"namespace": "nci", "id": "NCI-2021-12653"}),
        "{trial:#}"
    );
    assert_eq!(trial["secondary_ids"][0]["id"], "NCT05136196", "{trial:#}");
    assert_eq!(trial["status"], "Active", "{trial:#}");
    assert_eq!(trial["phases"], json!(["II"]), "{trial:#}");
}

#[test]
fn nci_organization_page_becomes_trial_organizations() {
    let organizations: Vec<biodata::TrialOrganization> = nci::to_organizations(&reply(
        "organization/native/nci/93f8158870949c953685daa3264f9e2a0f92fcc67c030481a55c43017bda1dec.json",
    ).unwrap())
    .unwrap();
    let organizations = record(organizations).unwrap();
    assert_eq!(
        organizations.as_array().unwrap().len(),
        11,
        "{organizations:#}"
    );
    assert_eq!(
        organizations[0]["name"], "Dana Farber Community Cancer Care-Quincy",
        "{organizations:#}"
    );
    assert_eq!(organizations[0]["city"], "Quincy", "{organizations:#}");
    assert_eq!(organizations[0]["count"], 7, "{organizations:#}");
    assert!(
        organizations[0]["coordinates"]["latitude"].is_number(),
        "{organizations:#}"
    );
}

#[test]
fn nci_biomarker_page_becomes_biomarker_concepts() {
    let concepts: Vec<biodata::BiomarkerConceptDetail> = nci::to_biomarkers(&reply(
        "biomarker/native/nci/f463b2a5a64a75a8f72dad1c34785b8f50f90cbaa7929064e6b2a7449cb67d3a.json",
    ).unwrap())
    .unwrap();
    let concepts = record(concepts).unwrap();
    assert_eq!(
        concepts[0]["header"]["codes"],
        json!(["C96022"]),
        "{concepts:#}"
    );
    assert_eq!(concepts[0]["header"]["name"], "CD274 Gene", "{concepts:#}");
    assert_eq!(
        concepts[0]["eligibility_criterion"],
        json!(["inclusion", "exclusion"]),
        "{concepts:#}"
    );
}

#[test]
fn faers_single_report_get_becomes_a_faers_report() {
    let report: Option<biodata::FaersReport> = faers::to_report(&reply(
        "adverse-event/faers-code-words/faers/30b19aed3f51c9829206f1f59fbaf4b2911ee722bb76b728a6f8e82107577339.json",
    ).unwrap())
    .unwrap();
    let report = record(report).unwrap();
    assert_eq!(report["report_id"], "101", "{report:#}");
    assert_eq!(
        report["patient"]["sex"],
        json!({"meaning": "female", "code": "2"}),
        "{report:#}"
    );
}

#[test]
fn hpa_gene_becomes_gene_expression() {
    let expression: biodata::GeneExpression = hpa::to_expression(&reply(
        "gene/expression/hpa/e4e87df6f04fe798b33820464253401a35ceefcc7d40cdd966adfc68d5bf56b6.json",
    ).unwrap())
    .unwrap();
    let expression = record(expression).unwrap();
    assert_eq!(
        expression["rna_tissue_specificity"], "Group enriched",
        "{expression:#}"
    );
    assert_eq!(
        expression["rna_tissue_ntpm"][0],
        json!({"tissue": "lung", "ntpm": {"value": 237.8, "unit": "nTPM"}}),
        "{expression:#}"
    );
}

#[test]
fn maude_page_becomes_maude_reports() {
    let reports: Vec<biodata::MaudeReport> = maude::to_reports(&reply(
        "adverse-event/adapter-values/maude/maude/e319837454cf0af469c2eb3fb559e4e98e60ed6a9b2b5736910294030d025ade.json",
    ).unwrap())
    .unwrap();
    let reports = record(reports).unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 1, "{reports:#}");
    assert_eq!(reports[0]["report_id"], "160", "{reports:#}");
}

#[test]
fn cdc_wonder_table_becomes_a_vaers_table() {
    let table: biodata::VaersTable = vaers::to_table(&reply(
        "adverse-event/vaers-symptoms-by-reports/vaers/a6aa0bfce374ffeb0157a8a1a1ac193d48e9ee7dfdb2b9a9669fd99525c3b161.json",
    ).unwrap())
    .unwrap();
    let table = record(table).unwrap();
    assert_eq!(table["vaccine"]["code"], "COVID19", "{table:#}");
    assert!(
        !table["rows"].as_array().unwrap().is_empty(),
        "every row of the table is kept: {table:#}"
    );
    assert!(table.get("interpretation").is_none(), "{table:#}");
}

#[test]
fn mydisease_record_becomes_a_disease() {
    let disease: biodata::Disease = mydisease::to_disease(&reply(
        "disease/native-mydisease/mydisease/a42bcd0787354a28a9b9d27d7066eb4f1c17ab3d945137b7f44ce5a9271dc35d.json",
    ).unwrap())
    .unwrap();
    let disease = record(disease).unwrap();
    assert_eq!(
        disease["concept"],
        json!({"id": "MONDO:0007254", "label": "breast cancer"}),
        "{disease:#}"
    );
    assert_eq!(disease["attribution"]["source"], "mydisease", "{disease:#}");
}

#[test]
fn ols_term_becomes_a_disease() {
    let disease: biodata::Disease = ols::to_disease(&reply(
        "disease/monarch-obsolete/ols/9a4c9a6f30d920a936d2717ed07a75c5a091e15845190bd1381b7c5af40ce77c.json",
    ).unwrap())
    .unwrap();
    let disease = record(disease).unwrap();
    assert_eq!(disease["concept"]["id"], "MONDO:0020668", "{disease:#}");
    assert_eq!(disease["obsolete"], true, "{disease:#}");
    assert_eq!(
        disease["replaced_by"],
        json!(["MONDO:0010047"]),
        "{disease:#}"
    );
}

#[test]
fn orphadata_product_becomes_diseases() {
    let diseases: Vec<biodata::Disease> = orphadata::to_diseases(&reply(
        "disease/orphanet-id/orphadata/c838308fd63b321859536b19354d76c887fbfcb204a56e70ea5b1754c7b27318.json",
    ).unwrap())
    .unwrap();
    let diseases = record(diseases).unwrap();
    assert_eq!(
        diseases[0]["concept"],
        json!({"id": "ORPHA:115", "label": "Synthetic disorder"}),
        "{diseases:#}"
    );
    assert_eq!(
        diseases[0]["attribution"]["version"], "synthetic-1",
        "{diseases:#}"
    );
}

#[test]
fn pubmed_efetch_becomes_articles() {
    let articles: Vec<biodata::Article> = pubmed::to_articles(&reply(
        "article/get/synthetic-readable/pubmed/6663f154ed59cff1ac31cb7b27e5aa58d60d5584d1cf13bce563f11bd942d701.json",
    ).unwrap())
    .unwrap();
    let articles = record(articles).unwrap();
    assert_eq!(articles[0]["pmid"], "39214094", "{articles:#}");
    assert_eq!(
        articles[0]["title"], "Synthetic readable record.",
        "{articles:#}"
    );
}

/// The columns of GTR's test-version report, in file order.
const GTR_COLUMNS: [&str; 31] = [
    "test_accession_ver",
    "name_of_laboratory",
    "name_of_institution",
    "facility_state",
    "facility_postcode",
    "facility_country",
    "CLIA_number",
    "state_licenses",
    "state_license_numbers",
    "lab_test_id",
    "last_touch_date",
    "lab_test_name",
    "manufacturer_test_name",
    "test_development",
    "lab_id",
    "condition_identifiers",
    "indication_types",
    "inheritances",
    "method_categories",
    "methods",
    "platforms",
    "genes",
    "drug_responses",
    "now_current",
    "test_currStat",
    "test_pubStat",
    "lab_currStat",
    "lab_pubStat",
    "test_create_date",
    "test_deletion_date",
    "test_order_code",
];

/// One synthetic test-version row.
const GTR_ROW: [&str; 31] = [
    "GTR000900001.2",
    "Synthetic Lab",
    "",
    "Ohio",
    "",
    "United States",
    "00D0000000",
    "",
    "",
    "SYN-1",
    "2026-06-29",
    "Synthetic panel",
    "",
    "",
    "90001",
    "",
    "",
    "",
    "Sequence analysis|Deletion/duplication analysis",
    "",
    "",
    "SYN1|SYN2",
    "",
    "1",
    "1",
    "1",
    "1",
    "1",
    "2020-01-15",
    "",
    "",
];

#[test]
fn gtr_test_version_report_becomes_test_versions() {
    let report = format!("{}\n{}\n", GTR_COLUMNS.join("\t"), GTR_ROW.join("\t"));
    let versions: Vec<biodata::GtrTestVersion> = gtr::to_test_versions(report.as_bytes()).unwrap();
    let versions = record(versions).unwrap();
    assert_eq!(versions.as_array().unwrap().len(), 1, "{versions:#}");
    assert_eq!(versions[0]["id"], "GTR000900001.2", "{versions:#}");
    assert_eq!(versions[0]["name"], "Synthetic panel", "{versions:#}");
    assert_eq!(
        versions[0]["laboratory"],
        json!({"id": "90001", "name": "Synthetic Lab", "state": "Ohio", "country": "United States"}),
        "{versions:#}"
    );
    assert_eq!(versions[0]["clia_number"], "00D0000000", "{versions:#}");
    assert_eq!(
        versions[0]["native_status"]["test_currStat"], "1",
        "{versions:#}"
    );
    assert_eq!(versions[0]["genes"], "SYN1|SYN2", "{versions:#}");
    assert!(
        gtr::to_test_versions(b"{}").is_err(),
        "JSON is not GTR's report"
    );
    let ragged = format!("{}\nGTR000900002.1\tbroken row\n", GTR_COLUMNS.join("\t"));
    assert!(
        gtr::to_test_versions(ragged.as_bytes()).is_err(),
        "a row with missing cells is not a test version"
    );
}

#[test]
fn fda_pma_page_becomes_device_submissions() {
    let submissions: Vec<biodata::DeviceSubmission> = fda_pma::to_submissions(&reply(
        "diagnostic/pma-synthetic/fda-pma/22610884e353dc1424045ed5dcf91224345d4c394ec9dcdda24c91af8b734f19.json",
    ).unwrap())
    .unwrap();
    let submissions = record(submissions).unwrap();
    assert_eq!(submissions[0]["pma_number"], "P150013", "{submissions:#}");
    assert_eq!(
        submissions[0]["supplement_number"], "S021",
        "{submissions:#}"
    );
    assert_eq!(
        submissions[0]["ao_statement"], "Synthetic statement. S021",
        "{submissions:#}"
    );
}

#[test]
fn fda_510k_page_becomes_device_clearances() {
    let clearances: Vec<biodata::DeviceClearance> = fda_510k::to_clearances(&reply(
        "diagnostic/classification-name/fda-510k/7eac872c02e20b4718aefbdcb5727fefe6e1337c7322cdfa879646f5f2bac330.json",
    ).unwrap())
    .unwrap();
    let clearances = record(clearances).unwrap();
    assert_eq!(clearances.as_array().unwrap().len(), 2, "{clearances:#}");
    assert_eq!(clearances[0]["k_number"], "K231776", "{clearances:#}");
    assert_eq!(clearances[0]["decision_code"], "SESE", "{clearances:#}");
}

#[test]
fn fda_device_recall_page_becomes_device_recalls() {
    let recalls: Vec<biodata::DeviceRecall> = fda_device_recall::to_recalls(&reply(
        "diagnostic/recall-synthetic/fda-device-recall/cac937db61fc60758d0271b7d721ba1eb600a3994dfaf078369f1b6700f11260.json",
    ).unwrap())
    .unwrap();
    let recalls = record(recalls).unwrap();
    assert_eq!(
        recalls[0]["header"]["recall_number"], "Z-0001-2024",
        "{recalls:#}"
    );
    assert_eq!(
        recalls[0]["header"]["initiated"], "2024-01-02",
        "{recalls:#}"
    );
    assert_eq!(recalls[0]["k_numbers"], json!(["K000001"]), "{recalls:#}");
    assert!(recalls[0].get("classification").is_none(), "{recalls:#}");
}

#[test]
fn fda_companion_page_becomes_companion_relations() {
    let rows: Vec<biodata::CompanionDiagnosticRelation> = fda_cdx::to_relations(&reply(
        "diagnostic/fda-cdx-synthetic/fda-cdx/167d3ab4bb08b0aeefdca41747ad9bc93e00c58eb628e35ce82898350f42428b.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    assert_eq!(rows[0]["kind"], "individual", "{rows:#}");
    assert_eq!(
        rows[0]["cells"]["Diagnostic Name (Manufacturer)"]["text"], "Synthetic assay",
        "{rows:#}"
    );
    assert_eq!(rows[0]["device_ids"], json!(["P200010/S026"]), "{rows:#}");
}

#[test]
fn a_reply_from_another_source_is_an_error_not_a_record() {
    let study = reply(
        "trial/arm-projection/ctgov/4432633850da6d9867496f3b30aabd5cf67858757e3c73e8d0db69e16a66e381.json",
    )
    .unwrap();
    assert!(
        pubmed::to_articles(&study).is_err(),
        "JSON is not a PubMed EFetch set"
    );
    assert!(
        mydisease::to_disease(b"{}").is_err(),
        "an empty object names no disease"
    );
}

#[test]
fn an_openfda_page_short_of_its_reported_window_is_an_error() {
    let short = |path: &str, total: u64, limit: u64| {
        let mut page: Value = serde_json::from_slice(&reply(path).unwrap()).unwrap();
        page["meta"]["results"]["total"] = json!(total);
        page["meta"]["results"]["limit"] = json!(limit);
        serde_json::to_vec(&page).unwrap()
    };
    let faers = short(
        "adverse-event/faers-code-words/faers/30b19aed3f51c9829206f1f59fbaf4b2911ee722bb76b728a6f8e82107577339.json",
        2,
        5,
    );
    assert!(
        faers::to_report(&faers).is_err(),
        "one FAERS row of two reported"
    );
    let maude = short(
        "adverse-event/adapter-values/maude/maude/e319837454cf0af469c2eb3fb559e4e98e60ed6a9b2b5736910294030d025ade.json",
        2,
        2,
    );
    assert!(
        maude::to_reports(&maude).is_err(),
        "one MAUDE row of two reported"
    );
}

#[test]
fn reactome_search_becomes_pathways_without_highlighting() {
    let pathways: Vec<biodata::Pathway> = reactome::to_pathways(&reply(
        "pathway/native/reactome/068ca1e85b5e52d4f97ef000a27cda13fa792ba769f1c3bce31135241840f373.json",
    ).unwrap())
    .unwrap();
    let first = record(&pathways[0]).unwrap();
    assert_eq!(
        first["id"],
        json!({"namespace": "reactome", "id": "R-HSA-109581"}),
        "{first:#}"
    );
    assert_eq!(first["name"], "Apoptosis", "{first:#}");
    assert_eq!(first["species"], "Homo sapiens", "{first:#}");
}

#[test]
fn seer_catalog_becomes_disease_sites() {
    let sites: Vec<biodata::DiseaseSite> = seer::to_sites(&reply(
        "disease/seer-synthetic/seer/223a28d053d7e4bbf1a87ce337a5b800d2839356b691fa24ee0df85d7d52be5c.json",
    ).unwrap())
    .unwrap();
    let sites = record(sites).unwrap();
    assert!(
        sites
            .as_array()
            .unwrap()
            .iter()
            .any(|site| site["code"] == "55" && site["label"] == "Example site"),
        "{sites:#}"
    );
}

#[test]
fn gwas_catalog_association_becomes_a_gwas_association() {
    let association: biodata::GwasAssociation = gwas::to_association(&reply(
        "gwas/association-scope/gwas/6ea2c17a92efc171b8af2a9f28ac17e28c9eed08f477b8be4809ba6f18b454d3.json",
    ).unwrap())
    .unwrap();
    let association = record(association).unwrap();
    assert_eq!(association["id"], "association:62069681", "{association:#}");
    assert_eq!(association["study"], "GCST010343", "{association:#}");
    assert!(association["exact_p_value"].is_object(), "{association:#}");
}

#[test]
fn gnomad_variant_becomes_gnomad_population_counts() {
    let population: biodata::GnomadPopulation = gnomad::variant::to_population(&reply(
        "variant/round-two-population/gnomad/e0067c556c2d160afc3cca80e1b3cdd8ebe7abf51a05261e896c79de815683c5.json",
    ).unwrap())
    .unwrap()
    .unwrap();
    let population = record(population).unwrap();
    assert_eq!(population["variant"], "7-50528133-T-A", "{population:#}");
    assert_eq!(population["dataset_version"], "4.1.0", "{population:#}");
    assert_eq!(population["exome"]["data_type"], "exomes", "{population:#}");
    assert_eq!(
        population["exome"]["frequency"]["allele_count"], 43,
        "{population:#}"
    );
    assert!(
        gnomad::variant::to_population(br#"{"data":{"variant":null},"errors":[]}"#).is_err(),
        "a null variant needs gnomAD's one not-found error"
    );
    assert!(
        gnomad::variant::to_population(br#"{"data":{"variant":{"variant_id":5}}}"#).is_err(),
        "a variant gnomAD returned but the adapter refused is not a miss"
    );
}

#[test]
fn string_partners_become_protein_interactions() {
    let rows: Vec<biodata::ProteinInteraction> = string_db::to_interactions(&reply(
        "protein/string-interactions/string-db/2b6093537f10ad8055f6fa9a67cb15f543e5ac75a4244acad118f5794097b667.json",
    ).unwrap())
    .unwrap();
    assert_eq!(rows.len(), 313);
    let first = record(&rows[0]).unwrap();
    assert_eq!(first["name"], "RPA3", "{first:#}");
    assert_eq!(first["score"], 0.999, "{first:#}");
}

#[test]
fn chembl_cell_page_becomes_cell_records() {
    let rows: Vec<biodata::CellLineChemblRecord> = chembl::to_cells(&reply(
        "cell-line/native-sections/chembl/55acd40c0784031de0551174b5bf8ec7d0e55f36e78d126c61dbcd6abc1f9645.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    assert_eq!(rows[0]["id"], "CHEMBL3308378", "{rows:#}");
    assert_eq!(rows[0]["cellosaurus_id"], "CVCL_0004", "{rows:#}");
}

#[test]
fn cellosaurus_release_info_becomes_a_source_release() {
    let release: biodata::SourceRelease = cellosaurus::to_release(&reply(
        "cell-line/native-sections/cellosaurus/9c46f13c0155f9636052af448b2fa456c7e7f6d4b424097da821daa59c794a9c.json",
    ).unwrap())
    .unwrap();
    assert_eq!(
        record(release).unwrap(),
        json!({"version": "57.0", "updated": "2026-10-22"})
    );
}

#[test]
fn cbioportal_mutation_page_becomes_study_mutations() {
    let rows: Vec<biodata::StudyMutation> = cbioportal::to_mutations(&reply(
        "study/card-section-totals/cbioportal/92fc59338b6a73942205fe29ca7c9bad8577943e67835c0195ae2cbd387e7044.json",
    ).unwrap())
    .unwrap();
    assert_eq!(rows.len(), 245);
    let first = record(&rows[0]).unwrap();
    assert_eq!(first["protein_change"], "C251R", "{first:#}");
    assert_eq!(first["mutation_type"], "Missense_Mutation", "{first:#}");
}

#[test]
fn reporter_page_becomes_grants() {
    let rows: Vec<biodata::Grant> = nih_reporter::to_grants(&reply(
        "grant/search/nih-reporter/8fa6e41cff603369161fa64dcd863789a66424d2d1f2cc6ef8363c21af3ccd56.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    assert_eq!(rows[0]["project"], "5P50CA265826-05", "{rows:#}");
    assert_eq!(rows[0]["fiscal_year"], 2026, "{rows:#}");
}

#[test]
fn cli_converts_saved_reply_to_json() {
    let trial = support::run_cli(
        "ctgov",
        "trial/arm-projection/ctgov/4432633850da6d9867496f3b30aabd5cf67858757e3c73e8d0db69e16a66e381.json",
    )
    .unwrap();
    assert_eq!(
        trial["id"],
        json!({"namespace": "nct", "id": "NCT09999999"}),
        "{trial:#}"
    );
    assert_eq!(trial["status"], "RECRUITING", "{trial:#}");
}
