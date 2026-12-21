//! Stored Purple Book rows share lookup keys between matching and indexing.
use biodata::DrugId;
use biomcp_fetch::{KeyKind, Keys, Row};
use biomcp_types::{PurpleBookLicense, PurpleBookPresentation, biologic_suffix_base};
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, collections::BTreeSet};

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
            .chain(self.unlinked_base().map(Cow::Borrowed))
    }

    /// The shared proper name of a biosimilar whose reference product FDA left blank, such as
    /// `pertuzumab` for `pertuzumab-qcay`.
    pub(super) fn unlinked_base(&self) -> Option<&str> {
        is_unlinked(&self.row)
            .then(|| biologic_suffix_base(&self.row.proper_name))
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
