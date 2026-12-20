#[cfg(feature = "fetch")]
use crate::openfda::Envelope;
use crate::openfda::Item;
#[cfg(feature = "fetch")]
pub(super) type Response = Envelope<Record>;
use crate::native_text::NativeText;
use biodata::{DrugId, Text};
use biomcp_decode::BadReply;
use serde::Deserialize;

#[cfg(feature = "fetch")]
/// Byte positions in a normalized SPL section part. The section includes its descendants.
#[derive(Debug, Clone)]
pub(crate) struct SplTitle {
    pub(crate) start: usize,
    pub(crate) title_end: usize,
    pub(crate) section_end: usize,
}

#[cfg(feature = "fetch")]
pub(crate) type SplTitles = std::collections::BTreeMap<String, Vec<Vec<SplTitle>>>;

/// A source SPL revision; the label fields retain their native array boundaries.
#[derive(Debug, Deserialize)]
#[serde(from = "super::wire::Record")]
pub(super) struct Record {
    /// Source that supplied this SPL record (`openfda-label` or `dailymed`).
    pub source: biomcp_types::Source,
    /// Native revision identifier, distinct from its SPL set.
    pub id: DrugId,
    /// Native SPL set identifier.
    pub set_id: DrugId,
    /// Source-stated revision number.
    pub version: Option<Text>,
    /// Native YYYYMMDD revision date.
    pub effective_time: Option<biodata::PublisherDate>,
    /// Rejected native nonidentity fields.
    pub problems: Vec<biomcp_types::Problem>,
    pub(super) openfda: Names,
    #[cfg(feature = "fetch")]
    pub(super) titles: Option<SplTitles>,
    pub(super) sections: std::collections::BTreeMap<String, Vec<String>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Names {
    /// FDA application numbers, such as NDA022406 or ANDA208544.
    pub application_number: Option<Vec<NativeText>>,
    pub brand_name: Option<Vec<NativeText>>,
    pub generic_name: Option<Vec<NativeText>>,
    pub spl_set_id: Option<Vec<DrugId>>,
    /// `[true]` on a label filed by its product's original packager; openFDA omits it on a
    /// repackager's copy, which instead names the original product NDC.
    #[cfg(feature = "fetch")]
    pub is_original_packager: Option<Vec<bool>>,
    /// On a repackager's copy, the original packager's product NDC, such as 0169-4525.
    #[cfg(feature = "fetch")]
    pub original_packager_product_ndc: Option<Vec<NativeText>>,
    /// Routes of administration, such as ORAL or TOPICAL.
    #[cfg(feature = "fetch")]
    pub route: Option<Vec<NativeText>>,
}
impl Record {
    /// Only published native sections survive admission; absent remains absent.
    pub(super) fn parts(&self, heading: &str) -> Option<&[String]> {
        self.sections
            .get(heading)
            .map(Vec::as_slice)
            .filter(|parts| !parts.is_empty())
    }
    /// Check product-data text without changing the original section strings.
    pub(super) fn product_name(&self) -> (Option<Text>, Vec<biomcp_types::Problem>) {
        let mut problems = crate::mapped::Problems {
            source: self.source,
            record: crate::mapped::record(&self.id),
            list: Vec::new(),
        };
        let mut name = None;
        for value in self
            .parts("spl_product_data_elements")
            .iter()
            .copied()
            .flatten()
        {
            let value = problems.optional(
                "spl_product_data_elements",
                Some(crate::native_text::admit(value)),
            );
            if name.is_none() {
                name = value;
            }
        }
        (name, problems.list)
    }
    #[cfg(feature = "fetch")]
    /// Admit each recent major changes element, naming any that cannot be admitted.
    pub(super) fn recent_major_changes(&self) -> (Box<[Text]>, Vec<biomcp_types::Problem>) {
        let mut problems = crate::mapped::Problems {
            source: self.source,
            record: crate::mapped::record(&self.id),
            list: Vec::new(),
        };
        let changes = self
            .parts("recent_major_changes")
            .iter()
            .copied()
            .flatten()
            .filter_map(|value| {
                problems.optional(
                    "recent_major_changes",
                    Some(crate::native_text::admit(value)),
                )
            })
            .collect();
        (changes, problems.list)
    }
    pub(super) fn check(&self) -> Result<(), BadReply> {
        use biomcp_types::DrugSource;
        if !DrugSource::OpenfdaLabel.accepts(&self.id)
            || !DrugSource::OpenfdaLabel.accepts(&self.set_id)
            || self
                .openfda
                .spl_set_id
                .iter()
                .flatten()
                .any(|id| id != &self.set_id)
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

impl Item for Record {
    fn check(&self) -> Result<(), BadReply> {
        Record::check(self)
    }
}
