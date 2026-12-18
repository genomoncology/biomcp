use super::{Check, Refusal, replay::replay};
use biomcp_adapters::{cpic, faers, fda_pma, interpro, monarch};
use biomcp_test_support::wait::machine_wait;
use biomcp_types::{DiagnosticSearch, ProblemCode, Source, SourceNotice};
use serde_json::{Value, json};
use std::time::Duration;

#[test]
fn cpic_record_identity_refusal_preserves_native_consumption() -> Check {
    for (row, expected, accepted) in [
        (
            json!({"pairid":1,"genesymbol":"DPYD","drugname":false}),
            Refusal::None,
            1,
        ),
        (
            json!({"pairid":false,"genesymbol":"DPYD"}),
            Refusal::Refused,
            0,
        ),
        (json!({"pairid":1,"genesymbol":"TPMT"}), Refusal::Refused, 0),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("pgx/cpic-synthetic", |source, record| {
            if source == "cpic"
                && record
                    .get("url")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.contains("pair_view") && s.contains("limit=5"))
                && let Some(body) = record.pointer_mut("/exchanges/0/body/value")
            {
                *body = json!([row]);
                changed = true;
            }
        })?;
        assert!(changed, "CPIC native page fixture missing");
        let query = serde_json::from_value(json!({"gene":"DPYD","source":"cpic"}))?;
        let leg = fetch.leg(
            &cpic::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let page = cpic::search(&leg, &typed(query))?;
        assert_eq!(page.refusals, expected, "CPIC lost actual identity refusal");
        assert_eq!(page.items.len(), accepted);
        assert_eq!(page.consumed, 1);
        assert_eq!(page.total, 2);
    }
    Ok(())
}

#[test]
fn interpro_fragments_distinguish_record_bounds_and_optional_containers() -> Check {
    for (fragments, expected) in [
        (json!(false), Refusal::None),
        (
            json!([{"start":1,"end":2,"dc-status":false}]),
            Refusal::None,
        ),
        (json!([false]), Refusal::Refused),
        (json!([{"start":3,"end":2}]), Refusal::Refused),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("protein/examples", |source, record| {
            if source == "interpro"
                && let Some(body) = record.pointer_mut(
                    "/exchanges/0/body/value/results/0/proteins/0/entry_protein_locations",
                )
            {
                *body = json!([{"fragments":fragments}]);
                changed = true;
            }
        })?;
        assert!(changed, "InterPro native location fixture missing");
        let leg = fetch.leg(
            &interpro::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let page = interpro::page(&leg, &"P00533".parse()?, None, 25)?;
        assert_eq!(
            page.refusals, expected,
            "InterPro lost examined fragment refusal"
        );
        assert_eq!(page.items.len(), 1);
        let encoded = serde_json::to_value(&page)?;
        let restored: interpro::Page = serde_json::from_value(encoded.clone())?;
        assert_eq!(restored.refusals, expected);
        let mut legacy = encoded;
        legacy
            .as_object_mut()
            .ok_or("stored page object")?
            .remove("refusals");
        let restored: interpro::Page = serde_json::from_value(legacy)?;
        assert_eq!(restored.refusals, Refusal::None);
    }
    Ok(())
}

#[test]
fn hierarchy_members_distinguish_identity_from_optional_labels() -> Check {
    for (rows, expected) in [
        (json!(false), Refusal::None),
        (json!([{"id":"HP:0000002","name":false}]), Refusal::None),
        (json!([{"id":false}]), Refusal::Refused),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("phenotype/synthetic", |source, record| {
            if source == "monarch"
                && record
                    .get("url")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.contains("/entity/"))
                && let Some(body) = record.pointer_mut("/exchanges/0/body/value")
                && let Some(body) = body.as_object_mut()
            {
                body.insert("node_hierarchy".into(), json!({"super_classes":rows}));
                changed = true;
            }
        })?;
        assert!(changed, "Monarch exact term fixture missing");
        let query = serde_json::from_value(json!({"id":"HP:0000001","source":"monarch"}))?;
        let leg = fetch.leg(
            &monarch::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let row = monarch::phenotype::get(&leg, &query)?;
        assert_eq!(
            row.refusals, expected,
            "hierarchy lost actual member refusal"
        );
        assert!(row.hierarchy.is_some());
    }
    Ok(())
}

#[test]
fn report_member_refusal_preserves_native_indexes_and_optional_values() -> Check {
    for (drugs, expected) in [
        (json!(false), Refusal::None),
        (json!([{"medicinalproduct":false}]), Refusal::None),
        (
            json!([false,{"medicinalproduct":"Retained"}]),
            Refusal::Refused,
        ),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("adverse-event/faers-synthetic", |source, record| {
            if source == "faers"
                && record
                    .get("url")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.contains("safetyreportid"))
                && let Some(body) =
                    record.pointer_mut("/exchanges/0/body/value/results/0/patient/drug")
            {
                *body = drugs.clone();
                changed = true;
            }
        })?;
        assert!(changed, "FAERS exact report fixture missing");
        let leg = fetch.leg(
            &faers::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let row = faers::detail::get(&leg, &"100".parse()?)?;
        assert_eq!(
            row.refusals, expected,
            "FAERS lost actual native drug refusal"
        );
        assert!(row.report.is_some());
        if expected == Refusal::Refused {
            assert_eq!(
                row.positions
                    .drugs
                    .as_ref()
                    .ok_or("missing native positions")?
                    .indexes
                    .as_ref(),
                &[1]
            );
        }
    }
    Ok(())
}

#[test]
fn pma_search_declines_non_p_number_and_bad_supplement_rows() -> Check {
    for (bad_row, expected_field, expected_record) in [
        (
            json!({"pma_number": "N18286", "supplement_number": "S042", "trade_name": "Gelfoam"}),
            "pma_number",
            "pma_number:N18286",
        ),
        (
            json!({"pma_number": "P150013", "supplement_number": "S1000", "trade_name": "Example"}),
            "supplement_number",
            "supplement_number:S1000",
        ),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("diagnostic/pma-scope", |source, record| {
            if source == "fda-pma"
                && let Some(body) = record.pointer_mut("/exchanges/0/body/value")
                && let Some(body) = body.as_object_mut()
            {
                body.insert(
                    "meta".into(),
                    json!({"last_updated": "2026-12-07", "results": {"skip": 0, "limit": 2, "total": 3}}),
                );
                body.insert(
                    "results".into(),
                    json!([
                        bad_row,
                        {"pma_number": "P000001", "supplement_number": "", "trade_name": "Example PMA device"}
                    ]),
                );
                changed = true;
            }
        })?;
        assert!(changed, "FDA PMA scope fixture missing");
        let query: DiagnosticSearch = serde_json::from_value(
            json!({"source": "fda-pma", "manufacturer": "Example", "limit": 2}),
        )?;
        let leg = fetch.leg(
            &fda_pma::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        let (page, skipped) = fda_pma::search(&leg, &query)?;
        let report = leg.finish();
        assert_eq!(skipped, 0, "declined row is not counted as HDE");
        assert_eq!(page.items.len(), 1, "valid P-number row must be kept");
        assert_eq!(page.consumed, 2, "consumed advances past declined row");
        assert_eq!(page.total, 3, "native total is preserved");
        assert_eq!(
            page.refusals,
            Refusal::Refused,
            "declined row marks refusals"
        );
        let problem = page.problems.first().ok_or("missing declined problem")?;
        assert_eq!(problem.source, Source::FdaPma, "problem source");
        assert_eq!(problem.field.as_ref(), expected_field, "problem field");
        assert_eq!(
            problem.record.as_ref().map(biodata::Text::as_str),
            Some(expected_record),
            "problem record names raw offending value"
        );
        assert_eq!(
            problem.code,
            ProblemCode::RecordDeclined,
            "problem code must be record.declined"
        );
        assert!(
            report.data_notices.iter().any(|notice| matches!(
                notice,
                SourceNotice::RequestGuidance { data_date: Some(date), .. }
                    if date.to_string() == "2026-12-07"
            )),
            "publisher date notice must stay intact on a page with a declined record"
        );
    }
    Ok(())
}

#[test]
fn pma_search_still_fails_unreadable_replies() -> Check {
    for (results, label) in [
        (
            json!([42, {"pma_number": "P000001", "supplement_number": ""}]),
            "non-object result element must fail",
        ),
        (
            json!([{"pma_number": "P000001", "supplement_number": ""}]),
            "window count mismatch must fail",
        ),
    ] {
        let mut changed = false;
        let (_root, fetch) = replay("diagnostic/pma-scope", |source, record| {
            if source == "fda-pma"
                && let Some(body) = record.pointer_mut("/exchanges/0/body/value/results")
            {
                *body = results.clone();
                changed = true;
            }
        })?;
        assert!(changed, "FDA PMA scope fixture missing");
        let query: DiagnosticSearch = serde_json::from_value(
            json!({"source": "fda-pma", "manufacturer": "Example", "limit": 2}),
        )?;
        let leg = fetch.leg(
            &fda_pma::SPEC,
            fetch.deadline(machine_wait(Duration::from_secs(20))),
        );
        assert!(fda_pma::search(&leg, &query).is_err(), "{label}");
    }
    Ok(())
}

/// A PGx search sent as typed, as the query layer's exact-term escape sends one (1426).
#[expect(
    clippy::disallowed_methods,
    reason = "An adapter test sends its search as typed (1426)"
)]
fn typed(query: biomcp_types::PgxSearch) -> biomcp_types::ResolvedSearch<biomcp_types::PgxSearch> {
    biomcp_types::ResolvedSearch::as_typed(query)
}
