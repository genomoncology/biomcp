use serde_json::json;

#[test]
fn native_target_identity_does_not_require_an_invented_gene() {
    use biodata::{DrugNativeReference, DrugNativeTarget, DrugTargetRelation};
    let value = json!(
        {"drug":{"id":"CHEMBL1","namespace":"chembl","name":"synthetic drug","identity_level":"unknown"},"native_target":{"namespace":"chembl",
        "id":"CHEMBL999","label":"synthetic target complex","url":"https://example.org/target"},"relation":"native action",
        "mechanism":"source mechanism wording","references":[{"ref_type":"native publication","ref_id":"synthetic-1",
        "ref_url":"https://example.org/reference"}],"attribution":{"source":"chembl"}}
    );
    let parsed: DrugTargetRelation =
        serde_json::from_value(value.clone()).expect("native target without gene");
    assert!(parsed.target().is_none());
    assert_eq!(
        parsed.relation().expect("native relation").as_str(),
        "native action"
    );
    assert_eq!(
        parsed.mechanism().expect("native mechanism").as_str(),
        "source mechanism wording"
    );
    let native = {
        let mut record = DrugNativeTarget::new(
            "chembl".parse().expect("source"),
            "CHEMBL999".parse().expect("id"),
        );
        record.label = Some("synthetic target complex".parse().expect("label"));
        record.url = Some("https://example.org/target".parse().expect("link"));
        record
    };
    let reference = {
        let mut record = DrugNativeReference::new("native publication".parse().expect("type"));
        record.ref_id = Some("synthetic-1".parse().expect("id"));
        record.ref_url = Some("https://example.org/reference".parse().expect("link"));
        record
    };
    assert_eq!(parsed.references(), &[reference]);
    let rebuilt = DrugTargetRelation::new(
        parsed.drug().clone(),
        None,
        Some(native),
        parsed.relation().cloned(),
        parsed.mechanism().cloned(),
        parsed.references().into(),
        parsed.attribution().clone(),
    )
    .expect("checked target constructor");
    assert_eq!(rebuilt, parsed);
    assert!(
        DrugTargetRelation::new(
            parsed.drug().clone(),
            None,
            None,
            parsed.relation().cloned(),
            None,
            Box::default(),
            parsed.attribution().clone()
        )
        .is_err()
    );
    gene_only_target(&parsed).expect("valid gene-only target");
    assert_eq!(serde_json::to_value(parsed).expect("target JSON"), value);
    let mut missing = value;
    missing
        .as_object_mut()
        .expect("target object")
        .remove("native_target");
    assert!(serde_json::from_value::<DrugTargetRelation>(missing).is_err());
}
fn gene_only_target(
    parsed: &biodata::DrugTargetRelation,
) -> Result<(), Box<dyn std::error::Error>> {
    use biodata::DrugTargetRelation;
    let gene = biodata::SourceGeneRef::new("source gene".parse()?, None, None, None)?;
    let gene_only = DrugTargetRelation::new(
        parsed.drug().clone(),
        Some(gene.clone()),
        None,
        parsed.relation().cloned(),
        None,
        Box::default(),
        parsed.attribution().clone(),
    )?;
    assert_eq!(
        gene_only.target(),
        Some(&gene),
        "gene target must be retained"
    );
    let gene_json = serde_json::to_value(&gene_only)?;
    assert!(
        gene_json.get("native_target").is_none(),
        "gene-only target has no native target"
    );
    assert_eq!(
        gene_json.get("target"),
        Some(&json!({"label":"source gene"})),
        "gene label must be retained"
    );
    assert_eq!(
        serde_json::from_value::<DrugTargetRelation>(gene_json)?,
        gene_only,
        "the gene-only relation must round-trip"
    );
    Ok(())
}

#[test]
fn native_indication_ids_keep_their_own_labels_stage_and_references() {
    use biodata::{DrugDiseaseReference, DrugIndicationClaim, DrugStage};
    let value = json!(
        {"drug":{"id":"CHEMBL1","namespace":"chembl","name":"synthetic drug","identity_level":"unknown"},
        "indication":"source indication wording","disease_references":[{"namespace":"EFO","id":"EFO:synthetic",
        "label":"native EFO wording"},{"namespace":"MeSH","id":"Dsynthetic","label":"different native MeSH wording"}],
        "stage":{"field":"max_phase_for_ind","value":"3.0"},"references":[{"ref_type":"native trial","ref_id":"synthetic-trial",
        "ref_url":"https://example.org/trial"}],"attribution":{"source":"chembl"}}
    );
    let parsed: DrugIndicationClaim =
        serde_json::from_value(value.clone()).expect("native indication");
    assert_eq!(
        parsed.statement.disease_references.first(),
        Some(&{
            let mut record = DrugDiseaseReference::new(
                "EFO".parse().expect("namespace"),
                "EFO:synthetic".parse().expect("id"),
            );
            record.label = Some("native EFO wording".parse().expect("label"));
            record
        })
    );
    assert_eq!(
        parsed.statement.stage,
        Some(DrugStage::new("max_phase_for_ind".into(), "3.0".into()))
    );
    assert_eq!(
        serde_json::to_value(parsed).expect("indication JSON"),
        value
    );
    let stage: DrugStage =
        serde_json::from_value(json!({"field":" native_field ","value":" 3.0 \n"}))
            .expect("unchanged stage strings");
    assert_eq!(stage.field.as_ref(), " native_field ");
    assert_eq!(stage.value.as_ref(), " 3.0 \n");
}
