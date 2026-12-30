//! Stored Purple Book rows and the names that find them.
use biodata::DrugId;
use biomcp_fetch::{KeyKind, Keys, Row};
use biomcp_types::{PurpleBookLicense, PurpleBookPresentation, biologic_suffix_base};
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeSet};

/// What FDA sets before a proper name to tell a product from others that share the name.
const PREFIXES: [&str; 4] = ["ado-", "fam-", "tbo-", "ziv-"];

/// Words of proper names that list diseases, groups, plants or tissues, not ingredients.
const NO_INGREDIENTS: [&str; 6] = [
    "allergen",
    "antitoxin",
    "cell",
    "pollen",
    "toxoid",
    "vaccine",
];

/// A proper name without the four-letter ending FDA gives newer biologics. The ending stands last or
/// before a property, as in `Immune Globulin Intravenous, Human-kthm, 10% Solution`.
pub(super) fn without_ending(name: &str) -> Option<Cow<'_, str>> {
    biologic_suffix_base(name).map(Cow::Borrowed).or_else(|| {
        name.match_indices(',').find_map(|(at, _)| {
            let (start, property) = name.split_at(at);
            biologic_suffix_base(start).map(|base| Cow::Owned(format!("{base}{property}")))
        })
    })
}

/// The ingredients a proper name lists beside each other, or nothing for one ingredient. Commas
/// list ingredients only before a last `, and`: FDA also sets one before a property.
fn ingredients(name: &str) -> Vec<&str> {
    let lower = name.to_ascii_lowercase();
    if NO_INGREDIENTS.iter().any(|word| lower.contains(word)) {
        return Vec::new();
    }
    let mut parts = Vec::new();
    for part in name.split(" with ") {
        if let Some((first, last)) = part.rsplit_once(", and ") {
            parts.extend(first.split(", ").chain([last]));
        } else if let Some((first, last)) = part.rsplit_once(" and ") {
            parts.extend([first, last]);
        } else {
            parts.push(part);
        }
    }
    if parts.len() == 1 {
        return Vec::new();
    }
    parts
        .into_iter()
        .map(|part| part.trim_end_matches(','))
        .map(|part| match part.rsplit_once(", ") {
            Some((ingredient, strength)) if strength.ends_with('%') => ingredient,
            _ => part,
        })
        .collect()
}

/// Whether FDA licenses this presentation as a biosimilar but names no reference product for it.
pub(super) fn is_unlinked(row: &PurpleBookPresentation) -> bool {
    matches!(
        row.license_type,
        Some(PurpleBookLicense::Biosimilar | PurpleBookLicense::Interchangeable)
    ) && row.reference_name.is_empty()
        && row.reference_proper_name.is_empty()
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Stored {
    pub(super) date: Box<str>,
    pub(super) row: PurpleBookPresentation,
}
impl Stored {
    fn product_keys(&self) -> impl Iterator<Item = Cow<'_, str>> {
        let row = &self.row;
        [row.name.as_ref(), row.proper_name.as_ref()]
            .into_iter()
            .filter(|key| !key.is_empty())
            .map(Cow::Borrowed)
            .chain(std::iter::once_with(move || {
                Cow::Owned(row.bla.to_string())
            }))
            .chain(without_ending(&row.proper_name))
    }

    /// Whether `query` is the proper name, with or without its ending, but lacks FDA's prefix, as
    /// `trastuzumab deruxtecan` for `fam-trastuzumab deruxtecan-nxki`. It can also be another
    /// product's name, as `filgrastim` for `tbo-filgrastim`: check those first.
    pub(super) fn matches_unprefixed(&self, query: &str) -> bool {
        let name = &self.row.proper_name;
        PREFIXES
            .iter()
            .filter_map(|prefix| {
                name.get(..prefix.len())
                    .filter(|start| start.eq_ignore_ascii_case(prefix))
                    .and_then(|_| name.get(prefix.len()..))
            })
            .flat_map(|rest| [Some(Cow::Borrowed(rest)), without_ending(rest)])
            .flatten()
            .any(|rest| rest.eq_ignore_ascii_case(query))
    }

    /// Whether the proper name lists `query`, with or without an ending, beside another
    /// ingredient, as `pembrolizumab` in `pembrolizumab and berahyaluronidase alfa-pmph`.
    pub(super) fn combines(&self, query: &str) -> bool {
        let name = self.row.proper_name.as_ref();
        [Some(Cow::Borrowed(name)), without_ending(name)]
            .into_iter()
            .flatten()
            .any(|name| {
                ingredients(&name)
                    .iter()
                    .any(|part| part.eq_ignore_ascii_case(query))
            })
    }

    /// The shared proper name of a biosimilar whose reference product FDA left blank, such as
    /// `pertuzumab` for `pertuzumab-qcay`.
    pub(super) fn unlinked_base(&self) -> Option<Cow<'_, str>> {
        is_unlinked(&self.row)
            .then(|| without_ending(&self.row.proper_name))
            .flatten()
    }

    /// The proper name of the reference product `query` names.
    pub(super) fn reference_named(&self, query: &str) -> Option<&str> {
        let row = &self.row;
        if self.matches_reference(query) {
            Some(&row.reference_proper_name)
        } else {
            (row.license_type == Some(PurpleBookLicense::Standalone) && self.matches_product(query))
                .then_some(&row.proper_name)
        }
        .map(AsRef::as_ref)
        .filter(|name: &&str| !name.is_empty())
    }

    fn reference_keys(&self) -> impl Iterator<Item = Cow<'_, str>> {
        let row = &self.row;
        [
            row.reference_name.as_ref(),
            row.reference_proper_name.as_ref(),
        ]
        .into_iter()
        .filter(|key| !key.is_empty())
        .map(Cow::Borrowed)
        .chain(self.reference_blas().map(|bla| Cow::Owned(bla.to_string())))
    }

    pub(super) fn reference_blas(&self) -> impl Iterator<Item = &DrugId> {
        self.row
            .reference_bla
            .iter()
            .chain(self.row.reference_bla_candidates.iter())
    }

    pub(super) fn matches_product(&self, query: &str) -> bool {
        self.product_keys()
            .any(|key| key.eq_ignore_ascii_case(query))
    }

    pub(super) fn matches_reference(&self, query: &str) -> bool {
        self.row.license_type != Some(PurpleBookLicense::Standalone)
            && self
                .reference_keys()
                .any(|key| key.eq_ignore_ascii_case(query))
    }
}
impl Row for Stored {
    /// A search reads every row and matches it itself, since a list imported by an older version
    /// keeps that version's keys. The keys serve an older version reading the same store.
    fn keys(&self) -> Keys {
        Keys {
            exact: self
                .product_keys()
                .chain(self.reference_keys())
                .map(|key| key.to_ascii_lowercase())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|key| (KeyKind::Alias, key.into()))
                .collect(),
            words: Vec::new(),
        }
    }
    fn data_date(&self) -> Option<&str> {
        Some(&self.date)
    }
}
