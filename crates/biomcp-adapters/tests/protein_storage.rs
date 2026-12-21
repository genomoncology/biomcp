//! Public adapter storage contracts keep previously saved source facts readable.
use biomcp_adapters::complex_portal::Complex;
use serde_json::json;

#[test]
fn complex_without_a_saved_problem_list_preserves_its_identity()
-> Result<(), Box<dyn std::error::Error>> {
    let legacy = json!({"header":{"id":"CPX-715","taxon":9606,"participant_total":0,
        "matched_participant":"P38398","url":"https://www.ebi.ac.uk/complexportal/complex/CPX-715"},"members":[]});
    let saved: Complex = serde_json::from_value(legacy.clone())?;
    assert_eq!(saved.header.id.as_str(), "CPX-715");
    assert!(saved.problems.is_none());
    let mut encoded = serde_json::to_value(saved)?;
    assert_eq!(
        encoded
            .as_object_mut()
            .ok_or("complex snapshot object")?
            .remove("refusals"),
        Some(json!(false))
    );
    assert_eq!(encoded, legacy);
    Ok(())
}

#[test]
fn uniprot_entry_audit_keeps_an_unreadable_date() -> Result<(), Box<dyn std::error::Error>> {
    use biomcp_adapters::uniprot::{self, Lookup};
    use biomcp_fetch::{Fetch, FetchConfig, Mode};
    use biomcp_test_support::{recordings, wait::machine_wait};
    use std::{path::Path, time::Duration};

    let scratch = tempfile::tempdir()?;
    let dir = scratch.path().join("recordings");
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies/protein/synthetic");
    recordings::copy_capture(&fixtures, &dir, |source, record| {
        if source == "uniprot"
            && record["url"]
                .as_str()
                .is_some_and(|url| url.ends_with("/P00533.json"))
        {
            record["exchanges"][0]["body"]["value"]["entryAudit"]["firstPublicDate"] =
                json!("  release pending  ");
        }
    })?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir },
        cache: Some(scratch.path().join("cache.sqlite")),
        ..Default::default()
    })?;
    let leg = fetch.leg(
        &uniprot::SPEC,
        fetch.deadline(machine_wait(Duration::from_secs(20))),
    );
    let Lookup::Card(mapped) = uniprot::lookup(&leg, &"P00533".parse()?)? else {
        return Err("synthetic UniProt entry must be a card".into());
    };
    let card = mapped.value.ok_or("missing synthetic UniProt entry")?;
    assert_eq!(
        serde_json::to_value(card.audit)?["first_public"],
        json!({"kind":"source_text","value":"  release pending  "})
    );
    assert!(
        mapped
            .problems
            .iter()
            .all(|problem| problem.field.as_ref() != "entryAudit.firstPublicDate")
    );
    Ok(())
}
