//! NCI biomarker pages hold BioData biomarker concepts without interpretation.
use serde::{Deserialize, Serialize};
/// Local page of a complete bounded source observation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BiomarkerPage {
    /// Native biomarker headers in source order.
    #[serde(default)]
    pub items: Box<[biodata::BiomarkerConcept]>,
}
impl crate::ResponseBody for BiomarkerPage {
    const SCHEMA: &'static str = "biomcp.biomarker-page/6";
    type Query = crate::BiomarkerSearch;
}
/// Exact code result; multiple rows are candidates, never a selected card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BiomarkerResult {
    /// The sole native row when exactly one row matched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<biodata::BiomarkerConceptDetail>,
    /// Every native candidate when several rows matched the code.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub candidates: Box<[biodata::BiomarkerConceptDetail]>,
}
impl crate::ResponseBody for BiomarkerResult {
    const SCHEMA: &'static str = "biomcp.biomarker-result/6";
    type Query = crate::BiomarkerGet;
}
