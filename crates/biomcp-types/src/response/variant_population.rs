use crate::VariantId;
pub use biodata::{
    GnomadCounts, GwasAssociation, GwasCatalogAllele, GwasCatalogAlleleKind, GwasEffectAllele,
    GwasTrait,
};
use serde::{Deserialize, Serialize};
/// One allele's gnomAD counts plus the joint totals' own reply state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantPopulation {
    /// The allele, dataset, release and exome and genome counts gnomAD reported.
    #[serde(flatten)]
    pub counts: biodata::GnomadPopulation,
    /// Independent source joint totals, or an explicit empty state when none were supplied.
    #[serde(default = "joint_empty")]
    pub joint: crate::Section<Box<GnomadCounts>>,
}
fn joint_empty() -> crate::Section<Box<GnomadCounts>> {
    crate::Section::Empty {
        source: crate::Source::Gnomad,
        record: None,
    }
}
/// One page of exact rsID catalog associations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantGwas {
    /// Exact source rsID.
    pub rs_id: VariantId,
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    /// Native source associations, without inferred clinical meaning.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub associations: Box<[GwasAssociation]>,
    /// Exact source page bounds and total.
    pub page: crate::PageInfo,
    /// Continue this section using the same rsID and source selectors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuation: Option<crate::VariantGet>,
}
/// Population summary and one explicitly requested ancestry-detail page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantPopulationResult {
    /// Source population state; missing datasets stay absent within its summary.
    pub population: crate::Section<VariantPopulation>,
    /// Unrecognized group labels across all detail pages, summarized by one population_group problem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unknown_population_groups: Option<u64>,
    /// Selected native groups, qualified by sequencing subset.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub groups: Box<[GnomadCounts]>,
    /// Source allele candidates when this input does not identify one joinable allele.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub candidates: Box<[crate::VariantHeader]>,
}
impl super::ResponseBody for VariantPopulationResult {
    const SCHEMA: &'static str = "biomcp.variant-population/17";
    type Query = crate::VariantPopulationQueryEcho;
}
