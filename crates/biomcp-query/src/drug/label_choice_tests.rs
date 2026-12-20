//! The reference and application steps of the label rule on labels shaped like live ones.
use super::label_choice::{GENERIC_NAMED, NOT_REFERENCE, analyse, arrange, mark, unmark};
use crate::drug::resolve::Rank;
use biodata::{DrugId, DrugIdentityLevel, Text};
use biomcp_types::{DrugHeader, DrugSource};
use std::cmp::Reverse;

fn label(
    set: &str,
    name: &str,
    applications: &[&str],
    branded: bool,
    date: u32,
) -> (Rank, DrugHeader) {
    let text = |value: &str| Text::new(value).expect("text");
    let header = DrugHeader {
        name_resolution: None,
        matched_name: None,
        matched_sentence: None,
        currency_notice: None,
        name_status: None,
        application_type_status: None,
        identity: {
            let mut record = biodata::DrugIdentity::new(
                set.parse::<DrugId>().expect("set ID"),
                DrugSource::OpenfdaLabel.source().text(),
                DrugIdentityLevel::SplSet,
            );
            record.name = Some(text(name));
            record.application_numbers = applications.iter().map(|number| text(number)).collect();

            record
        },
    };
    let tier = if branded {
        NOT_REFERENCE
    } else {
        GENERIC_NAMED
    };
    ((1, tier, 0, Reverse(date), set.to_owned()), header)
}

fn chosen(candidates: &[(Rank, DrugHeader)]) -> Vec<String> {
    candidates
        .iter()
        .filter(|(rank, _)| rank.1 == 0)
        .map(|(_, header)| header.id.to_string())
        .collect()
}

/// Zoloft's label carries both its applications, so the authorized generic of the second is
/// no reference label of its own (live sertraline listed it as a third reference product).
#[test]
fn an_authorized_generic_of_any_branded_application_is_not_a_reference() {
    let mut labels = vec![
        label(
            "00000000-0000-0000-0000-00000000000a",
            "Zoloft",
            &["NDA019839", "NDA020990"],
            true,
            1,
        ),
        label(
            "00000000-0000-0000-0000-00000000000b",
            "Sertraline hydrochloride",
            &["NDA020990"],
            false,
            2,
        ),
        label(
            "00000000-0000-0000-0000-00000000000c",
            "sertraline HCl",
            &["NDA215133"],
            false,
            3,
        ),
    ];
    mark(
        &mut labels,
        1,
        &["NDA019839".into(), "NDA020990".into(), "NDA215133".into()],
    );
    assert_eq!(
        chosen(&labels),
        [
            "00000000-0000-0000-0000-00000000000a",
            "00000000-0000-0000-0000-00000000000c"
        ]
    );
}

/// Labels under one OTC monograph are different firms' products, so the newest date never
/// chooses among them: each is its own product, and the reply lists them.
#[test]
fn monograph_labels_are_separate_products() {
    let mut labels = vec![
        label(
            "00000000-0000-0000-0000-00000000000b",
            "SudoGest",
            &["M012"],
            true,
            9,
        ),
        label(
            "00000000-0000-0000-0000-00000000000a",
            "Nasal Decongestant",
            &["M012"],
            true,
            1,
        ),
        label(
            "00000000-0000-0000-0000-00000000000c",
            "Pseudoephedrine",
            &["ANDA075153"],
            true,
            5,
        ),
        label(
            "00000000-0000-0000-0000-00000000000d",
            "Pseudoephedrine",
            &["ANDA075153"],
            true,
            4,
        ),
    ];
    unmark(&mut labels);
    arrange(&mut labels);
    let found = analyse(&labels).expect("labels");
    assert_eq!(found.products.len(), 3);
    assert_eq!(
        labels[0].1.id.to_string(),
        "00000000-0000-0000-0000-00000000000a"
    );
    assert_eq!(found.in_application, 1);
}
