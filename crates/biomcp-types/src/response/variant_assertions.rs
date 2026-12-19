use crate::{PageInfo, VariantAssertionsGet};
use biodata::ClinvarIncluded;
use serde::{Deserialize, Serialize};
/// One source-ordered page, with native record and classification boundaries intact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantAssertions {
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    /// Native ClinVar variation title, kept as published.
    #[serde(flatten)]
    pub label: Box<biodata::ClinvarVariationTitle>,
    /// Source assertion rows in native order.
    #[serde(default)]
    pub assertions: Box<[VariantAssertion]>,
    /// ClinVar record that appears only as a member of other variations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included_only: Option<ClinvarIncluded>,
    /// Page bounds over native rows.
    pub page: PageInfo,
    /// Typed continuation preserving source and selectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<VariantAssertionsGet>,
}
impl super::ResponseBody for VariantAssertions {
    const SCHEMA: &'static str = "biomcp.variant-assertions/12";
    type Query = VariantAssertionsGet;
}
/// One assertion row: the publisher's assertion with BioMCP's match to the accession the caller asked
/// for and its check of evidence-repository outcomes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantAssertion {
    /// The publisher's assertion at its native record and domain boundary.
    #[serde(flatten)]
    pub assertion: biodata::VariantAssertion,
    /// This row matches the RCV or SCV accession requested by variant get.
    #[serde(default, skip_serializing_if = "is_false")]
    pub matched: bool,
    /// Zero-based positions in `detail.document.assessments` whose outcome wording contradicts
    /// its own SEPIO identifier, as BioMCP checks it; the pair is kept as written.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub outcome_conflicts: Box<[u32]>,
}
impl From<biodata::VariantAssertion> for VariantAssertion {
    fn from(assertion: biodata::VariantAssertion) -> Self {
        Self {
            assertion,
            matched: false,
            outcome_conflicts: Box::default(),
        }
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}
