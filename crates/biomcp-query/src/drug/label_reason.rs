//! The reason a label name lookup states: which label the rule chose and how each step
//! narrowed the labels that share the name.
use super::label_choice::{Analysis, PREFIX, UNCHECKED, analyse, prefixed};
use crate::drug::resolve::Rank;
use biomcp_types::DrugHeader;
use std::cmp::Reverse;

/// Which label was chosen, how many labels match, and how each step of the rule narrowed
/// them; none when only one label matched.
pub(in crate::drug) fn reason(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let chosen = reason_among(candidates);
    let Some(names) = prefixed(candidates) else {
        return chosen;
    };
    let found = format!(
        "no label carries this name as a whole brand or generic name; {} {} a brand name that \
         begins with it: {}",
        candidates.len(),
        if candidates.len() == 1 {
            "label carries"
        } else {
            "labels carry"
        },
        named(&names)
    );
    Some(
        match chosen {
            Some(chosen) => format!("{found}; {chosen}"),
            None => found,
        }
        .into(),
    )
}

/// How many brand names a prefix match lists; a store brand or a word such as "Vicks" begins
/// hundreds of brand names, and the reply keeps its byte ceiling.
const NAMED: usize = 10;

/// The first brand names, and how many more there are.
fn named(names: &[String]) -> String {
    let listed = names
        .iter()
        .take(NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match names.len().saturating_sub(NAMED) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    }
}

/// A rank's effective date as `YYYY-MM-DD`.
pub(in crate::drug) fn day(date: u32) -> String {
    format!(
        "{}-{:02}-{:02}",
        date / 10_000,
        date / 100 % 100,
        date % 100
    )
}

/// How many sets a notice lists.
const SETS: usize = 3;

/// The first sets with their effective dates, and how many more there are.
pub(in crate::drug) fn sets(labels: &[(Rank, DrugHeader)]) -> String {
    let listed: Vec<String> = labels
        .iter()
        .take(SETS)
        .map(|((_, _, _, Reverse(date), _), header)| match date {
            0 => format!("set {}", header.id),
            date => format!("set {} (effective {})", header.id, day(*date)),
        })
        .collect();
    match labels.len().saturating_sub(SETS) {
        0 => listed.join(", "),
        more => format!("{}, and {more} more", listed.join(", ")),
    }
}

/// How many products a reason lists by name.
const PRODUCTS: usize = 5;

/// One product as the reason lists it: brand, application, route and the set ID of its label.
fn product(header: &DrugHeader) -> String {
    let routes: Vec<&str> = header.route.iter().map(|r| r.as_str()).collect();
    let route = if routes.is_empty() {
        String::new()
    } else {
        format!(", {}", routes.join("/"))
    };
    format!(
        "{} ({}{route}, set {})",
        header.name.as_ref().map_or("unnamed", |n| n.as_str()),
        header
            .application_numbers
            .iter()
            .map(|number| number.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        header.id
    )
}

fn reason_among(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let ((_, _, _, _, _), chosen) = candidates.first()?;
    if candidates.len() < 2 {
        return None;
    }
    let found = analyse(candidates)?;
    let mut steps = name_and_reference(candidates, &found);
    steps.extend(products(candidates, &found));
    steps.extend(within(candidates, &found));
    Some(
        format!(
            "chose {} ({}) of {} labels: {}",
            chosen.name.as_ref().map_or("", |n| n.as_str()),
            chosen.id,
            candidates.len(),
            steps.join("; "),
        )
        .into(),
    )
}

/// The name step and, when several labels carry the name, the reference step.
fn name_and_reference(candidates: &[(Rank, DrugHeader)], found: &Analysis<'_>) -> Vec<String> {
    let Some(((name, reference, ..), chosen)) = candidates.first() else {
        return Vec::new();
    };
    let (own, referenced) = (found.own, found.referenced);
    let (carry, its) = if own == 1 {
        ("carries", "its")
    } else {
        ("carry", "their")
    };
    let mut steps = vec![if *name == PREFIX {
        format!("{own} {carry} a brand name that begins with the asked name")
    } else {
        format!("{own} {carry} the asked name as {its} own brand or generic name")
    }];
    if own > 1 {
        let kind = if chosen
            .application_numbers
            .iter()
            .any(|number| number.as_str().starts_with("BLA"))
        {
            "the BLA the Purple Book names as the reference product"
        } else {
            "an application Drugs@FDA marks as the Orange Book Reference Listed Drug"
        };
        steps.push(match *reference {
            0 => format!(
                "{referenced} of those {} {kind}",
                if referenced == 1 { "carries" } else { "carry" }
            ),
            UNCHECKED => "which of those is a reference drug or product could not be read, so none was preferred".into(),
            _ => "none of those is marked a Reference Listed Drug in Drugs@FDA or a reference product in the Purple Book".into(),
        });
    }
    steps
}

/// The products the labels left belong to, when there are several.
fn products(candidates: &[(Rank, DrugHeader)], found: &Analysis<'_>) -> Option<String> {
    let ((_, reference, ..), _) = candidates.first()?;
    let products = found.products.len();
    if products < 2 {
        return None;
    }
    let what = if *reference == 0 {
        "FDA reference products"
    } else {
        "FDA products"
    };
    let listed: Vec<String> = found
        .products
        .iter()
        .take(PRODUCTS)
        .map(|h| product(h))
        .collect();
    let more = match products.saturating_sub(PRODUCTS) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    Some(format!(
        "the name matches {products} {what}: {}{more}; the first by application number is shown, as one of several",
        listed.join("; ")
    ))
}

/// Within the chosen label's application: original packager, then newest effective date.
fn within(candidates: &[(Rank, DrugHeader)], found: &Analysis<'_>) -> Vec<String> {
    let Some(((_, _, copy, Reverse(date), _), _)) = candidates.first() else {
        return Vec::new();
    };
    let (in_application, original, newest) = (found.in_application, found.original, found.newest);
    let mut steps = Vec::new();
    if in_application > 1 {
        let of = if found.products.len() > 1 {
            " of its application"
        } else {
            ""
        };
        steps.push(if *copy == 0 {
            format!(
                "{original} of the {in_application} labels{of} {} from the original packager",
                if original == 1 { "is" } else { "are" }
            )
        } else {
            format!("all {in_application} labels{of} are repackaged copies")
        });
    }
    if original > 1 {
        let date = if *date == 0 {
            "no effective date".to_owned()
        } else {
            day(*date)
        };
        steps.push(if newest == 1 {
            format!("it has the most recent effective date, {date}")
        } else {
            format!(
                "{newest} share the most recent effective date, {date}, so they tie and the first by set ID is shown"
            )
        });
    }
    steps
}
