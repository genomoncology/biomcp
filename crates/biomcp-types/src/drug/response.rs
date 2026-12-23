use super::{DrugGet, DrugHeader, DrugSearch, DrugSection};
use crate::{ResponseBody, Section, Step};
use biodata::{
    DrugIdentityRelation, DrugInteractionClaim, DrugLabelReference, DrugRecordDetails,
    DrugTargetRelation, PartialDate, Text,
};
use serde::{Deserialize, Serialize};
/// Exact source identity and explicit native links; deeper facts require named sections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCard {
    /// Selected source-native identity.
    pub header: DrugHeader,
    /// The record's names by kind, revision and update date, as its source states them. In memory
    /// `alternate_names` keeps every other name in the source's order and the typed lists repeat
    /// theirs; the reply lists each name once (see `partitioned`).
    #[serde(flatten, serialize_with = "partitioned")]
    pub details: DrugRecordDetails,
    /// Revision BioMCP computed for the downloaded file it read, `sha256:` and the file's digest,
    /// for a publisher that states no version; never a version the publisher states.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_revision: Option<Text>,
    /// Explicit source cross-references with their native relation and provenance.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub cross_references: Box<[DrugIdentityRelation]>,
    /// Explicit native parent links.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub parents: Box<[DrugIdentityRelation]>,
    /// Explicit native product links.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub products: Box<[DrugIdentityRelation]>,
    /// Explicit native formulation links.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub formulations: Box<[DrugIdentityRelation]>,
    /// Actual retrieval date, separate from source publication or update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved: Option<PartialDate>,
    /// Only disclosures available for this selected source identity.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub available_sections: Box<[DrugSection]>,
    /// Typed actions preserving exact source and identity.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub next: Box<[Step]>,
}
/// Write a card's names partitioned by kind: each name once, as official, else brand, else code,
/// else among the other names, as `DrugRecordDetails` describes them. In memory the
/// other names keep every name in the source's order, which BioMCP's name matching reads.
fn partitioned<S: serde::Serializer>(
    details: &DrugRecordDetails,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    details.clone().partitioned().serialize(serializer)
}
impl std::ops::Deref for DrugCard {
    type Target = DrugRecordDetails;
    fn deref(&self) -> &DrugRecordDetails {
        &self.details
    }
}
impl std::ops::DerefMut for DrugCard {
    fn deref_mut(&mut self) -> &mut DrugRecordDetails {
        &mut self.details
    }
}
/// A single source candidate page in native order, without selecting the first hit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugPage {
    // Totals come before the rows (0939): an agent that reads only the start of a long reply
    // sees that the rows are one page of more.
    /// Native total when supplied; absent remains unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Labels carrying a requested application type when `--application-type` also kept labels
    /// with no application numbers in openFDA; omitted otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_type_matched: Option<u64>,
    /// Matching labels whose openFDA record states no application numbers, listed after the
    /// confirmed rows under `--application-type`; omitted when none matched or no filter was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_type_not_stated: Option<u64>,
    /// Native candidates, preserving their separate identity levels.
    #[serde(default)]
    pub items: Box<[DrugHeader]>,
}
/// One bounded native row page, without fabricating an unknown total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
#[cfg_attr(feature = "schema", schemars(rename = "DrugRecords_{T}"))]
pub struct DrugRecords<T> {
    // Offset, total and truncation come before the rows (0937): an agent that reads only the
    // start of a long reply sees that the rows are one page of more.
    /// Source row offset.
    pub offset: u32,
    /// Native total only when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Native source truncation indicator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    /// Native source rows in order.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub records: Box<[T]>,
    /// Dataset release as the publisher numbers it, and its release date when stated.
    #[serde(flatten)]
    pub release: biodata::SourceRelease,
    /// Revision BioMCP computed for the downloaded file it read, `sha256:` and the file's digest,
    /// for a publisher that states no version; never a version the publisher states.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_revision: Option<Text>,
    /// Actual retrieval date, never substituted for source revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved: Option<PartialDate>,
}
/// One slice of a native label array element, partitioning the page's unchanged text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelFragment {
    /// Zero-based native array element; empty elements have a zero-character fragment.
    pub source_part: u32,
    /// Unicode scalar offset inside that original array element.
    pub source_offset: u32,
    /// Consecutive Unicode scalars consumed from the page text for this fragment.
    pub characters: u32,
}
/// A mechanical continuation of one native label heading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelText {
    /// Exact source label set and revision.
    pub label: DrugLabelReference,
    /// Exact native label heading.
    #[serde(flatten)]
    pub heading: biodata::DrugLabelHeading,
    /// Fragments of this section after this reply; absent when this reply ends the section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<u64>,
    /// Original text slice, preserving whitespace and wording.
    pub text: biodata::DrugLabelWording,
    /// Present on a phrase search. The full section text and fragment page are omitted from the search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<super::DrugLabelMatches>,
    /// Original source reply retrieval date; absent for legacy captures without a timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieved: Option<PartialDate>,
    /// Native array boundaries; consume the flat text in this order without separators.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub fragments: Box<[DrugLabelFragment]>,
    /// Zero-based bounded text fragment offset; section_limit is a maximum fragment count.
    pub offset: u32,
    /// Total bounded text fragments, including fragments for empty native array elements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
}
/// One explicit native label heading and text continuation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabel {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// Whether the label that was read has a boxed warning, in one plain sentence; says so when
    /// the reply can't tell. It never speaks for the drug's other labels. Present when the reply
    /// lists the label's sections, or was asked for the boxed warning and has no text for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boxed_warning_notice: Option<Text>,
    /// How to read one of those sections, which requested section the label lacks, or why a section returned no text in this reply.
    // Serialized before the section list so a reader that stops early still sees it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
    /// The label's own recent major changes section text, when it has one, so a reader sees
    /// what changed lately without asking for it; and its section names. In an all-section
    /// phrase search, the section names are the other matching sections.
    #[serde(flatten)]
    pub outline: biodata::DrugLabelOutline,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub label: Section<DrugLabelText>,
}
/// Native target and mechanism relations, without a clinical indication inference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugTargets {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub targets: Section<DrugRecords<DrugTargetRelation>>,
}
/// Native FDA events beside phase facts, without an indication-level assertion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugRegulatoryContext {
    /// False: the indication claims and FDA events have not been linked.
    pub indications_linked: bool,
    /// Plain statement of the name-only relationship and independent source facts.
    pub notice: Box<str>,
    /// Native FDA application count for the drug-name lookup.
    pub total_applications: u64,
    /// Source-owned application identities, products and dated submission events.
    pub applications: Box<[DrugApprovals]>,
}
/// Complete CIViC therapy/profile context with independent native claim continuations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCivic {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub civic: Section<super::DrugCivicStreams>,
}
/// Explicit native application/product history without a global approval flag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugApprovals {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// Native products, filtered only by an explicit product number; independent of submissions.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub products: Box<[super::DrugFdaProduct]>,
    /// Native FDA dataset last_updated date, independent of submission dates and retrieval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub approvals: Section<DrugRecords<super::DrugFdaSubmission>>,
    /// Presentation order of application submissions, without interpreting their statuses.
    pub order: Box<str>,
}
impl DrugApprovals {
    /// Shared order descriptor for every approvals page.
    pub const ORDER: &'static str =
        "submission status date descending, then submission number descending; missing dates last";
}
/// Source-scoped regulator events preserving date roles and original status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugRegulatory {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// The source-specific contents of the regulatory section.
    #[serde(flatten)]
    pub part: super::DrugRegulatoryPart,
}
/// Native DDInter partner rows and levels without invented management text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugInteractions {
    /// Selected native identity, checked independently of section facts.
    pub identity: DrugHeader,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub interactions: Section<DrugRecords<DrugInteractionClaim>>,
    /// DDInter identities the requested partner names; empty when DDInter's files name no such drug.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub partners: Box<[DrugHeader]>,
    /// What DDInter's files hold: a level per listed pair and no management text; and, for a
    /// partner, whether DDInter names that drug at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
    /// Pairs per DDInter level across every listed pair, not only this page; most severe first.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub levels: Box<[DrugLevelCount]>,
}
/// How many listed pairs carry one DDInter level.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLevelCount {
    /// DDInter's level as published; omitted for pairs whose row gives none.
    #[serde(flatten)]
    pub level: biodata::DrugInteractionLevel,
    /// Listed pairs with this level.
    pub count: u64,
}
impl ResponseBody for DrugPage {
    const SCHEMA: &'static str = "biomcp.drug-page/9";
    type Query = DrugSearch;
}
impl ResponseBody for DrugCard {
    const SCHEMA: &'static str = "biomcp.drug-card/9";
    type Query = DrugGet;
}
impl ResponseBody for DrugLabel {
    const SCHEMA: &'static str = "biomcp.drug-label/9";
    type Query = DrugGet;
}
impl ResponseBody for DrugTargets {
    const SCHEMA: &'static str = "biomcp.drug-targets/10";
    type Query = DrugGet;
}
impl ResponseBody for DrugCivic {
    const SCHEMA: &'static str = "biomcp.drug-civic/15";
    type Query = DrugGet;
}
impl ResponseBody for DrugApprovals {
    const SCHEMA: &'static str = "biomcp.drug-approvals/10";
    type Query = DrugGet;
}
impl ResponseBody for DrugRegulatory {
    const SCHEMA: &'static str = "biomcp.drug-regulatory/9";
    type Query = DrugGet;
}
impl ResponseBody for DrugInteractions {
    const SCHEMA: &'static str = "biomcp.drug-interactions/10";
    type Query = DrugGet;
}

/// A mechanical page of the selected document's complete checked native links.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugXrefs {
    /// Exact source-selected identity, without choosing any linked product.
    pub identity: DrugHeader,
    /// Native links with an exact link count, original version and retrieval date.
    pub xrefs: Section<DrugRecords<DrugIdentityRelation>>,
}
impl ResponseBody for DrugXrefs {
    const SCHEMA: &'static str = "biomcp.drug-xrefs/7";
    type Query = DrugGet;
}

/// Exact source name choice; brand before generic, FDA application then earliest approval, labels by holder then indications, else source order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugNameResolution {
    /// Original complete name matched case-insensitively.
    pub input: Text,
    /// Name basis selected after demoting a brand identical to its own ingredient.
    pub basis: super::DrugNameMatch,
    /// Applied ambiguity ordering, emitted only from fixed nonempty rule text.
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pub ranking: Box<str>,
    /// Distinct exact-name source records found among the rows read, including the selected record; MyChem reads at most 250 rows.
    pub total: u64,
    /// Which record was chosen and why: label names, and CIViC names listed under several therapies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Option<Text>"))]
    pub reason: Option<Box<str>>,
    /// Up to five other exact records as ready get commands.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub alternatives: Box<[Step]>,
}
