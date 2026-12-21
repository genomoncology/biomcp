use crate::{Capped, Section};
pub use biodata::{AnnotatedEntity, AnnotationKind, ArticleCitationCounts, ArticleTldr};
use serde::{Deserialize, Serialize};
/// Capped entity annotations and the distinct total.
pub type Annotations = Capped<AnnotatedEntity>;
/// Landed article sections with independent source states.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleSections {
    /// Publisher PDF link; no file is downloaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf: Option<Section<crate::PdfLink>>,
    /// Index terms from the card's own EFetch citation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexing: Option<Section<biodata::ArticleIndexing<Capped<biodata::Affiliation>>>>,
    /// JATS supplementary files confirmed by the bucket record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplements: Option<Section<crate::Supplements>>,
    /// Licensed PMC body outline; license_terms says what the license allows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulltext: Option<Section<crate::FullText>>,
    /// Machine-written Semantic Scholar summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tldr: Option<Section<ArticleTldr>>,
    /// Citation counts from NIH iCite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citations: Option<Section<ArticleCitationCounts>>,
    /// Normalized PubTator3 entities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Section<Annotations>>,
}
