//! FDA's quarterly safety-signal rows and their report provenance.
use crate::ResponseBody;
pub use biodata::DrugSafetySignal;
use biodata::PartialDate;
use serde::{Deserialize, Serialize};

/// A page of matches from FDA's quarterly reports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugSafetySignalPage {
    /// Number of matching rows.
    pub total: u64,
    /// When the shipped tables were collected, if used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_date: Option<PartialDate>,
    /// Listed reports that could not be read.
    pub unread_quarters: u32,
    /// FDA-listed quarters whose tables could not be read, as Q1–Q4 and year.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unread_quarter_ids: Box<[Box<str>]>,
    /// What FDA's quarterly reports say a listing does and does not mean, as FDA words it.
    #[serde(flatten)]
    pub report: biodata::DrugSafetySignalReport,
    /// Matching rows.
    #[serde(default)]
    pub items: Box<[DrugSafetySignal]>,
}

impl ResponseBody for DrugSafetySignalPage {
    const SCHEMA: &'static str = "biomcp.drug-safety-signal-page/1";
    type Query = super::DrugSearch;
}
