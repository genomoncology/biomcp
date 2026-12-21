//! Synthetic EMA Annex I SmPC parsing and selector classification checks.
use super::{Selector, parse_selector, parse_smpc};

const SAMPLE_MULTI_SMPC: &str = "\
ANNEX I
SUMMARY OF PRODUCT CHARACTERISTICS
1.
NAME OF THE MEDICINAL PRODUCT
DARZALEX 20 mg/mL concentrate for solution for infusion
4.
CLINICAL PARTICULARS
4.1
Therapeutic indications
IV indication text.
4.4
Special warnings and precautions for use
IV warnings text.
6.
PHARMACEUTICAL PARTICULARS
6.6
Special precautions for disposal and other handling
7. Calculate the dose (mg) and total volume (mL).
7.
MARKETING AUTHORISATION HOLDER
Janssen-Cilag International NV
10.
DATE OF REVISION OF THE TEXT
1.
NAME OF THE MEDICINAL PRODUCT
DARZALEX 1800 mg solution for injection
4.
CLINICAL PARTICULARS
4.1
Therapeutic indications
SC indication text.
5.
PHARMACOLOGICAL PROPERTIES
5.1
Pharmacodynamic properties
Study MMY3019 (CEPHEUS) MRD-negativity 60.9%.
ANNEX II
A. MANUFACTURER
ANNEX III
1.
NAME OF THE MEDICINAL PRODUCT
Should not appear in Annex I.";

#[test]
fn parses_multi_smpc_and_ignores_annex_iii_and_numbered_steps() {
    let parsed = parse_smpc(SAMPLE_MULTI_SMPC);
    let s41 = parsed.get("4.1").expect("expected 4.1");
    assert_eq!(s41.parts.len(), 2, "expected both IV and SC parts for 4.1");
    assert!(
        s41.parts[0].contains("IV indication text"),
        "expected IV part text"
    );
    assert!(
        s41.parts[1].contains("DARZALEX 1800 mg solution for injection")
            && s41.parts[1].contains("SC indication text"),
        "expected SC part labelled with product name"
    );
    let s51 = parsed
        .get("pharmacodynamic_properties")
        .expect("expected 5.1 by snake_case name");
    assert!(
        s51.parts[0].contains("MMY3019"),
        "expected CEPHEUS/MMY3019 in 5.1"
    );
    let s66 = parsed.get("6.6").expect("expected 6.6");
    assert!(
        s66.parts[0].contains("7. Calculate the dose"),
        "numbered step inside 6.6 must stay inside 6.6"
    );
    let s7 = parsed.get("7").expect("expected 7");
    assert!(
        s7.parts[0].contains("Janssen-Cilag"),
        "section 7 must match MARKETING AUTHORISATION HOLDER"
    );
    let s1 = parsed.get("1").expect("expected 1");
    assert!(
        !s1.parts.iter().any(|p| p.contains("Should not appear")),
        "Annex III must not bleed into Annex I"
    );
    assert!(
        parsed.get("4.10").is_none(),
        "missing section must return None"
    );
    let searchable: Vec<&str> = parsed
        .searchable_sections()
        .into_iter()
        .map(|s| s.number)
        .collect();
    assert!(
        !searchable.contains(&"4") && searchable.contains(&"4.4"),
        "all-section search should target leaf 4.4 instead of parent container 4"
    );
}

#[test]
fn cited_sections_and_annexes_do_not_start_or_end_text() {
    let parsed = parse_smpc(
        "ANNEX I\nSUMMARY OF PRODUCT CHARACTERISTICS\n\
         1.\nNAME OF THE MEDICINAL PRODUCT\nExample 10 mg tablets\n\
         4.1\nTherapeutic indications\n\
         For adults (see section 5.1 Pharmacodynamic properties and Annex II for conditions).\n\
         4.4\nSpecial warnings and precautions for use\nWarnings text.\n\
         5.1\nPharmacodynamic properties\nTrial text.\nANNEX II\nNot Annex I.",
    );
    let text = |number: &str| {
        parsed
            .get(number)
            .map(|section| section.parts.concat())
            .unwrap_or_default()
    };
    assert!(
        text("4.1").ends_with("Annex II for conditions)."),
        "a cited section or annex must stay inside 4.1"
    );
    assert_eq!(text("4.4"), "Warnings text.", "4.4 must not be skipped");
    assert_eq!(text("5.1"), "Trial text.", "5.1 starts at its own heading");
}

#[test]
fn classifies_opinion_refusal_and_smpc_selectors() {
    assert_eq!(
        parse_selector("summary_of_opinion"),
        Selector::Opinion,
        "summary_of_opinion selector"
    );
    assert_eq!(
        parse_selector("opinion"),
        Selector::Opinion,
        "opinion selector"
    );
    assert_eq!(
        parse_selector("refusal_summary"),
        Selector::Refusal,
        "refusal_summary selector"
    );
    assert_eq!(
        parse_selector("4.4"),
        Selector::Smpc("4.4"),
        "SmPC section number selector"
    );
}
