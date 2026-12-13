use crate::{GwasAssociation, GwasGet, GwasSearch, PageInfo, ResponseBody};
pub use biodata::{GwasAncestry, GwasCountry, GwasLocus, GwasReportedGene, GwasStudySample};
use biodata::{GwasAssociationId, GwasStudyId};
use serde::{Deserialize, Serialize};
/// One native association page, also used for a study associations section.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasPage {
    // The page comes before the rows (0942): a reader of only the start sees the total.
    /// Native page scope and total.
    pub page: PageInfo,
    /// Complete qualifying count, unknown until the threshold walk reaches its end.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifying_total: Option<u64>,
    /// Shared complete association records.
    #[serde(default)]
    pub items: Box<[GwasAssociation]>,
    /// Same-selector search continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "GwasPageQuery"))]
    pub continuation: Option<GwasPageQuery>,
}
impl ResponseBody for GwasPage {
    const SCHEMA: &'static str = "biomcp.gwas-page/10";
    type Query = GwasPageQuery;
}
/// Exact association card; no second association representation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasAssociationCard {
    /// The shared source association record.
    pub association: GwasAssociation,
}
impl ResponseBody for GwasAssociationCard {
    const SCHEMA: &'static str = "biomcp.gwas-association/8";
    type Query = GwasGet;
}
/// One bounded locus section for an association.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasLoci {
    /// Exact owning association.
    pub association: GwasAssociationId,
    /// Native locus rows.
    #[serde(default)]
    pub items: Box<[GwasLocus]>,
    /// Same-resource relation continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "GwasGet"))]
    pub continuation: Option<GwasGet>,
}
impl ResponseBody for GwasLoci {
    const SCHEMA: &'static str = "biomcp.gwas-loci/5";
    type Query = GwasGet;
}
/// Exact study card: the Catalog's study record under its own reply schema.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasStudy {
    /// The Catalog's study record.
    #[serde(flatten)]
    pub study: biodata::GwasStudy,
}
impl std::ops::Deref for GwasStudy {
    type Target = biodata::GwasStudy;

    fn deref(&self) -> &Self::Target {
        &self.study
    }
}
impl ResponseBody for GwasStudy {
    const SCHEMA: &'static str = "biomcp.gwas-study/8";
    type Query = GwasGet;
}
/// Bounded retained ancestry relation for one exact study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasAncestries {
    /// Exact owning study.
    pub study: GwasStudyId,
    /// Independent source rows.
    #[serde(default)]
    pub items: Box<[GwasAncestry]>,
    /// Retained relation continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "GwasGet"))]
    pub continuation: Option<GwasGet>,
}
impl ResponseBody for GwasAncestries {
    const SCHEMA: &'static str = "biomcp.gwas-ancestries/7";
    type Query = GwasGet;
}

/// Search and study-association pages echo their original checked request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "operation", content = "query", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum GwasPageQuery {
    /// Native association search.
    Search(GwasSearch),
    /// Exact study associations relation.
    Get(GwasGet),
}

/// Catalog study records for a publication or an exact unpublished accession.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasStudyPage {
    /// Native study page scope and total.
    pub page: PageInfo,
    /// Source study records and their native association totals.
    pub items: Box<[GwasStudyRow]>,
    /// Same publication and study result mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuation: Option<GwasSearch>,
}
impl ResponseBody for GwasStudyPage {
    const SCHEMA: &'static str = "biomcp.gwas-study-page/3";
    type Query = GwasSearch;
}
/// Source study metadata and the count from its association page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GwasStudyRow {
    /// The same source metadata returned by an exact study lookup.
    #[serde(flatten)]
    pub study: biodata::GwasStudy,
    /// Catalog association total; absent when the count request fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub association_count: Option<u64>,
}
