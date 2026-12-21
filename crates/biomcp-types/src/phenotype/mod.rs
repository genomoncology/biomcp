mod query;
use crate::{ComponentLabel, DiseaseAssociationItem, ResponseBody};
use biodata::{
    PhenotypeAncestor, PhenotypeCard, PhenotypeHeader, PhenotypeHierarchyLink, PhenotypeMatch,
    PhenotypeMatchMethod, PhenotypeMatchTerm, PhenotypeSynonym, PhenotypeTermStatus, PhenotypeXref,
};
#[cfg(feature = "schema")]
pub use query::PhenotypeSearchCommand;
pub use query::{
    PHENOTYPE_MATCH_MAX, PhenotypeGet, PhenotypeGroup, PhenotypeMetric, PhenotypeSearch,
    PhenotypeSearchMode, PhenotypeSection, PhenotypeSource,
};
use serde::{Deserialize, Serialize};
/// Independent source identity card and its available sections.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PhenotypeTermCard {
    /// Complete source-specific native card.
    pub term: PhenotypeCard,
    /// Sections available on this source record.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[PhenotypeSection]>,
    /// Applicable publisher component terms.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
}
impl ResponseBody for PhenotypeTermCard {
    const SCHEMA: &'static str = "biomcp.phenotype-card/7";
    type Query = PhenotypeGet;
}

page!(
    phenotype,
    PhenotypePage,
    PhenotypeHeader,
    PhenotypeSearch,
    "biomcp.phenotype-search/7",
    "Native HP search header page, without local ranking."
);
page!(
    phenotype,
    PhenotypeSynonyms,
    PhenotypeSynonym,
    PhenotypeGet,
    "biomcp.phenotype-synonyms/6",
    "Source synonym rows preserving publisher classes."
);
page!(
    phenotype,
    PhenotypeXrefs,
    PhenotypeXref,
    PhenotypeGet,
    "biomcp.phenotype-xrefs/6",
    "Source reference rows without equivalence promotion."
);
page!(
    phenotype,
    PhenotypeHierarchy,
    PhenotypeHierarchyLink,
    PhenotypeGet,
    "biomcp.phenotype-hierarchy/7",
    "Direct source hierarchy links without graph traversal."
);
page!(
    phenotype,
    PhenotypeAncestors,
    PhenotypeAncestor,
    PhenotypeGet,
    "biomcp.phenotype-ancestors/2",
    "Every ancestor of one HP term up to the ontology root, as OLS lists them, in one reply.",
    [
    /// Whether OLS marks the queried term obsolete, and the terms OLS names to replace it.
    #[serde(flatten)]
    pub status: PhenotypeTermStatus,
    ]
);
/// Monarch's ranked genes or diseases for a set of HP terms, in Monarch's order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PhenotypeMatches {
    /// Ranked rows in source order; Monarch scores them, BioMCP does not rerank.
    #[serde(default)]
    pub items: Box<[PhenotypeMatch]>,
    /// The queried HP terms with the labels Monarch matched, in caller order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub terms: Box<[PhenotypeMatchTerm]>,
    /// Monarch's own statement of how it scored the rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<PhenotypeMatchMethod>,
    /// Monarch returns at most this many ranked rows and no further pages; an entity outside them is unranked here, not absent from Monarch.
    pub source_limit: u32,
    /// What Monarch's stated search mode can leave out of the ranking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Box<str>>,
    /// Applicable publisher component terms.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
    /// Original source retrieval time, distinct from dataset release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched: Option<u64>,
}
impl ResponseBody for PhenotypeMatches {
    const SCHEMA: &'static str = "biomcp.phenotype-matches/2";
    type Query = PhenotypeSearch;
}
macro_rules! associations {
    ($name:ident, $schema:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        pub struct $name {
            /// Native association rows in source order, without deduplication.
            #[serde(default)]
            pub items: Box<[DiseaseAssociationItem]>,
            /// Publisher direct graph scope; this supplies no causal assertion.
            pub direct: bool,
            /// Applicable publisher component terms.
            #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
            pub components: Box<[ComponentLabel]>,
            /// Original source retrieval time, distinct from dataset release.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub fetched: Option<u64>,
        }
        impl ResponseBody for $name {
            const SCHEMA: &'static str = $schema;
            type Query = PhenotypeGet;
        }
    };
}
associations!(
    PhenotypeDiseases,
    "biomcp.phenotype-diseases/9",
    "Direct source disease association rows without clinical inference."
);
associations!(
    PhenotypeGenes,
    "biomcp.phenotype-genes/9",
    "Direct source human gene association rows with native taxon."
);
