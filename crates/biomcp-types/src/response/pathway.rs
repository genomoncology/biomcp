use crate::{
    PathwayEventsQuery, PathwayGenesQuery, PathwayGet, PathwaySearch, PathwaySection, PoolInfo,
    ResponseBody,
};
use biodata::{Pathway, PathwayEventRef, PathwayId, PathwayMember, PathwaySpecies, Text};
use serde::{Deserialize, Serialize};
/// A search or relation header: the pathway record as the source names it, without the potentially
/// long description, summaries or references a card carries.
pub fn pathway_header(
    id: PathwayId,
    name: Option<Text>,
    version: Option<Text>,
    revision: Option<Text>,
) -> Pathway {
    {
        let mut record = Pathway::new(id, PathwaySpecies::Human);
        record.name = name;
        record.version = version;
        record.revision = revision;
        record
    }
}
biodata::wire_enum! {
    /// Meaning of the collection total; only `read` grows with the rows handed out.
    PathwayTotalKind {
        #[doc = "Native source-reported total before exact page admission."] Source => "source",
        #[doc = "Number of observed members in the retained relation."] Observed => "observed",
        #[doc = "Distinct namespaced references, preserving isoform identifiers."] DistinctReferences => "distinct-references",
        #[doc = "Native GeneProduct data nodes, including repeated references."] DataNodes => "data-nodes",
        #[doc = "Rows read so far from several sources; each source's own count is in sources[].count and is never summed."] Read => "read"
    }
}
/// Native page position and explicit count provenance; a short admitted page can continue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayPageInfo {
    /// Native source or retained relation offset.
    pub offset: u32,
    /// Whole admitted rows on this page.
    pub returned: u32,
    /// Source-reported, observed or read-so-far total, as qualified by total_kind.
    pub total: u64,
    /// Whether the total comes from the source, this retained collection, or the rows read so far (`read`).
    pub total_kind: PathwayTotalKind,
    /// Next native position, independent of returned rows; absent only at the end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u32>,
    /// Snapshot identity and lifetime when retained.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<PoolInfo>,
}
/// Source-ordered header page; class admission never changes the native total.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayPage {
    // The total comes before the rows (0942): a reader of only the start sees it.
    /// Native position and total provenance.
    pub page: PathwayPageInfo,
    /// Whole admitted pathway headers in native order.
    #[serde(default)]
    pub items: Box<[Pathway]>,
}
impl ResponseBody for PathwayPage {
    const SCHEMA: &'static str = "biomcp.pathway-page/10";
    type Query = PathwaySearch;
}
impl PathwayPage {
    /// The row fields a pathway search fills: those [`pathway_header`] takes. A search row never
    /// carries a card's description, summaries, references or catalog citation, so help does not
    /// offer them for `--fields`.
    pub const ROW_FIELDS: &'static [&'static str] =
        &["id", "name", "revision", "species", "version"];
}
/// One checked source pathway with supported disclosures and whole native text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayCard {
    /// Source-native identity, species, versions and requested description.
    pub pathway: Pathway,
    /// Native Reactome database release, separate from pathway version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Text>,
    /// Whether the source itself shortened its description, rather than the client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_truncated: Option<bool>,
    /// Source-supported named sections; WikiPathways excludes events.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[PathwaySection]>,
    /// Requested bounded membership page, including its explicit source state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genes: Option<crate::Section<PathwayGenes>>,
    /// Requested bounded event page, including unresolved integer references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub events: Option<crate::Section<PathwayEvents>>,
}
impl ResponseBody for PathwayCard {
    const SCHEMA: &'static str = "biomcp.pathway-card/12";
    type Query = PathwayGet;
}

/// Source-ordered pathway membership and its observed counts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayGenes {
    /// Exact source pathway owning this relation.
    pub header: Pathway,
    /// Native Reactome database release for this observation, separate from pathway version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Text>,
    /// Mapped human genes and unmapped gene-product references across the full relation, before paging.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gene_count: Option<PathwayGeneCount>,
    // The total comes before the rows (0942): a reader of only the start sees it.
    /// Reference rows in the whole collection, equal to `page.total`.
    #[serde(default)]
    pub total: u64,
    /// Membership total and continuation.
    pub page: PathwayPageInfo,
    /// Only with `gene_products`: rows left out as non-gene references, which `total` excludes (1045).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_out: Option<PathwayLeftOut>,
    /// All reference occurrences across physical entities before distinct-reference grouping.
    pub reference_occurrences: u64,
    /// All native physical entities, never described as gene counts.
    pub physical_entities: u64,
    /// Distinct Reactome references or WikiPathways genes in first occurrence order.
    #[serde(default)]
    pub items: Box<[PathwayMember]>,
}
/// Distinct mapped human genes and unmapped gene-product references before paging.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayGeneCount {
    /// Mapping and reference scope for both counts.
    pub scope: PathwayGeneCountScope,
    /// Unique HGNC IDs from exact, unambiguous source-reference matches.
    pub distinct: u64,
    /// Gene-product references or WikiPathways nodes without a unique HGNC match.
    pub unmapped: u64,
}
biodata::wire_enum! {
    /// Reference collection and mapping used for a pathway's human-gene count.
    PathwayGeneCountScope {
        #[doc = "Gene-product references mapped to HGNC; excludes non-gene references."] HgncGeneProducts => "hgnc-gene-products"
    }
}
/// Distinct references a gene-products read left out, such as ChEBI small molecules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayLeftOut {
    /// Left-out rows in the whole collection.
    pub rows: u64,
    /// Left-out rows per source namespace, in first occurrence order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub namespaces: Box<[PathwayNamespaceCount]>,
}
/// Rows of one source namespace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PathwayNamespaceCount {
    /// Source namespace, such as `chebi`.
    pub namespace: Text,
    /// Distinct references in it.
    pub rows: u64,
}
impl ResponseBody for PathwayGenes {
    const SCHEMA: &'static str = "biomcp.pathway-genes/11";
    type Query = PathwayGenesQuery;
}
page!(
    pathway,
    PathwayEvents,
    PathwayEventRef,
    PathwayEventsQuery,
    "biomcp.pathway-events/8",
    "Independent source-ordered page of whole native references."
);
/// Receipt for one independently validated WikiPathways metadata catalog.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct WikiPathwaysCatalogReceipt {
    /// Hash of this catalog's retained native bytes.
    pub sha256: Text,
    /// Bytes in this catalog, not the other catalog or a GPML archive.
    pub bytes: u64,
    /// This catalog's retained revision.
    pub revision: Text,
    /// Source-stated human rows in this catalog.
    pub human_rows: u64,
    /// All native rows in this catalog before human filtering.
    pub total_rows: u64,
}
/// Two independently validated metadata catalogs; no catalog body in stdout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct WikiPathwaysSync {
    /// Source body bytes received in this synchronization; excludes replay.
    pub downloaded_bytes: u64,
    /// Search metadata catalog receipt.
    pub search: WikiPathwaysCatalogReceipt,
    /// Exact-get metadata catalog receipt.
    pub get: WikiPathwaysCatalogReceipt,
}

impl ResponseBody for WikiPathwaysSync {
    const SCHEMA: &'static str = "biomcp.wikipathways-sync/5";
    type Query = crate::SyncQuery;
}
