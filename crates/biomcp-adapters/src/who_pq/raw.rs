use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::{KeyKind, Keys, Row};
use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub(super) struct Native {
    #[serde(rename = "WHO Reference Number")]
    reference: biodata::Text,
    #[serde(rename = "INN, Dosage Form and Strength")]
    inn: Box<str>,
    #[serde(rename = "Product Type")]
    product_type: Box<str>,
    #[serde(rename = "Therapeutic Area")]
    therapeutic_area: Box<str>,
    #[serde(rename = "Applicant")]
    applicant: Box<str>,
    #[serde(rename = "Dosage Form")]
    dosage_form: Box<str>,
    #[serde(rename = "Basis of Listing")]
    basis_of_listing: Box<str>,
    #[serde(rename = "Date of Prequalification")]
    date: Box<str>,
}
#[cfg(feature = "fetch")]
impl Row for Native {
    fn keys(&self) -> Keys {
        Keys {
            exact: vec![(KeyKind::Id, self.reference.to_string().into())],
            words: vec![self.inn.clone()],
        }
    }
}
#[cfg(feature = "fetch")]
impl Native {
    /// Whole words of the INN, dosage form and strength cell, ignoring letter case.
    pub(super) fn matches(&self, query: &str) -> bool {
        has_words(&self.inn, query)
    }
    /// Whole words of WHO's own Therapeutic Area cell, ignoring letter case.
    pub(super) fn in_area(&self, area: &str) -> bool {
        has_words(&self.therapeutic_area, area)
    }
    pub(super) fn reference(&self) -> &biodata::Text {
        &self.reference
    }
}
impl Native {
    /// Parse only a complete native date; absent and unfamiliar cells stay absent for filtering.
    pub(super) fn prequalified_date(&self) -> Result<biodata::PartialDate, BadReply> {
        let mut parts = self
            .date
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|part| !part.is_empty());
        let (day, month, year) = (
            parts.next().ok_or(BadReply)?,
            parts.next().ok_or(BadReply)?,
            parts.next().ok_or(BadReply)?,
        );
        if parts.next().is_some() {
            return Err(BadReply);
        }
        crate::source_date::named_date(year, Some(month), Some(day))
    }
}
#[cfg(feature = "fetch")]
/// Whether the cell holds the query's words in order, as whole words, ignoring letter case.
fn has_words(cell: &str, query: &str) -> bool {
    let words = |s: &str| {
        biomcp_types::alphanumeric_words(s)
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
    };
    let needle = words(query);
    let haystack = words(cell);
    !needle.is_empty() && haystack.windows(needle.len()).any(|part| part == needle)
}
impl From<Native> for biomcp_types::DrugWhoRow {
    fn from(row: Native) -> Self {
        use biomcp_types::WhoDateStatus::{NotPublished, Unreadable};
        let (prequalified_on, prequalified_on_status) = if row.date.trim().is_empty() {
            (None, Some(NotPublished))
        } else {
            match row.prequalified_date() {
                Ok(date) => (Some(date.into()), None),
                Err(BadReply) => (
                    Some(biodata::PublisherDate::read(&row.date, None)),
                    Some(Unreadable),
                ),
            }
        };
        {
            let mut record = Self::new(
                row.reference,
                row.inn,
                row.product_type,
                row.therapeutic_area,
                row.applicant,
                row.dosage_form,
                row.basis_of_listing,
                row.date,
            );
            record.prequalified_on = prequalified_on;
            record.prequalified_on_status = prequalified_on_status;
            record
        }
    }
}

#[cfg(all(test, feature = "fetch"))]
#[path = "raw_tests.rs"]
mod tests;
