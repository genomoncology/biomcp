//! The FDA's indication-level table of withdrawn accelerated approvals.
pub use biodata::DrugWithdrawal;
use serde::{Deserialize, Serialize};

/// Matching indications from the FDA withdrawal list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugWithdrawalPage {
    /// Number of matching indications.
    pub total: u64,
    /// Collection date when the shipped table answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_date: Option<Box<str>>,
    /// Rows as listed by FDA.
    #[serde(default)]
    pub items: Box<[DrugWithdrawal]>,
}

impl crate::ResponseBody for DrugWithdrawalPage {
    const SCHEMA: &'static str = "biomcp.drug-withdrawal-page/1";
    type Query = super::DrugSearch;
}
