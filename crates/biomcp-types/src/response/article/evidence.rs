use crate::{Capped, License, Section};
use serde::{Deserialize, Serialize};
/// One advancing piece of an original source citation context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct EvidenceContext {
    /// One-based original source context position.
    pub position: u32,
    /// Unicode character position within that context.
    pub character_offset: u32,
    /// Whole context, or an exact advancing fragment when the context exceeds a page.
    #[cfg_attr(feature = "schema", schemars(with = "Box<str>", length(min = 1)))]
    pub text: biodata::CitationContext,
}
/// One source paragraph fragment with its own exact outline location.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = fragment_schema))]
pub struct EvidenceParagraph {
    /// One-based original body paragraph position.
    pub position: u32,
    /// Exact semantic outline part.
    pub part: u32,
    /// Unicode character position within the original paragraph.
    pub character_offset: u32,
    /// The fragment's Markdown, an exact slice of the paragraph as the article writes it; the
    /// paragraph's reference labels are not repeated here.
    #[serde(flatten)]
    pub paragraph: biodata::ArticleParagraph,
}
/// A fragment states only its `markdown`, never empty, and never lists reference labels.
#[cfg(feature = "schema")]
fn fragment_schema(schema: &mut schemars::Schema) {
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(|properties| properties.as_object_mut())
    {
        properties.remove("references");
        properties.insert(
            "markdown".into(),
            schemars::json_schema!({
                "description": "Preserved source Markdown.",
                "type": "string",
                "minLength": 1,
                "format": "markdown"
            })
            .to_value(),
        );
    }
}
biodata::wire_enum! {
    /// Source explanations for empty or unresolved article evidence.
    EvidenceNotice {
        /// Terminal graph scan found no matching reference.
        NotInReferences => "not-in-references",
        /// The matching reference reports no contexts.
        NoContexts => "no-contexts",
        /// An unreadable reference identity could match the cited paper.
        UnresolvedReference => "unresolved-reference",
        /// The source reports no recommendations.
        NoRecommendations => "no-recommendations",
    }
}
/// Source edge metadata and a bounded advancing context page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CitationContexts {
    /// Record-owned license of the citing paper when independently checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
    /// The edge remains present when its text cannot be returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_withheld: Option<crate::WithheldArticleText>,
    /// Every context remains accessible through the advancing step.
    pub contexts: Capped<EvidenceContext>,
    /// Completion means a terminal source page was reached.
    pub complete: bool,
    /// Native next source offset when a scan is incomplete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_cursor: Option<u32>,
    /// Source-reported citation intents, unlisted reasons as spelled, and the influential flag;
    /// a missing flag is distinct from false.
    #[serde(flatten)]
    pub citation: biodata::CitationClassification,
    /// Why the graph found no contexts or could not resolve the reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<EvidenceNotice>,
}
/// Exact JATS reference paragraphs independent of the graph result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CitationParagraphs {
    /// Original publisher license category.
    pub license: License,
    /// Original paragraph fragments and complete fragment count.
    pub paragraphs: Capped<EvidenceParagraph>,
}
/// Independent graph and optional open-text evidence parts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleEvidenceResult {
    /// Source-reported citation contexts.
    pub semantic_scholar: Section<CitationContexts>,
    /// The citing paper's own explicit reference paragraphs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulltext: Option<Section<CitationParagraphs>>,
}
impl super::super::ResponseBody for ArticleEvidenceResult {
    const SCHEMA: &'static str = "biomcp.article-evidence/8";
    type Query = crate::ArticleEvidence;
}
/// Source-native recommendation page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleRecommendations {
    /// Papers in provider order, without a local topic filter.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(schema_with = "super::recommendation_rows")
    )]
    pub items: Box<[crate::ArticleItem]>,
    /// Provider's default pool, stated without a clinical relevance claim.
    pub scope: Box<str>,
    /// Successful zero-result explanation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<EvidenceNotice>,
}
impl super::super::ResponseBody for ArticleRecommendations {
    const SCHEMA: &'static str = "biomcp.article-recommendations/13";
    type Query = crate::ArticleRecommend;
}
