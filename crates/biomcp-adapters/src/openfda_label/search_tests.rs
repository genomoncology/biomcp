//! Made-up labels: a name page keeps only what the label choice reads, and names match one rule.
use super::super::{Record, raw};

#[test]
fn name_pages_keep_only_what_the_label_choice_reads() {
    let label = serde_json::json!({
        "id": "0f3b2a3e-37a6-4a7c-9c43-6a4a7b0e2c11",
        "set_id": "fb832474-88d9-4e29-95cd-fbc446944cc4",
        "version": "12",
        "effective_time": "20240101",
        "openfda": {"brand_name": ["Glumetza"], "generic_name": ["METFORMIN HYDROCHLORIDE"],
            "application_number": ["NDA021748"],
            "spl_set_id": ["fb832474-88d9-4e29-95cd-fbc446944cc4"]},
        "indications_and_usage": ["1 INDICATIONS AND USAGE 1.1 Type 2 diabetes"],
        "adverse_reactions": ["6 ADVERSE REACTIONS ..."],
        "clinical_studies_table": ["<table>...</table>"]
    });
    let mut rows = vec![Record(
        serde_json::from_value::<raw::Record>(label).expect("label decodes"),
    )];
    let chosen = |row: &Record| format!("{:?} {:?}", row.header(), row.original_packager());
    let before = chosen(&rows[0]);
    super::choice_sections(&mut rows);
    assert!(!rows[0].has_heading("adverse_reactions"));
    assert!(!rows[0].has_heading("clinical_studies_table"));
    assert!(!rows[0].has_heading("indications_and_usage"));
    assert_eq!(chosen(&rows[0]), before);
}

#[test]
fn a_brand_spelled_like_its_generic_is_the_generic_name() {
    let label = serde_json::json!({
        "id": "0f3b2a3e-37a6-4a7c-9c43-6a4a7b0e2c12",
        "set_id": "fb832474-88d9-4e29-95cd-fbc446944cc5",
        "version": "1",
        "effective_time": "20240101",
        "openfda": {"brand_name": ["Synthab 7"], "generic_name": ["SYNTHAB-7"],
            "spl_set_id": ["fb832474-88d9-4e29-95cd-fbc446944cc5"]}
    });
    let row = Record(serde_json::from_value::<raw::Record>(label).expect("label decodes"));
    let asked = biodata::Text::new("synthab 7").expect("name");
    assert_eq!(
        row.exact_name_match(&asked),
        Some(biomcp_types::DrugNameMatch::Generic)
    );
}

#[test]
fn untagged_text_name_stops_at_mark_before_ndc_without_cutting_other_brands() {
    let label = |set_id: &str, pde: &str, pdp: &str| {
        Record(
            serde_json::from_value::<raw::Record>(serde_json::json!({
                "id": set_id,
                "set_id": set_id,
                "version": "1",
                "effective_time": "20260220",
                "openfda": {},
                "spl_product_data_elements": [pde],
                "package_label_principal_display_panel": [pdp]
            }))
            .expect("label decodes"),
        )
    };
    let breyanzi = label(
        "594bb413-af3b-4b97-afb3-bfe2b174f2ed",
        "BREYANZI Lisocabtagene maraleucel BREYANZI (CD4) LISOCABTAGENE MARALEUCEL",
        "PRINCIPAL DISPLAY PANEL - Kit Carton lisocabtagene maraleucel Breyanzi ™ lisocabtagene maraleucel Breyanzi ® NDC 73153-900-01 Rx only",
    );
    assert_eq!(
        breyanzi
            .header()
            .expect("header")
            .name
            .as_ref()
            .map(biodata::Text::as_str),
        Some("BREYANZI")
    );
    let kymriah = label(
        "aad3ba54-dfd3-4cb3-9e2b-c5ef89559189",
        "KYMRIAH tisagenlecleucel TISAGENLECLEUCEL",
        "PRINCIPAL DISPLAY PANEL tisagenlecleucel KYMRIAH ® NDC 0078-0958-19 Human T cells",
    );
    assert_eq!(
        kymriah
            .header()
            .expect("header")
            .name
            .as_ref()
            .map(biodata::Text::as_str),
        Some("KYMRIAH")
    );
    let unmarked_ndc = label(
        "11111111-1111-4111-8111-111111111111",
        "Vicks VapoRub ADVANCED PLUS Camphor",
        "NEW VICKS ® VapoRub™ ADVANCED PLUS COUGH SUPPRESSANT",
    );
    assert_eq!(unmarked_ndc.header().expect("header").name, None);
}

#[test]
fn untagged_scope_replaces_only_the_application_number_clause() {
    let query: biomcp_types::DrugSearch = serde_json::from_value(serde_json::json!({
        "source": "openfda-label",
        "mechanism_of_action": "CD3",
        "application_type": ["bla"]
    }))
    .expect("query");
    assert_eq!(
        super::scope(&query).as_deref(),
        Some("mechanism_of_action:\"CD3\" AND openfda.application_number:(BLA*)")
    );
    assert_eq!(
        super::untagged_scope(&query).as_deref(),
        Some("mechanism_of_action:\"CD3\" AND NOT _exists_:openfda.application_number")
    );
    let unfiltered: biomcp_types::DrugSearch = serde_json::from_value(serde_json::json!({
        "source": "openfda-label",
        "mechanism_of_action": "CD3"
    }))
    .expect("query");
    assert_eq!(super::untagged_scope(&unfiltered), None);
}
