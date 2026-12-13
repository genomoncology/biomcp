mod pdf;
mod terms;
pub use pdf::{ArticlePdfResult, PdfLink, PdfSaved};
pub use terms::license_terms;
mod supplement;
use crate::{ArticleSearch, ArticleSource, Pmid};
use biodata::ArticleCitation;
use biodata::{ArticleIdentity, Doi, EuropePmcId, Pmcid, SemanticScholarId};
pub use biodata::{ArticleSentence, CitationIntent, LitVarCandidate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use supplement::{
    ArticleSupplementResult, CellFragment, SheetRow, SupplementContent, SupplementFile,
    SupplementFileKind, SupplementSheet, SupplementSheetRow, Supplements, supplement_readable,
};
/// The key of a pool row: one checked identifier, the first present of its PMID, PMCID, DOI,
/// Europe PMC ID and Semantic Scholar paper ID, so one paper keeps one key across sources.
pub fn row_key(
    pmid: Option<Pmid>,
    pmcid: Option<Pmcid>,
    doi: Option<Doi>,
    europepmc_id: Option<EuropePmcId>,
    semantic_scholar_id: Option<SemanticScholarId>,
) -> Option<ArticleIdentity> {
    let identity = if pmid.is_some() {
        ArticleIdentity::new(None, pmid, None, None, None)
    } else if pmcid.is_some() {
        ArticleIdentity::new(None, None, None, pmcid, None)
    } else if doi.is_some() {
        ArticleIdentity::new(None, None, doi, None, None)
    } else if europepmc_id.is_some() {
        ArticleIdentity::new(europepmc_id, None, None, None, None)
    } else {
        ArticleIdentity::new(None, None, None, None, semantic_scholar_id)
    };
    identity.ok()
}
/// The key of a pool row found by its PMID.
pub fn pubmed_key(pmid: Pmid) -> Option<ArticleIdentity> {
    row_key(Some(pmid), None, None, None, None)
}
/// Why article text was withheld, with a public reading destination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct WithheldArticleText {
    /// `disabled` when the use policy refuses the record's text; `unavailable`
    /// when its license could not be checked, so body text was left out.
    pub reason: crate::Reason,
    /// Public record where the caller can read the paper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<crate::Text>,
}
/// One original pool position, including a summary hole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleItem {
    /// The paper's preferred checked identifier when the provider supplies one: its PMID, else its
    /// PMCID, DOI, Europe PMC ID or Semantic Scholar paper ID, in that order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Kept whatever `--fields` names, as the earlier identifier key was.
    #[cfg_attr(
        feature = "schema",
        schemars(with = "biodata::ArticleIdentity", extend("x-kept" = true))
    )]
    pub key: Option<biodata::ArticleIdentity>,
    /// The selected PMID, retained when summary mapping fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Pmid"))]
    pub pmid: Option<Pmid>,
    /// Native one-based source positions, disclosed only for multiple sources.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub found_by: BTreeMap<ArticleSource, u32>,
    /// iCite's counts for the paper, only under citation ordering.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<biodata::ArticleCitationCounts>,
    /// The open-access flag `open_access_source` states (the two sources define open access
    /// differently; it is not a licence), and the license Europe PMC states, even when it is not
    /// open access.
    #[serde(flatten)]
    pub access: biodata::ArticleAccess,
    /// `pubmed`: in PubMed Central's open-access subset, per NCBI's filter; `europepmc`: Europe PMC's flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_access_source: Option<crate::Source>,
    /// True on a search row whose open-access flag was not checked or could not be read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_access_not_checked: bool,
    /// True on a search row whose licence was not checked; only the Europe PMC lookup reads licences.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub license_not_checked: bool,
    /// Record-owned text was not admitted under the current use policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_withheld: Option<WithheldArticleText>,
    /// First matching sentence in LitSense2 provider order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentence: Option<ArticleSentence>,
    /// The citation's intents in provider order and the provider's influential flag; absent
    /// intents were not reported, and absent influence is distinct from false.
    #[serde(flatten)]
    pub citation: biodata::CitationClassification,
    /// Record-owned license of the citing paper that supplied context text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_license: Option<biodata::License>,
    /// First citation context and the source's complete context count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexts: Option<crate::Capped<biodata::CitationContext>>,
    /// Citation metadata when accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<ArticleCitation>,
}
/// A slice of the stored article source order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticlePage {
    /// Original ordered items.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(schema_with = "search_rows"))]
    pub items: Box<[ArticleItem]>,
    /// Nearby source candidates when an exact variant was not uniquely selected.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<LitVarCandidate>,
}
impl super::ResponseBody for ArticlePage {
    const SCHEMA: &'static str = "biomcp.article-page/14";
    type Query = ArticleSearch;
}

biodata::wire_enum! {
    /// How the papers of an edge pool are ordered.
    EdgeOrder {
        /// Most-cited papers first, by iCite `counts.cited_by`; equal or missing counts keep iCite's order.
        MostCitedFirst => "most-cited-first",
        /// Semantic Scholar's own order, not sorted by BioMCP.
        SourceOrder => "source-order",
    }
}
/// A page of citing or referenced papers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleEdgePage {
    /// How the pool is ordered: iCite pools list the most-cited papers first by `counts.cited_by`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<EdgeOrder>,
    /// Papers in the fixed edge pool.
    #[serde(default)]
    pub items: Box<[ArticleEdgeItem]>,
}
impl super::ResponseBody for ArticleEdgePage {
    const SCHEMA: &'static str = "biomcp.article-edges/15";
    type Query = crate::ArticleEdges;
}

/// Stored edge item shares checked identity and hydration with search items.
pub type ArticleEdgeItem = ArticleItem;

mod evidence;
pub use evidence::{
    ArticleEvidenceResult, ArticleRecommendations, CitationContexts, CitationParagraphs,
    EvidenceContext, EvidenceNotice, EvidenceParagraph,
};

/// Fields only citation-list rows fill: Semantic Scholar's classification of one citation and
/// the citing passages with their license.
#[cfg(feature = "schema")]
const EDGE_ONLY: [&str; 5] = [
    "intents",
    "influential",
    "unlisted_intents",
    "contexts",
    "context_license",
];
/// The row schema without the fields a reply never fills.
#[cfg(feature = "schema")]
fn row_without(generator: &mut schemars::SchemaGenerator, unfilled: &[&str]) -> schemars::Schema {
    let mut schema = <ArticleItem as schemars::JsonSchema>::json_schema(generator);
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(|properties| properties.as_object_mut())
    {
        properties.retain(|name, _| !unfilled.contains(&name.as_str()));
    }
    if let Some(required) = schema
        .get_mut("required")
        .and_then(|required| required.as_array_mut())
    {
        required.retain(|name| !name.as_str().is_some_and(|name| unfilled.contains(&name)));
    }
    schema
}
/// A list of rows under a named definition, so reference pages list the row's fields.
#[cfg(feature = "schema")]
fn named_rows(
    generator: &mut schemars::SchemaGenerator,
    name: &str,
    description: &str,
    unfilled: &[&str],
) -> schemars::Schema {
    let mut row = row_without(generator, unfilled);
    row.insert("description".into(), description.into());
    generator
        .definitions_mut()
        .insert(name.into(), row.to_value());
    let path = generator.settings().definitions_path.to_string();
    let path = path.trim_start_matches('#').trim_end_matches('/');
    schemars::json_schema!({"type": "array", "items": {"$ref": format!("#{path}/{name}")}})
}
/// Search rows as the search reply offers them: no citation-list fields.
#[cfg(feature = "schema")]
fn search_rows(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    named_rows(
        generator,
        "ArticleSearchRow",
        "One search result in source order, including a summary hole; iCite counts only under citation ordering.",
        &EDGE_ONLY,
    )
}
/// Recommendation rows: Semantic Scholar recommends without iCite counts or citation-list fields.
#[cfg(feature = "schema")]
fn recommendation_rows(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut unfilled = EDGE_ONLY.to_vec();
    unfilled.push("counts");
    named_rows(
        generator,
        "ArticleRecommendationRow",
        "One recommended paper in provider order, including a summary hole.",
        &unfilled,
    )
}
