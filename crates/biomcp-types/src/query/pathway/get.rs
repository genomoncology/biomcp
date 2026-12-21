use super::{PathwayId, PathwaySection, QueryInvalid, Text, default_limit, native_id, reactome};
use serde::{Deserialize, Serialize};
#[doc = " Get a human Reactome R-HSA or WikiPathways WP card, summary, genes, Reactome events or bounded all sections. Reactome genes includes database \
    release and pre-page HGNC counts. Membership implies no therapy, response or actionability. No enrichment is calculated."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GetFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "GetFields"))]
pub struct PathwayGet(GetFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct GetFields {
    /// Exact human Reactome or WikiPathways identity without version suffixes. Events need an R-HSA ID.
    #[serde(with = "native_id")]
    #[cfg_attr(feature = "schema", schemars(with = "str", regex(pattern = "^(R-HSA-|WP)[1-9][0-9]*$"), extend("x-positional" = 0)))]
    id: PathwayId,
    /// Omit for the card; WikiPathways has summary and genes sections.
    #[serde(
        default,
        deserialize_with = "super::super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PathwaySection", extend("x-positional" = 1)))]
    section: Option<PathwaySection>,
    /// Bounded initial section size; each all section has its own first page.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::HELD_PAGE_MAX)))]
    section_limit: u32,
    /// Native relation offset for a selected genes or events section.
    #[serde(default)]
    section_offset: u32,
    /// Retained snapshot, when continuing a source relation.
    #[serde(
        default,
        deserialize_with = "super::super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pool: Option<Text>,
    /// Request a new source observation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    fresh: bool,
    /// With the genes or all section: keep only gene-product references, as `pathway genes --gene-products` does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    gene_products: bool,
}
crate::query::validation::checked_query!(PathwayGet, GetFields);
impl TryFrom<GetFields> for PathwayGet {
    type Error = QueryInvalid;
    fn try_from(v: GetFields) -> Result<Self, Self::Error> {
        let relation = matches!(
            v.section,
            Some(PathwaySection::Genes | PathwaySection::Events)
        );
        if !(1..=crate::HELD_PAGE_MAX).contains(&v.section_limit) {
            return Err(QueryInvalid::new(&["section_limit"]));
        }
        if v.section == Some(PathwaySection::Events) && !reactome(&v.id) {
            return Err(QueryInvalid::new(&["id"]));
        }
        if !relation && v.section_offset != 0 {
            return Err(QueryInvalid::new(&["section_offset", "section"]));
        }
        if v.gene_products
            && !matches!(v.section, Some(PathwaySection::Genes | PathwaySection::All))
        {
            return Err(QueryInvalid::new(&["gene_products", "section"]));
        }
        Ok(Self(v))
    }
}
impl PathwayGet {
    /// Construct one exact default card from a checked source identity.
    pub fn new(id: PathwayId) -> Self {
        Self(GetFields {
            id,
            section: None,
            section_limit: default_limit(),
            section_offset: 0,
            pool: None,
            fresh: false,
            gene_products: false,
        })
    }
    /// Select a source-supported disclosure; the gene-products option stays only where genes are read.
    pub fn with_section(&self, section: PathwaySection) -> Result<Self, QueryInvalid> {
        let mut value = self.0.clone();
        value.section = Some(section);
        value.section_offset = 0;
        value.gene_products &= matches!(section, PathwaySection::Genes | PathwaySection::All);
        Self::try_from(value)
    }
    /// Whether the genes section keeps only gene-product references.
    pub fn gene_products(&self) -> bool {
        self.0.gene_products
    }
    /// Checked source identity.
    pub fn id(&self) -> &PathwayId {
        &self.0.id
    }
    /// Selected section or the default card.
    pub fn section(&self) -> Option<PathwaySection> {
        self.0.section
    }
    /// Initial section page size.
    pub fn section_limit(&self) -> u32 {
        self.0.section_limit
    }
    /// Selected relation offset.
    pub fn section_offset(&self) -> u32 {
        self.0.section_offset
    }
    /// Retained relation snapshot.
    pub fn pool(&self) -> Option<&Text> {
        self.0.pool.as_ref()
    }
    /// Whether to refresh the observation.
    pub fn fresh(&self) -> bool {
        self.0.fresh
    }
}
