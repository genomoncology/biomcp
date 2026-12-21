//! The short name rule's branches (1465, 1473, 1476). Inside test: each branch needs a drug record
//! stating such a name, and recording one per branch costs more than the rule; the saved case
//! `article/search/abbreviation-name` proves the rule from the command.
use super::abbreviations::{Corpus, OPENFDA, PUBMED, left_out as judged};
use std::collections::BTreeSet;

/// The rule as article searches apply it.
fn left_out(name: &str, stated: &BTreeSet<String>) -> Option<&'static str> {
    judged(name, stated, Corpus::Pubmed)
}

fn stated(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn an_unmeasured_short_name_is_left_out_without_being_called_an_abbreviation() {
    let bisoprolol = stated(&["bisoprolol fumarate and hydrochlorothiazide", "ziac"]);
    for name in ["ZIAC", "Ziac", "ziac"] {
        assert_eq!(
            left_out(name, &bisoprolol),
            Some("unmeasured short name"),
            "{name}"
        );
    }
}

#[test]
fn a_row_measured_against_another_drug_does_not_decide() {
    // "MTX" was measured against methotrexate; a record that never states methotrexate gets no
    // share from that row, so the name is unmeasured for it.
    let other = stated(&["abacavir", "mtx"]);
    assert_eq!(left_out("MTX", &other), Some("unmeasured short name"));
    // "DPA" was measured against valproic acid; penicillamine's record gets no keep from it.
    let penicillamine = stated(&["penicillamine", "dpa"]);
    assert_eq!(
        left_out("DPA", &penicillamine),
        Some("unmeasured short name")
    );
}

#[test]
fn a_row_decides_every_spelling_of_its_letters() {
    let lomustine = stated(&["lomustine", "ccnu"]);
    assert_eq!(
        left_out("Ccnu", &lomustine),
        Some("short name mostly of other things"),
        "ChEMBL's Ccnu is PubMed's CCNU"
    );
    assert_eq!(left_out("mtx", &stated(&["methotrexate"])), None);
    assert_eq!(
        left_out("NaCl", &stated(&["sodium chloride", "nacl"])),
        Some("short name mostly of other things"),
        "the NACl row decides NaCl"
    );
}

#[test]
fn short_brands_are_measured_like_abbreviations() {
    let carisoprodol = stated(&["carisoprodol", "soma"]);
    assert_eq!(
        left_out("Soma", &carisoprodol),
        Some("short name mostly of other things"),
        "90 of 18,579 articles holding Soma name carisoprodol"
    );
    assert_eq!(
        left_out("Onfi", &stated(&["clobazam", "onfi"])),
        None,
        "14 of 15 articles holding Onfi name clobazam"
    );
    assert_eq!(
        left_out("dFdC", &stated(&["gemcitabine", "dfdc"])),
        None,
        "272 of 315 articles holding dFdC name gemcitabine"
    );
}

#[test]
fn longer_names_and_names_with_other_marks_are_not_short_names() {
    let any = stated(&["atorvastatin", "tahor"]);
    for name in ["TAHOR", "T-DXd", "5-FU", "A", "Hc #1"] {
        assert_eq!(left_out(name, &any), None, "{name}");
    }
}

#[test]
fn a_formula_is_judged_in_openfda_where_it_is_sent_there() {
    let potassium = stated(&["potassium chloride", "kcl", "klor-con"]);
    assert_eq!(
        judged("KCl", &potassium, Corpus::Openfda),
        None,
        "all 16 recalls holding KCl are potassium chloride products"
    );
    assert_eq!(
        judged("KCl", &potassium, Corpus::Pubmed),
        Some("short name mostly of other things"),
        "8,145 of 54,179 PubMed articles holding KCl name potassium chloride"
    );
    let sodium = stated(&["sodium chloride", "nacl"]);
    assert_eq!(judged("NACL", &sodium, Corpus::Openfda), None);
    assert_eq!(
        judged("NaCl", &sodium, Corpus::Pubmed),
        Some("short name mostly of other things")
    );
}

#[test]
fn a_name_openfda_did_not_measure_is_judged_by_pubmed() {
    let abacavir = stated(&["abacavir", "abc"]);
    assert_eq!(
        judged("ABC", &abacavir, Corpus::Openfda),
        Some("short name mostly of other things")
    );
    let methotrexate = stated(&["methotrexate", "mtx"]);
    assert_eq!(judged("MTX", &methotrexate, Corpus::Openfda), None);
    // The KCl row was measured against potassium chloride, so it does not keep KCl elsewhere.
    let other = stated(&["potassium citrate", "kcl"]);
    assert_eq!(
        judged("KCl", &other, Corpus::Openfda),
        Some("unmeasured short name")
    );
}

#[test]
fn every_row_is_a_short_name_the_rule_reads() {
    let mut seen = BTreeSet::new();
    let tables = [("PubMed", PUBMED), ("openFDA", OPENFDA)];
    for (table, row) in tables
        .into_iter()
        .flat_map(|(table, rows)| rows.iter().map(move |row| (table, row)))
    {
        let name = row.name;
        assert!(
            (2..=4).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphabetic()),
            "{name} is a row the rule never reads"
        );
        assert!(
            seen.insert((table, name.to_ascii_lowercase(), row.drug)),
            "{name} twice in {table}"
        );
        assert!(
            row.both <= row.alone,
            "{name}: more with the drug than alone"
        );
        assert_eq!(
            row.drug,
            row.drug.to_lowercase(),
            "{name}: drug not lowercase"
        );
    }
}
