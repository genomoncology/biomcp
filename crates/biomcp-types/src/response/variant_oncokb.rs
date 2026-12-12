use crate::{Build, PageInfo, Text, VariantGet};
use serde::{Deserialize, Serialize};

/// Keyed OncoKB annotation, preserving the caller's assembly and tumor context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantOncokb {
    /// Exact genomic query sent to OncoKB.
    pub hgvsg: Text,
    /// Explicit caller assembly, checked against the response query.
    pub build: Build,
    /// Explicit caller tumor type, checked against the response query.
    pub tumor_type: Text,
    /// The knowledge base's resolved gene and alteration, data release and curation flags.
    #[serde(flatten)]
    pub variant: biodata::CuratedVariant,
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    // The page comes before the rows (0942): a reader of only the start sees the total.
    /// Disclosure bounds over the records, independent of identity paging.
    pub page: PageInfo,
    /// Source claims and text in native field order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub records: Box<[OncokbVariantRecord]>,
    /// Continue without changing identity, build, tumor context or source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<VariantGet>,
}

/// One row of the annotation: a BioData statement, citation or implication, or a window of narrative text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum OncokbVariantRecord {
    /// A complete source statement with its original label.
    Statement {
        /// Common source-attributed claim.
        statement: Box<biodata::Statement>,
    },
    /// Native non-PubMed citation, preserving source text and link.
    Citation {
        /// Reply collection BioMCP read this citation from.
        field: Box<str>,
        /// The citation's text and link.
        #[serde(flatten)]
        citation: biodata::TextCitation,
    },
    /// Native narrative, split only at checked character boundaries.
    Text {
        /// Reply field BioMCP read this narrative from.
        field: Box<str>,
        /// Character offset into this provider field.
        offset: u32,
        /// Complete number of characters in this provider field.
        total: u32,
        /// This exact text fragment, without trimming or rewriting.
        text: biodata::OncokbText,
    },
    /// A source label without a representable source protein subject.
    UnmappedLabel {
        /// Reply field BioMCP read this label from.
        field: Box<str>,
        /// Whole native classification.
        classification: biodata::Term,
        /// Native PMID citations remain available when the source subject is absent.
        #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
        citations: Box<[biodata::Pmid]>,
        /// No subject was invented.
        #[serde(default = "unmapped")]
        statement_unmapped: bool,
    },
    /// Native therapeutic, diagnostic or prognostic implication.
    Implication {
        /// Reply collection BioMCP read this implication from.
        field: Box<str>,
        /// Zero-based position in the named native response collection, not a publisher record ID.
        ordinal: u32,
        /// The implication's level, tumor type, drugs, alterations, citations and text.
        #[serde(flatten)]
        implication: Box<biodata::CuratedImplication>,
    },
}

fn unmapped() -> bool {
    true
}
