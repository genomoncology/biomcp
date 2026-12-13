//! Public registry adapter boundaries preserve source content and distinguish refused records.
use biomcp_adapters::{Refusal, ctgov};
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use biomcp_test_support::recordings;
use biomcp_test_support::wait::machine_wait;
use serde_json::{Value, json};
use std::{path::Path, time::Duration};
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn replay(capture: &str, body: Value) -> Check<(tempfile::TempDir, Fetch)> {
    let root = tempfile::tempdir()?;
    let target = root.path().join("recordings");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(capture);
    let mut changed = false;
    recordings::copy_capture(&source, &target, |source, record| {
        if source == "ctgov"
            && record
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| url.contains("/studies"))
            && let Some(value) = record.pointer_mut("/exchanges/0/body/value")
        {
            *value = body.clone();
            changed = true;
            recordings::cache_acquisition(record, 42);
        }
    })?;
    assert!(changed, "native registry recording missing");
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: target },
        cache: Some(root.path().join("cache.sqlite")),
        ..Default::default()
    })?;
    Ok((root, fetch))
}

fn protocol() -> Value {
    json!({"identificationModule":{"nctId":"NCT04303780","briefTitle":"Retained trial"}})
}

fn detail(body: Value) -> Check<ctgov::detail::Detail> {
    let (_root, fetch) = replay("trial/get/NCT04303780", body)?;
    let leg = fetch.leg(
        &ctgov::SPEC,
        fetch.deadline(machine_wait(Duration::from_secs(20))),
    );
    Ok(ctgov::detail::get(&leg, "NCT04303780".parse()?)?.0)
}

#[test]
fn detail_records_distinguish_optional_containers_and_properties() -> Check {
    for (fields, expected) in [
        (
            json!({"referencesModule":{"references":[false]}}),
            Refusal::Refused,
        ),
        (
            json!({"referencesModule":{"references":false}}),
            Refusal::None,
        ),
        (
            json!({"referencesModule":{"references":[{"citation":false}]}}),
            Refusal::None,
        ),
        (
            json!({"contactsLocationsModule":{"locations":[{"contacts":[false]}]}}),
            Refusal::Refused,
        ),
        (
            json!({"contactsLocationsModule":{"locations":[{"contacts":false}]}}),
            Refusal::None,
        ),
    ] {
        let mut protocol = protocol();
        protocol
            .as_object_mut()
            .ok_or("protocol object")?
            .extend(fields.as_object().ok_or("field object")?.clone());
        let mapped = detail(json!({"protocolSection":protocol}))?;
        assert_eq!(
            mapped.refusals, expected,
            "registry detail lost actual child refusal"
        );
        assert_eq!(mapped.document_refusals, Refusal::None);
        assert_eq!(mapped.card.id.to_string(), "nct:NCT04303780");
    }
    Ok(())
}

#[test]
fn document_records_keep_blank_labels_as_non_refusals() -> Check {
    for (docs, expected, count) in [
        (
            json!([{"filename":"Prot_001.pdf","label":" "}]),
            Refusal::None,
            1,
        ),
        (
            json!([{"filename":"Prot_001.pdf","label":false}]),
            Refusal::None,
            1,
        ),
        (json!(false), Refusal::None, 0),
        (json!([false]), Refusal::Refused, 0),
        (json!([{"label":"Retained label"}]), Refusal::Refused, 0),
        (json!([{"filename":"../Prot_001.pdf"}]), Refusal::Refused, 0),
    ] {
        let mapped = detail(json!({
            "protocolSection":protocol(),
            "documentSection":{"largeDocumentModule":{"largeDocs":docs}}
        }))?;
        assert_eq!(
            mapped.document_refusals, expected,
            "registry manifest lost actual refusal"
        );
        assert_eq!(mapped.refusals, expected);
        assert_eq!(mapped.documents.len(), count);
        if let Some(document) = mapped.documents.first() {
            assert!(document.label.is_none());
        }
    }
    Ok(())
}

#[test]
fn snapshot_facts_round_trip_and_legacy_fields_default_to_none() -> Check {
    let mapped = detail(json!({
        "protocolSection":protocol(),
        "documentSection":{"largeDocumentModule":{"largeDocs":[false]}}
    }))?;
    let mut saved = serde_json::to_value(&mapped)?;
    let restored: ctgov::detail::Detail = serde_json::from_value(saved.clone())?;
    assert_eq!(restored.refusals, Refusal::Refused);
    assert_eq!(restored.document_refusals, Refusal::Refused);
    let fields = saved.as_object_mut().ok_or("detail snapshot object")?;
    assert_eq!(fields.remove("refusals"), Some(json!(true)));
    assert_eq!(fields.remove("document_refusals"), Some(json!(true)));
    let legacy: ctgov::detail::Detail = serde_json::from_value(saved.clone())?;
    assert_eq!(legacy.refusals, Refusal::None);
    assert_eq!(legacy.document_refusals, Refusal::None);
    let mut encoded = serde_json::to_value(legacy)?;
    let fields = encoded.as_object_mut().ok_or("encoded snapshot object")?;
    fields.remove("refusals");
    fields.remove("document_refusals");
    assert_eq!(encoded, saved, "legacy snapshot payload changed");
    Ok(())
}

#[test]
fn search_refusals_preserve_native_continuation_and_retained_studies() -> Check {
    let query = serde_json::from_value(json!({"condition":["melanoma"],"limit":1}))?;
    let params = ctgov::parameters(&query, None);
    for (row, expected, count) in [
        (json!(false), Refusal::Refused, 0),
        (json!({"protocolSection":protocol()}), Refusal::None, 1),
        (
            json!({"protocolSection":{
                "identificationModule":{"nctId":"NCT04303780","briefTitle":false},
                "armsInterventionsModule":{"interventions":false}
            }}),
            Refusal::None,
            1,
        ),
        (
            json!({"protocolSection":{
                "identificationModule":{"nctId":"NCT04303780"},
                "armsInterventionsModule":{"interventions":[false]}
            }}),
            Refusal::Refused,
            1,
        ),
    ] {
        let (_root, fetch) = replay(
            "trial/wider-full",
            json!({
                "totalCount":1,"studies":[row],"nextPageToken":"native-cursor"
            }),
        )?;
        let leg = fetch.leg(
            &ctgov::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let page = ctgov::search(&leg, &params, &[], &[])?;
        assert_eq!(
            page.refusals, expected,
            "registry search lost actual refusal"
        );
        assert_eq!(page.items.len(), count);
        assert_eq!(
            page.next.as_ref().map(biodata::Text::as_str),
            Some("native-cursor")
        );
        assert_eq!(page.total, Some(1));
    }
    Ok(())
}

#[test]
fn partial_lines_use_their_actual_source_heading() {
    let text = concat!(
        "Inclusion Criteria:\nExclusion Criteria are mentioned\n",
        "* Item mentions Exclusion Criteria: here\nExclusion Criteria: continued item"
    );
    let first = "Inclusion Criteria:\nExclusion Criteria";
    let page = ctgov::criteria::split(text, 0, first).expect("split");
    assert!(page.exclusion.is_none());
    let suffix = "Exclusion Criteria: here\n";
    let suffix_start = text.find(suffix).expect("suffix in fixture");
    let page = ctgov::criteria::split(text, suffix_start, suffix).expect("split");
    assert_eq!(
        page.inclusion.as_deref(),
        Some([Box::from("Exclusion Criteria: here")].as_slice())
    );
    assert!(page.exclusion.is_none());
    let heading_end = text.len() - "continued item".len();
    let page = ctgov::criteria::split(text, heading_end, "continued item").expect("split");
    assert_eq!(
        page.exclusion.as_deref(),
        Some([Box::from("continued item")].as_slice())
    );
}

mod publisher_dates {
    //! Publisher date text survives conversion at each source boundary.
    use biomcp_adapters::{cellosaurus, ctgov, fda_drug_recall};
    use serde_json::{Value, json};

    type Check = Result<(), Box<dyn std::error::Error>>;

    fn unreadable(value: &str) -> Value {
        json!({"kind":"source_text","value":value})
    }

    #[test]
    fn cellosaurus_keeps_unreadable_release_date() -> Check {
        let reply =
            br#"{"Cellosaurus":{"header":{"release":{"version":"1","updated":"  pending  "}}}}"#;
        let release = cellosaurus::to_release(reply)?;
        assert_eq!(
            serde_json::to_value(release)?["updated"],
            unreadable("  pending  ")
        );
        Ok(())
    }

    #[test]
    fn ctgov_keeps_unreadable_start_date_and_its_qualifier() -> Check {
        let reply = br#"{"protocolSection":{
        "identificationModule":{"nctId":"NCT04303780"},
        "statusModule":{"startDateStruct":{"date":"2025-02-31","type":"ESTIMATED"}}
    }}"#;
        let protocol = ctgov::detail::to_trial(reply)?;
        assert_eq!(
            serde_json::to_value(protocol)?["start"],
            json!({"date":unreadable("2025-02-31"),"kind":"ESTIMATED"})
        );
        Ok(())
    }

    #[test]
    fn fda_drug_recall_keeps_native_date_text() -> Check {
        let reply = br#"{"meta":{"results":{"skip":0,"limit":1,"total":1}},"results":[{
        "recall_number":"D-0123-2026","recall_initiation_date":"20260231","report_date":"20260301"
    }]}"#;
        let rows = fda_drug_recall::to_recalls(reply)?;
        assert_eq!(rows.len(), 1);
        let row = serde_json::to_value(&rows[0])?;
        assert_eq!(row["header"]["initiated"], unreadable("20260231"));
        assert_eq!(row["header"]["reported"], "2026-03-01");
        Ok(())
    }

    #[test]
    fn pubmed_keeps_the_medline_period_and_the_readable_electronic_date() -> Check {
        let reply = br#"<PubmedArticleSet><PubmedArticle><MedlineCitation><PMID>123</PMID>
        <Article><ArticleTitle>Synthetic article</ArticleTitle>
          <Journal><JournalIssue><PubDate><MedlineDate>  publication pending  </MedlineDate></PubDate></JournalIssue></Journal>
          <ArticleDate DateType="Electronic"><Year>2026</Year><Month>5</Month></ArticleDate>
        </Article></MedlineCitation></PubmedArticle></PubmedArticleSet>"#;
        let articles = biomcp_adapters::pubmed::to_articles(reply)?;
        let article = serde_json::to_value(articles.first().ok_or("missing synthetic article")?)?;
        assert_eq!(article["date"], unreadable("  publication pending  "));
        assert_eq!(article["electronic_date"], "2026-05");
        Ok(())
    }

    #[test]
    fn nci_keeps_completion_date_with_its_native_qualifier() -> Check {
        let reply = br#"{"nci_id":"NCI-2026-00001","nct_id":"NCT04303780",
        "completion_date":"pending","completion_date_type_code":"ANTICIPATED"}"#;
        let protocol = biomcp_adapters::nci::to_trial(reply)?;
        let row = serde_json::to_value(protocol)?;
        assert_eq!(row["completion"]["date"], unreadable("pending"));
        assert_eq!(row["completion"]["unlisted_kind"], "ANTICIPATED");
        Ok(())
    }

    #[test]
    fn openfda_keeps_unreadable_label_effective_date() -> Check {
        let reply = br#"{"meta":{"results":{"skip":0,"limit":1,"total":1}},"results":[{
        "id":"22222222-2222-4222-8222-222222222222","set_id":"11111111-1111-4111-8111-111111111111",
        "effective_time":"20260231","openfda":{"brand_name":["Synthetic label"]}
    }]}"#;
        let rows = biomcp_adapters::openfda_label::to_drugs(reply)?;
        let row = serde_json::to_value(rows.first().ok_or("missing synthetic label")?)?;
        assert_eq!(row["identity"]["effective_date"], unreadable("20260231"));
        Ok(())
    }

    #[test]
    fn clinvar_keeps_an_unreadable_evaluation_date() -> Check {
        let archive = br#"<ClinVarResult-Set><VariationArchive VariationID="1" Accession="VCV000000001" Version="1">
      <ClassifiedRecord><Classifications><GermlineClassification DateLastEvaluated="pending">
        <Description>Benign</Description>
      </GermlineClassification></Classifications></ClassifiedRecord>
    </VariationArchive></ClinVarResult-Set>"#;
        let rows = biomcp_adapters::clinvar::to_assertions(archive)?;
        let row = serde_json::to_value(rows.first().ok_or("missing synthetic assertion")?)?;
        assert_eq!(
            row["statement"]["attribution"]["evaluated"],
            unreadable("pending")
        );
        Ok(())
    }

    #[test]
    fn ema_keeps_unreadable_authorisation_date_with_its_role() -> Check {
        let reply = br#"{"meta":{"total_records":1,"timestamp":"2026-01-01"},
            "data":[{"ema_product_number":"EMEA/H/C/000406","marketing_authorisation_date":"pending publication"}]}"#;
        let records = biomcp_adapters::ema::to_authorizations(reply)?;
        let (_, event, _) = records.first().ok_or("missing synthetic medicine")?;
        let events = serde_json::to_value(event)?;
        assert_eq!(
            events["dates"],
            json!([{
                "role":"marketing_authorisation_date",
                "date":unreadable("pending publication")
            }])
        );
        Ok(())
    }
}
