use crate::{ArticleText, License, Pmcid, Text};
use biodata::{ArticleBodyExcerpt, ArticleBodyPart};
use serde::{Deserialize, Serialize};
/// One independently readable bounded part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TextPart {
    /// One-based reader selector.
    pub number: u32,
    /// The source section's title or table's label, and whether the part is a section or a table.
    #[serde(flatten)]
    pub part: ArticleBodyPart,
    /// Compact serialized text bytes divided by four, rounded up.
    pub tokens: u32,
}
pub use biodata::{FigureCaption, PmcRecordVersion};
/// Bucket license and body outline; processing version is not publication chronology.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FullText {
    /// Selected bucket license.
    pub license: License,
    /// What `license` allows, in plain words from the Creative Commons deed or PMC's Copyright Notice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_terms: Option<Text>,
    /// The highest processing version of the record read, and whether it is an author manuscript.
    #[serde(flatten)]
    pub version: PmcRecordVersion,
    /// Bounded body parts in reading order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub parts: Box<[TextPart]>,
    /// Source figure captions in document order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub figures: Box<[FigureCaption]>,
}
/// One matching paragraph or table row, split when necessary to fit the text budget.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TextHit {
    /// Outline part containing this text.
    pub part: u32,
    /// Whole bounded source row, with its section ancestry in source order.
    #[serde(flatten)]
    pub excerpt: ArticleBodyExcerpt,
}
/// Body text response; the envelope supplies advancing reader steps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleTextResult {
    /// Explain a withheld body and provide the public reading destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_withheld: Option<crate::WithheldArticleText>,
    /// Requested PMC record when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmcid: Option<Pmcid>,
    /// Explicit section outcome including not applicable and not open.
    pub content: crate::Section<TextContent>,
}
/// One bounded part or matching rows with the bucket license.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TextContent {
    /// Source URL for an explicit save, including refused destinations.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Option<Text>,
    /// Explicit save receipt, absent for reader views.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved: Option<ArticleSaved>,
    /// Literal protein change spellings searched by an explicit variant selector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forms: Option<[String; 4]>,
    /// Bucket license.
    pub license: License,
    /// The processing version of the record read, and whether it is an author manuscript.
    #[serde(flatten)]
    pub version: PmcRecordVersion,
    /// Scope of returned source text.
    pub scope: Text,
    /// Part number for a direct part selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<u32>,
    /// Total number of ordered text parts in this article.
    pub total_parts: u32,
    /// Bounded body text and its section ancestry, for a direct part selection.
    #[serde(flatten)]
    pub excerpt: Option<ArticleBodyExcerpt>,
    /// Matching source rows for a find selection.
    #[serde(skip_serializing_if = "biodata::absent_or_empty")]
    pub hits: Option<Box<[TextHit]>>,
    /// Explicit absence of matching text from the returned search page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_message: Option<String>,
}
impl super::ResponseBody for ArticleTextResult {
    const SCHEMA: &'static str = "biomcp.article-text/10";
    type Query = ArticleText;
}

/// Explicit saved article file, owned by the caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleSaved {
    /// Absolute caller destination.
    pub path: Text,
    /// Exact byte count.
    pub bytes: u64,
    /// SHA-256 of the saved bytes.
    pub sha256: Text,
    /// Source URL for the original material.
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Text,
    /// Number of ordered text parts; absent for original supplement bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<u32>,
}
