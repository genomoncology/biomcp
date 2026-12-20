//! Construct an openFDA-compatible SPL record from a parsed DailyMed SPL XML document.
use super::Record;
use crate::native_text::NativeText;
use biodata::{DrugId, PublisherDate, Text};
use biomcp_fetch::BadReply;
use std::collections::BTreeMap;

/// Parsed DailyMed SPL XML fields ready to assemble into a shared SPL label record.
pub(crate) struct DailyMedSpl {
    pub(crate) id: DrugId,
    pub(crate) set_id: DrugId,
    pub(crate) version: Option<Text>,
    pub(crate) effective_time: Option<PublisherDate>,
    pub(crate) brand_names: Vec<NativeText>,
    pub(crate) generic_names: Vec<NativeText>,
    pub(crate) application_numbers: Vec<NativeText>,
    pub(crate) routes: Vec<NativeText>,
    pub(crate) original_packager_ndcs: Vec<NativeText>,
    pub(crate) titles: super::SplTitles,
    pub(crate) sections: BTreeMap<String, Vec<String>>,
    pub(crate) problems: Vec<biomcp_types::Problem>,
}

impl Record {
    /// Construct a DailyMed-backed SPL label record with the same section and excerpt behavior.
    pub(crate) fn from_dailymed(spl: DailyMedSpl) -> Result<Self, BadReply> {
        let non_empty = |v: Vec<NativeText>| (!v.is_empty()).then_some(v);
        let is_original = spl.original_packager_ndcs.is_empty();
        let raw = super::raw::Record {
            source: biomcp_types::Source::Dailymed,
            id: spl.id,
            set_id: spl.set_id.clone(),
            version: spl.version,
            effective_time: spl.effective_time,
            problems: spl.problems,
            openfda: super::raw::Names {
                application_number: non_empty(spl.application_numbers),
                brand_name: non_empty(spl.brand_names),
                generic_name: non_empty(spl.generic_names),
                spl_set_id: Some(vec![spl.set_id]),
                is_original_packager: Some(vec![is_original]),
                original_packager_product_ndc: non_empty(spl.original_packager_ndcs),
                route: non_empty(spl.routes),
            },
            sections: spl.sections,
            titles: Some(spl.titles),
        };
        raw.check()?;
        Ok(Self(raw))
    }
}
