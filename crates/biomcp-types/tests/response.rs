//! Public response values retain native source fields and distinguish data from failure.
use biodata::Text;
use biodata::TrialDiseaseRef;
use biomcp_types::{ClinGenValidity, CosmicFragment, Reason, Section, Source, SourceRecord};
use serde_json::json;
#[test]
fn source_updates_keep_dates_and_timestamp_precision_distinct() {
    for wire in [
        json!("2024"),
        json!("2024-05"),
        json!("2024-05-03"),
        json!({"value":"2024-05-03T10:00:00.000100+02:00","timezone":"in-value"}),
    ] {
        let value: biomcp_types::SourceUpdated = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(value).unwrap(), wire);
    }
}
#[test]
fn local_source_timestamps_keep_precision_without_inventing_a_timezone() {
    for (native, timezone) in [
        ("2020-05-08T17:33:59.756164", "source-gave-none"),
        ("2020-05-08T17:33:59", "source-gave-none"),
        ("2024-05-03T10:00:00.000100+02:00", "in-value"),
    ] {
        let checked: biomcp_types::SourceDateTime = native.parse().unwrap();
        let wire = json!({"value":native,"timezone":timezone});
        assert_eq!(serde_json::to_value(&checked).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<biomcp_types::SourceDateTime>(wire).unwrap(),
            checked
        );
    }
    for malformed in [
        "2024-02-30T10:00:00",
        "2024-05-03T24:00:00",
        "2024-05-03T10:00:00.",
    ] {
        assert!(malformed.parse::<biomcp_types::SourceDateTime>().is_err());
    }
    assert!(
        serde_json::from_value::<biomcp_types::SourceTimestamp>(
            json!({"value":"2020-05-08T17:33:59.756164","timezone":"source-gave-none"})
        )
        .is_err()
    );
}
#[test]
fn source_timestamp_values_check_rfc3339_without_changing_offset_or_precision() {
    use biomcp_types::SourceTimestampValue;
    for native in [
        "2024-05-03T10:00:00+02:00",
        "2024-05-03T10:00:00.000100-04:30",
        "2024-02-29t00:00:00.123456789012z",
        "2024-05-03T10:00:00-00:00",
        "1990-12-31T23:59:60Z",
        "1990-12-31T15:59:60-08:00",
        "1991-01-01T00:59:60+01:00",
    ] {
        let checked: SourceTimestampValue = native.parse().unwrap();
        assert_eq!(checked.as_str(), native);
        let wire = json!(native);
        assert_eq!(serde_json::to_value(&checked).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<SourceTimestampValue>(wire).unwrap(),
            checked
        );
    }
    for native in [
        "2024",
        "2024-05-03",
        "2024-05-03T10:00:00",
        "2023-02-29T10:00:00Z",
        "2024-04-31T10:00:00Z",
        "2024-05-03T24:00:00Z",
        "2024-05-03T10:60:00Z",
        "2024-05-03T10:00:61Z",
        "2024-05-03T10:00:60Z",
        "2024-05-03T10:00:00.Z",
        "2024-05-03T10:00:00+24:00",
        "2024-05-03T10:00:00+02:60",
        "2024-05-03T10:00:00+0200",
        "2024-05-03T10:00:00Z\n",
        "2024-05-03T10:00:00.1.2Z",
        "2024-05-03T10:00:00＋02:00",
        "0000-01-01T00:00:00Z",
    ] {
        assert!(native.parse::<SourceTimestampValue>().is_err(), "{native}");
        assert!(
            serde_json::from_value::<SourceTimestampValue>(json!(native)).is_err(),
            "{native}"
        );
    }
}
#[test]
fn every_section_state_round_trips_without_conflating_data_and_failure() {
    #[cfg(feature = "schema")]
    {
        let schema = serde_json::to_value(schemars::schema_for!(SourceRecord)).unwrap();
        let validator = jsonschema::draft202012::new(&schema).unwrap();
        assert!(validator.is_valid(&json!({"namespace":"unknown","id":"native:0001"})));
        assert!(!validator.is_valid(&json!({"id":"native:0001"})));
        assert!(!validator.is_valid(&json!({"namespace":null,"id":"native:0001"})));
        assert!(serde_json::from_value::<SourceRecord>(json!({"id":"native:0001"})).is_err());
    }
    let states = [
        Section::Data {
            source: Source::Civic,
            data: Text::new("answer").unwrap(),
        },
        Section::Empty {
            source: Source::Civic,
            record: Some(SourceRecord::unstated(Text::new("1").unwrap(), None)),
        },
        Section::Empty {
            source: Source::Civic,
            record: None,
        },
        Section::Unavailable {
            source: Source::Civic,
            reason: Reason::Unavailable,
        },
        Section::Skipped {
            source: Source::Civic,
            reason: Reason::NoKey,
        },
        Section::NotApplicable,
    ];
    for state in states {
        let value = serde_json::to_value(&state).unwrap();
        assert_eq!(
            serde_json::from_value::<Section<Text>>(value).unwrap(),
            state
        );
    }
    let extended =
        json!({"state":"unavailable","source":"civic","reason":"unavailable","data":"bad"});
    assert_eq!(
        serde_json::from_value::<Section<Text>>(extended).unwrap(),
        Section::Unavailable {
            source: Source::Civic,
            reason: Reason::Unavailable,
        }
    );
}

#[test]
fn constraint_numbers_refuse_non_finite_values_and_empty_sections_omit_record() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            biodata::FiniteNumber::try_from(value)
                .unwrap_err()
                .to_string(),
            "number.value.non_finite"
        );
    }
    for value in [0.0, -2.5, f64::MAX] {
        let checked = biodata::FiniteNumber::try_from(value).unwrap();
        assert_eq!(f64::from(checked), value);
        let wire = serde_json::to_string(&checked).unwrap();
        assert_eq!(
            serde_json::from_str::<biodata::FiniteNumber>(&wire).unwrap(),
            checked
        );
    }
    assert_eq!(
        serde_json::to_value(Section::<Text>::Empty {
            source: Source::Gnomad,
            record: None
        })
        .unwrap(),
        serde_json::json!({"state":"empty","source":"gnomad"})
    );
}

#[test]
fn markdown_preserves_layout_and_rejects_empty_values() -> Result<(), Box<dyn std::error::Error>> {
    let value = biodata::Markdown::new("  # Heading\n")?;
    assert_eq!(value.as_str(), "  # Heading\n");
    let json = serde_json::to_string(&value)?;
    assert_eq!(serde_json::from_str::<biodata::Markdown>(&json)?, value);
    assert!(biodata::Markdown::new(" \n").is_err());
    assert!(serde_json::from_str::<biodata::Markdown>("\" \"").is_err());
    let source = " \t# Heading\r\nbefore\u{202e}after ";
    let escaped = biodata::Markdown::new(source)?;
    assert_eq!(escaped.as_str(), " \t# Heading\r\nbefore\\u{202e}after ");
    let at_cap = format!("{}x", " ".repeat(Text::MAX_CHARS - 1));
    assert!(biodata::Markdown::new(&at_cap).is_ok());
    assert!(biodata::Markdown::new(&format!(" {at_cap}")).is_err());
    #[cfg(feature = "schema")]
    {
        let schema = serde_json::to_value(schemars::schema_for!(biodata::Markdown))?;
        let validator = jsonschema::validator_for(&schema)?;
        assert!(validator.is_valid(&json!(escaped)));
        assert!(validator.is_valid(&json!(at_cap)));
        assert!(!validator.is_valid(&json!(format!(" {at_cap}"))));
        assert!(!validator.is_valid(&json!(source)));
    }
    Ok(())
}

#[test]
fn response_identifiers_use_their_publisher_grammar() {
    let cosmic = json!({
        "myvariant_record":"chr7:g.140453136A>T", "identity":"unverified", "cosmic_id":"COSM476"
    });
    let mondo = json!({
        "disease":"source disease", "mondo_id":"MONDO:0000001", "mode_of_inheritance":"source mode",
        "classification":"source classification", "classification_date":"2025-01-01",
        "expert_panel":"source panel", "report_url":"https://example.org/report"
    });
    let ncit = json!({"name":"source name", "ncit_id":"C3224"});
    assert!(serde_json::from_value::<CosmicFragment>(cosmic.clone()).is_ok());
    assert!(serde_json::from_value::<ClinGenValidity>(mondo.clone()).is_ok());
    assert!(serde_json::from_value::<TrialDiseaseRef>(ncit.clone()).is_ok());
    for bad in ["unrecognized", "COSM0", "COSM0476"] {
        let mut value = cosmic.clone();
        value["cosmic_id"] = json!(bad);
        assert!(
            serde_json::from_value::<CosmicFragment>(value).is_err(),
            "accepted {bad}"
        );
    }
    for bad in ["unrecognized", "DOID:0000001", "MONDO:1"] {
        let mut value = mondo.clone();
        value["mondo_id"] = json!(bad);
        assert!(
            serde_json::from_value::<ClinGenValidity>(value).is_err(),
            "accepted {bad}"
        );
    }
    for bad in ["unrecognized", "MONDO:0000001", "Cbad"] {
        let mut value = ncit.clone();
        value["ncit_id"] = json!(bad);
        assert!(
            serde_json::from_value::<TrialDiseaseRef>(value).is_err(),
            "accepted {bad}"
        );
    }
}

#[test]
fn native_vocabulary_members_keep_exact_publisher_values() -> Result<(), serde_json::Error> {
    use biodata::CellLineSex;
    use biomcp_types::{CivicKind, CivicSignificance, CivicStatus};
    assert!(matches!(
        serde_json::from_value::<CellLineSex>(json!("Female"))?,
        CellLineSex::Female
    ));
    assert!(matches!(
        serde_json::from_value::<CivicKind>(json!("PREDICTIVE"))?,
        CivicKind::Predictive
    ));
    assert!(matches!(
        serde_json::from_value::<CivicStatus>(json!("ACCEPTED"))?,
        CivicStatus::Accepted
    ));
    assert!(matches!(
        serde_json::from_value::<CivicSignificance>(json!("RESISTANCE"))?,
        CivicSignificance::Resistance
    ));
    Ok(())
}

#[test]
fn normalization_source_text_retains_empty_values_and_whitespace() -> Result<(), serde_json::Error>
{
    let original = json!({"category":" infos ", "code":"", "text":"\n  native text  \n"});
    let message: biomcp_types::NormalizationMessage = serde_json::from_value(original.clone())?;
    assert_eq!(serde_json::to_value(message)?, original);
    Ok(())
}

#[test]
fn research_fetch_keeps_the_original_caller_identifier() -> Result<(), serde_json::Error> {
    let original = json!({"id":" gene BRAF ", "title":"BRAF", "text":"source Markdown\n",
        "url":"https://example.org/BRAF", "metadata":{"schema":"source.schema/1", "status":"complete"}});
    let fetch: biomcp_types::ResearchFetch<biomcp_types::ResearchEnvelope> =
        serde_json::from_value(original.clone())?;
    assert_eq!(serde_json::to_value(fetch)?, original);
    Ok(())
}

use biomcp_test_support::readers;
use biomcp_types::{Envelope, Help, ResponseBody, SchemaCatalog, Status};
use serde_json::Value;

#[test]
fn envelope_checks_body_identity_and_accepts_added_reply_fields()
-> Result<(), Box<dyn std::error::Error>> {
    let mut wire = serde_json::to_value(Envelope::<Help>::new(
        Status::Complete,
        serde_json::from_value(json!({}))?,
        Some(Help::new(vec![])),
    ))?;
    wire["future"] = json!({"anything": true});
    wire["result"]["future"] = json!(17);
    let read: Envelope<Help> = serde_json::from_value(wire.clone())?;
    let rewritten = serde_json::to_value(read)?;
    assert_eq!(rewritten["schema"], Help::SCHEMA);
    assert!(rewritten.get("future").is_none());
    assert!(serde_json::from_value::<Envelope<SchemaCatalog>>(wire.clone()).is_err());
    wire.as_object_mut().ok_or("object")?.remove("schema");
    assert!(serde_json::from_value::<Envelope<Help>>(wire.clone()).is_err());
    wire["schema"] = json!(42);
    assert!(serde_json::from_value::<Envelope<Help>>(wire).is_err());
    Ok(())
}

#[test]
fn registered_reply_ids_are_unique_and_read_their_concrete_envelope()
-> Result<(), Box<dyn std::error::Error>> {
    let registry = readers::READERS;
    let mut identities = std::collections::BTreeSet::new();
    for reply in registry {
        assert!(identities.insert(reply.0), "{}", reply.0);
    }
    let reply = registry
        .iter()
        .find(|entry| entry.0 == SchemaCatalog::SCHEMA)
        .ok_or("catalog")?;
    let bytes = serde_json::to_vec(&Envelope::<SchemaCatalog>::new(
        Status::Complete,
        biomcp_types::EmptyQuery::default(),
        Some(SchemaCatalog { schemas: vec![] }),
    ))?;
    assert_eq!((reply.1)(&bytes)?, bytes);
    let mut wire: Value = serde_json::from_slice(&bytes)?;
    wire["schema"] = json!(Help::SCHEMA);
    assert!((reply.1)(&serde_json::to_vec(&wire)?).is_err());
    Ok(())
}
#[test]
fn interaction_page_states_its_total_before_its_rows() -> Result<(), Box<dyn std::error::Error>> {
    // 0937: an agent reading only the start of a long reply must see that the rows are one page.
    let row = json!(
        {"anchor":{"id":"DDInter9001","namespace":"ddinter","name":"synthetic anchor","identity_level":"unknown"},"partner":{"id":"DDInter9002",
        "namespace":"ddinter","name":"synthetic partner","identity_level":"unknown"},"level":"native level","attribution":{"source":"ddinter",
        "record":"B-synthetic"}}
    );
    let page: biomcp_types::DrugRecords<biodata::DrugInteractionClaim> =
        serde_json::from_value(json!({"records":[row],"offset":0,"total":614,"truncated":true}))?;
    let text = serde_json::to_string(&page)?;
    let rows = text.find("\"records\"").ok_or("records")?;
    for field in ["\"offset\"", "\"total\"", "\"truncated\""] {
        assert!(
            text.find(field).ok_or(field)? < rows,
            "{field} follows the rows: {text}"
        );
    }
    Ok(())
}
// 0939: every paged drug and adverse-event reply, and the envelope, states its total before its
// rows, so an agent that reads only the start of a long reply sees that the rows are one page.
type Outcome = Result<(), Box<dyn std::error::Error>>;

/// Decode synthetic wire JSON, write it again, and require each `first` key before `rows`.
fn totals_first<T: serde::Serialize + serde::de::DeserializeOwned>(
    wire: serde_json::Value,
    first: &[&str],
    rows: &str,
) -> Outcome {
    let text = serde_json::to_string(&serde_json::from_value::<T>(wire)?)?;
    let at = |key: &str| {
        text.find(&format!("\"{key}\":"))
            .ok_or(format!("{key} missing: {text}"))
    };
    let rows = at(rows)?;
    for key in first {
        assert!(at(key)? < rows, "{key} follows the rows: {text}");
    }
    Ok(())
}
fn header(id: &str, source: &str) -> serde_json::Value {
    json!({"id":id,"source":source,"name":"synthetic drug","identity_level":"unknown"})
}

#[test]
fn drug_search_pages_state_their_total_before_their_rows() -> Outcome {
    use biomcp_types::{DrugFdaPage, DrugPage, DrugRecallPage, DrugWhoPage};
    totals_first::<DrugPage>(
        json!({
            "items":[header("CHEMBL1", "chembl")],
            "total":42,
            "application_type_matched":38,
            "application_type_not_stated":4
        }),
        &[
            "total",
            "application_type_matched",
            "application_type_not_stated",
        ],
        "items",
    )?;
    totals_first::<DrugFdaPage>(
        json!({"items":[{"id":"NDA000001","identity":header("NDA000001", "drugsfda")}],"total":42}),
        &["total"],
        "items",
    )?;
    let who = json!({"reference":"SY001","inn_dosage_form_strength":"synthetic","product_type":"synthetic",
        "therapeutic_area":"synthetic","applicant":"synthetic","dosage_form":"synthetic","basis_of_listing":"synthetic",
        "date_of_prequalification":""});
    totals_first::<DrugWhoPage>(json!({"items":[who],"total":42}), &["total"], "items")?;
    totals_first::<DrugRecallPage>(
        json!({"count_unit":"recall-records","items":[{"recall_number":"D-0001-2024"}],"total":42}),
        &["total"],
        "items",
    )
}
#[test]
fn drug_civic_and_section_pages_state_their_total_before_their_rows() -> Outcome {
    let claim = json!({"claim":{"record":{"namespace":"unknown","id":"EID1"},"kind":"PREDICTIVE","status":"ACCEPTED"},
        "therapies":[header("5", "civic")]});
    totals_first::<biomcp_types::DrugCivicPage>(
        json!({"records":[claim],"page":{"returned":1,"total":169}}),
        &["page"],
        "records",
    )?;
    totals_first::<biomcp_types::DrugSectionReply<serde_json::Value>>(
        json!({"status":"complete","result":{"records":[{"synthetic":1}]},"page":{"offset":0,"returned":1,"total":614}}),
        &["page"],
        "result",
    )
}
#[test]
fn adverse_event_pages_state_their_total_before_their_rows() -> Outcome {
    use biomcp_types::{AdverseEventIdentifierRecords, AdverseEventPage, AdverseEventRecords};
    totals_first::<AdverseEventRecords<serde_json::Value>>(
        json!({"records":[{"index":18}],"offset":18,"total":19}),
        &["offset", "total"],
        "records",
    )?;
    totals_first::<AdverseEventIdentifierRecords>(
        json!({"drug_index":0,"records":["synthetic"],"offset":0,"total":3}),
        &["offset", "total"],
        "records",
    )?;
    // A search's total lives in the envelope's page, which now precedes the result.
    totals_first::<Envelope<AdverseEventPage>>(
        json!({"schema":AdverseEventPage::SCHEMA,"status":"complete","query":{"text":"synthetic"},
        "result":{"source_query":"synthetic","items":[{"id":"1","source":"faers","version":"1"}],"unit":"reports"},
        "page":{"offset":0,"returned":1,"total":105020}}),
        &["page"],
        "result",
    )
}

// 0942: the inner pages 0939 left; the key-order check lives beside this file.
#[path = "response/inner_totals.rs"]
mod inner_totals;
use inner_totals::{declared_first, page, pathway_header, pathway_page};
#[test]
fn variant_pages_state_their_page_before_their_records() -> Outcome {
    use biomcp_types::{VariantHotspots, VariantOncokb};
    declared_first::<VariantHotspots>(json!({"page":page()}), &["total", "page"], "records")?;
    declared_first::<VariantOncokb>(
        // Its flattened knowledge-base fields make it a map, which omits an empty row list.
        json!({"hgvsg":"7:g.140453136A>T","build":"GRCh37","tumor_type":"Melanoma","page":page(),
            "records":[{"kind":"text","field":"synthetic","offset":0,"total":9,"text":"synthetic"}]}),
        &["total", "page"],
        "records",
    )?;
    declared_first::<biomcp_types::AlphaGenomeScorerPage>(
        json!({"request_ordinal":0,"requested_scorer":"gene-mask-lfc-rna-seq","data_type":"DATA_TYPE_FLOAT32",
        "shape":[1,1,1],"page":page()}),
        &["page"],
        "rows",
    )
}
#[test]
fn study_pages_state_their_page_before_their_items() -> Outcome {
    use biomcp_types::{StudyFiles, StudyPage, StudyProfiles, StudySampleLists, StudySamples};
    let study = "brca_tcga_pan_can_atlas_2018";
    let snapshot = json!({"revision":"synthetic","acquired":1793059200});
    declared_first::<StudyPage>(
        json!({"page":page(),"snapshot":snapshot}),
        &["page"],
        "items",
    )?;
    let scope = json!({"study_id":study,"page":page()});
    declared_first::<StudyProfiles>(scope.clone(), &["page"], "items")?;
    declared_first::<StudySampleLists>(scope.clone(), &["page"], "items")?;
    declared_first::<StudyFiles>(scope.clone(), &["page"], "items")?;
    declared_first::<StudySamples>(scope, &["page"], "items")
}
#[test]
fn gwas_pages_state_their_page_before_their_items() -> Outcome {
    declared_first::<biomcp_types::GwasPage>(
        json!({"page":page(),"qualifying_total":3}),
        &["page", "qualifying_total"],
        "items",
    )
}
#[test]
fn shared_and_pathway_pages_state_their_totals_before_their_items() -> Outcome {
    use biomcp_types::{DiagnosticGenes, PathwayEvents, PathwayGenes, PathwayPage};
    declared_first::<PathwayEvents>(
        json!({"header":pathway_header(),"page":pathway_page()}),
        &["page"],
        "items",
    )?;
    declared_first::<PathwayPage>(json!({"page":pathway_page()}), &["page"], "items")?;
    declared_first::<PathwayGenes>(
        json!({"header":pathway_header(),"page":pathway_page(),"reference_occurrences":0,"physical_entities":0}),
        &["page", "reference_occurrences", "physical_entities"],
        "items",
    )?;
    declared_first::<DiagnosticGenes>(
        json!({"test_id":"GTR000006692.3","distinct_id_total":2}),
        &["count_unit", "distinct_id_total"],
        "items",
    )
}
#[test]
fn other_bounded_collections_state_their_totals_before_their_rows() -> Outcome {
    use biomcp_types::{Capped, GenePage, TrialRecords, TrialRemainingOutcomes, TrialResultsPage};
    use biomcp_types::{ProteinComplexes, ProteinDomains};
    declared_first::<Capped<serde_json::Value>>(json!({"total":0}), &["total"], "items")?;
    declared_first::<TrialRecords<serde_json::Value>>(
        json!({"offset":0,"total":0,"page":{"offset":0,"returned":0,"total":0}}),
        &["offset", "total", "page"],
        "items",
    )?;
    declared_first::<TrialResultsPage>(
        json!({"offset":0,"total":0,"page":{"offset":0,"returned":0,"total":0}}),
        &["offset", "total", "page", "remaining_outcomes"],
        "items",
    )?;
    declared_first::<TrialRemainingOutcomes>(
        json!({"total":0,"not_listed":0}),
        &["total", "not_listed"],
        "items",
    )?;
    declared_first::<GenePage>(json!({"regions_total":60}), &["regions_total"], "regions")?;
    declared_first::<ProteinDomains>(
        json!({"total":0,"native_total":0}),
        &["total", "native_total"],
        "items",
    )?;
    declared_first::<ProteinComplexes>(
        json!({"total":0,"native_total":0}),
        &["total", "native_total"],
        "items",
    )
}
// 0955: the four 0942 left because moving them reorders their schema `required` lists.
#[test]
fn last_four_pages_state_their_totals_before_their_rows() -> Outcome {
    use biomcp_types::{CellLineChembl, CellLineIdentityPage, CellLineNames, CellLineVariants};
    use biomcp_types::{CellLineXrefs, GwasStudyPage, ProteinSectionPage, StudyMutations};
    declared_first::<GwasStudyPage>(json!({"items":[],"page":page()}), &["page"], "items")?;
    declared_first::<StudyMutations>(
        json!({"study_id":"brca_tcga_pan_can_atlas_2018","molecular_profile_id":"brca_tcga_pan_can_atlas_2018_mutations",
        "entrez_gene_id":"1956","items":[],"page":page()}),
        &["page"],
        "items",
    )?;
    declared_first::<ProteinSectionPage<serde_json::Value>>(
        json!({"items":[],"total":0}),
        &["total"],
        "items",
    )?;
    let capped = json!({"total":0});
    let section = json!({"accession":"CVCL_0004","items":capped,"offset":0});
    declared_first::<CellLineNames>(section.clone(), &["offset"], "items")?;
    declared_first::<CellLineXrefs>(section.clone(), &["offset"], "items")?;
    declared_first::<CellLineVariants>(section.clone(), &["offset"], "items")?;
    declared_first::<CellLineChembl>(section, &["offset"], "items")?;
    let identity = json!({"accession":"CVCL_0004","species":capped,"diseases":capped,"warnings":capped,"offset":0});
    declared_first::<CellLineIdentityPage>(identity, &["offset"], "species")
}
