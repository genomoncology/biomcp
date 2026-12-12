pub use biodata::WithdrawnGene;
use biodata::{Gene, GeneMatch, GeneSearchRow, GeneSymbol, HgncId};
use serde::{Deserialize, Serialize};
// Holds only BioData's match, to keep the published `biomcp.gene-match/2` contract; replies hold
// `GeneMatch` itself. Remove it at that contract's next major version.
/// A source-stated match, preserving the text that matched.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Match {
    /// How the source matched the input, and the source text that matched.
    #[serde(flatten)]
    pub matched: GeneMatch,
}
/// Enough gene identity to choose a search result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GeneHeader {
    /// HGNC's values for the row, as BioData states them.
    #[serde(flatten)]
    pub gene: GeneSearchRow,
    /// Match information when this header answers an input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#match: Option<GeneMatch>,
}
/// The identity retained when reading a gene section alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GeneIdentity {
    /// HGNC identifier.
    pub hgnc_id: HgncId,
    /// Source-preserved symbol.
    pub symbol: GeneSymbol,
}
/// Resolution outcomes preserve ambiguity and withdrawn identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "resolution", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum GeneResolution {
    /// One resolved identity and its source match.
    Resolved {
        /// The whole gene entity.
        gene: Box<Gene>,
        /// How the source matched the input.
        r#match: GeneMatch,
    },
    /// One resolved identity in a section-only read.
    ResolvedIdentity {
        /// Resolved HGNC identity.
        gene: GeneIdentity,
        /// How the source matched the input.
        r#match: GeneMatch,
    },
    /// Every candidate, with no silent selection.
    Ambiguous {
        /// Ordered candidates supplied by the resolver.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        candidates: Box<[GeneHeader]>,
    },
    /// Several withdrawn records share the requested symbol.
    AmbiguousWithdrawn {
        /// Candidate withdrawn records in HGNC identifier order.
        candidates: Box<[WithdrawnGene]>,
    },
    /// The original withdrawn identity, its stated HGNC status and stated successors.
    Withdrawn {
        /// HGNC's withdrawn record, as BioData states it.
        #[serde(flatten)]
        record: WithdrawnGene,
    },
    /// No source identity matched.
    NotFound {},
}
