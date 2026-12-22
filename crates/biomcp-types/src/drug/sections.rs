//! Several named drug sections read in one call: the drug once, then one part per section.
use super::{
    DrugApprovals, DrugCivic, DrugCivicStreams, DrugFdaProduct, DrugFdaSubmission, DrugGet,
    DrugHeader, DrugIndications, DrugIndicationsPart, DrugInteractions, DrugLabel,
    DrugLabelHistory, DrugLabelText, DrugLevelCount, DrugRecords, DrugRegulatory,
    DrugRegulatoryContext, DrugTargets, DrugXrefs, LabelHistorySection, LabelVersion,
    LabelVersionMatch, LabelVersionSummary,
};
use crate::{CacheProblem, PageInfo, Problem, ResponseBody, Section, SourceOutcome, Status, Step};
use biodata::{
    AuthorizationEvent, DrugIdentityRelation, DrugInteractionClaim, DrugTargetRelation, Text,
};
use serde::{Deserialize, Serialize};

/// Several sections of one drug or a current-label batch, one part per requested heading.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugSections {
    /// The first identity read, with its name lookup when requested; absent when no part found a record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<DrugHeader>,
    /// Parts in the caller's order.
    pub parts: Box<[DrugSectionPart]>,
}

/// One requested section, named by `section`, and what a call for it alone answers in `reply`,
/// less the drug identity the reply states once.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "section", content = "reply", rename_all = "kebab-case")]
pub enum DrugSectionPart {
    /// Cross-references.
    Xrefs(Box<DrugSectionReply<DrugXrefsPart>>),
    /// Targets.
    Targets(Box<DrugSectionReply<DrugTargetsPart>>),
    /// Indications.
    Indications(Box<DrugSectionReply<DrugIndicationsPart>>),
    /// CIViC context.
    Civic(Box<DrugSectionReply<DrugCivicPart>>),
    /// One label heading.
    Label(Box<DrugSectionReply<DrugLabelPart>>),
    /// Approvals.
    Approvals(Box<DrugSectionReply<DrugApprovalsPart>>),
    /// Label history.
    LabelHistory(Box<DrugSectionReply<DrugLabelHistoryPart>>),
    /// Regulator events.
    Regulatory(Box<DrugSectionReply<DrugRegulatoryPart>>),
    /// Interactions.
    Interactions(Box<DrugSectionReply<DrugInteractionsPart>>),
}

/// One part's own outcome, paging and next calls.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(bound(deserialize = "B: Deserialize<'de>"))]
#[cfg_attr(feature = "schema", schemars(rename = "DrugSectionReply_{B}"))]
pub struct DrugSectionReply<B> {
    /// The requested SPL set ID for this part of a label batch, even when unread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Text>,
    /// This part's outcome.
    pub status: Status,
    /// Bounded local cache failure, independent of provider outcomes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_error: Option<CacheProblem>,
    /// The drug this part describes, only when it differs from the reply's identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<DrugHeader>,
    // The page comes before the result (0939): an agent that reads only the start of a long
    // reply sees that the rows are one page of more.
    /// Section page metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageInfo>,
    /// Answer when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<B>,
    /// Sources actually asked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceOutcome>,
    /// Rejected source fields.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<Problem>,
    /// Available next commands for this part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<Step>,
}

/// Cross-references without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugXrefsPart {
    /// Native links with an exact link count, original version and retrieval date.
    pub xrefs: Section<DrugRecords<DrugIdentityRelation>>,
}
/// Targets without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugTargetsPart {
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub targets: Section<DrugRecords<DrugTargetRelation>>,
}
/// CIViC context without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCivicPart {
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub civic: Section<DrugCivicStreams>,
}
/// One label heading without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelPart {
    /// The requested label heading, as given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_section: Option<Text>,
    /// Whether the label that was read has a boxed warning, in one plain sentence; says so when
    /// the reply can't tell. It never speaks for the drug's other labels. Present when the reply
    /// lists the label's sections, or was asked for the boxed warning and has no text for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boxed_warning_notice: Option<Text>,
    /// The label's own recent major changes, given once, in the first label part, and its section
    /// names; in an all-section phrase search, the names list other matching sections.
    #[serde(flatten)]
    pub outline: biodata::DrugLabelOutline,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub label: Section<DrugLabelText>,
    /// How to read one of those sections, which requested section the label lacks, or why a section returned no text in this reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
}
/// Approvals without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugApprovalsPart {
    /// Native products, filtered only by an explicit product number; independent of submissions.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub products: Box<[DrugFdaProduct]>,
    /// Native FDA dataset last_updated date, independent of submission dates and retrieval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub approvals: Section<DrugRecords<DrugFdaSubmission>>,
    /// Presentation order of application submissions, without interpreting their statuses.
    pub order: Box<str>,
}
/// Label history without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelHistoryPart {
    /// The section searched, or requested when listing versions; omitted when listing all versions
    /// or searching every supported section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "LabelHistorySection"))]
    pub section: Option<LabelHistorySection>,
    /// What the versions read establish about when the text appeared, or a summary of listed versions.
    pub answer: Text,
    /// How versions were chosen, and the assumption the answer rests on when it rests on one.
    pub method: Text,
    /// Label versions listed for the application: one per distinct label PDF when searching, or
    /// total Drugs@FDA and DailyMed versions when listing.
    pub versions: u32,
    /// The earliest confirmed match read, if the reply can establish one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<LabelVersionMatch>,
    /// The latest version before `first` whose section was read and holds no searched text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<LabelVersion>,
    /// True when any version older than `first` was unreadable or unopened.
    /// The first appearance could be earlier than `first`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_or_before: bool,
    /// Versions this call never opened. An unopened version leaves the answer open if it
    /// precedes the earliest match or if no match was found.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub not_opened: u32,
    /// True when the call stopped at its read bound or time limit before the search finished;
    /// the reply's next step continues with `--every-version` and `--section-offset`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stopped: bool,
    /// Every version opened, oldest first, with what reading it found; omitted when no label PDFs
    /// were opened.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub read: Box<[LabelVersion]>,
    /// Label versions listed newest first without opening label PDFs, when `--find` is omitted.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub history: Box<[LabelVersionSummary]>,
    /// Sections searched or requested when multiple sections are selected, or all supported
    /// sections when `--find` is given without `--label-section`.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[LabelHistorySection]>,
}
fn is_zero(value: &u32) -> bool {
    *value == 0
}
/// EMA regulatory flags as stated in EMA's medicines file (`Yes` as `true`, `No` as `false`).
/// Any flag EMA leaves empty is omitted (not stated, not `false`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct EmaRegulatoryFlags {
    /// EMA `conditional_approval`: conditional marketing authorisation (or positive opinion for one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conditional_approval: Option<bool>,
    /// EMA `orphan_medicine`: designated orphan medicine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orphan_medicine: Option<bool>,
    /// EMA `prime_priority_medicine`: PRIME (Priority Medicines) scheme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prime_priority_medicine: Option<bool>,
    /// EMA `accelerated_assessment`: accelerated assessment procedure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accelerated_assessment: Option<bool>,
    /// EMA `exceptional_circumstances`: marketing authorisation under exceptional circumstances.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exceptional_circumstances: Option<bool>,
    /// EMA `additional_monitoring`: subject to additional monitoring.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_monitoring: Option<bool>,
    /// EMA `advanced_therapy`: advanced therapy medicinal product (ATMP).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advanced_therapy: Option<bool>,
    /// EMA `biosimilar`: biosimilar medicine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biosimilar: Option<bool>,
    /// EMA `generic`: generic medicine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic: Option<bool>,
    /// EMA `patient_safety`: patient safety flag as published by EMA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patient_safety: Option<bool>,
}

impl EmaRegulatoryFlags {
    /// Whether EMA left every flag empty or absent.
    pub fn is_empty(&self) -> bool {
        self.conditional_approval.is_none()
            && self.orphan_medicine.is_none()
            && self.prime_priority_medicine.is_none()
            && self.accelerated_assessment.is_none()
            && self.exceptional_circumstances.is_none()
            && self.additional_monitoring.is_none()
            && self.advanced_therapy.is_none()
            && self.biosimilar.is_none()
            && self.generic.is_none()
            && self.patient_safety.is_none()
    }
}

/// Regulator events without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugRegulatoryPart {
    /// EMA medicine events. Each indication is the publisher's web summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory: Option<Section<DrugRecords<AuthorizationEvent>>>,
    /// EMA regulatory flags as stated in EMA's medicines file; omitted when EMA leaves every flag empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<EmaRegulatoryFlags>,
    /// Disease or therapeutic area MeSH headings stated by EMA (`therapeutic_area_mesh`).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub therapeutic_areas: Box<[Text]>,
    /// Human ATC codes stated by EMA (`atc_code_human`).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub atc_codes: Box<[Text]>,
    /// Human pharmacotherapeutic groups stated by EMA (`pharmacotherapeutic_group_human`).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub pharmacotherapeutic_groups: Box<[Text]>,
    /// The publisher's description of each date role.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub date_roles: Box<[biodata::AuthorizationDateRole]>,
    /// FDA lookup state and application facts for an Open Targets drug name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regulatory_context: Option<Section<DrugRegulatoryContext>>,
}
/// Interactions without the identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugInteractionsPart {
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

/// A section reply body that splits into the drug identity and the rest.
pub trait DrugSectionBody {
    /// The body without its identity.
    type Part;
    /// Split the identity from the rest; `query` names the label heading for label parts.
    fn split(self, query: &DrugGet) -> (DrugHeader, Self::Part);
}
// Each split destructures the whole body, so a field added to a section reply cannot be
// dropped from its part unnoticed.
impl DrugSectionBody for DrugXrefs {
    type Part = DrugXrefsPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self { identity, xrefs } = self;
        (identity, DrugXrefsPart { xrefs })
    }
}
impl DrugSectionBody for DrugTargets {
    type Part = DrugTargetsPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self { identity, targets } = self;
        (identity, DrugTargetsPart { targets })
    }
}
impl DrugSectionBody for DrugIndications {
    type Part = DrugIndicationsPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        (self.identity, self.part)
    }
}
impl DrugSectionBody for DrugCivic {
    type Part = DrugCivicPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self { identity, civic } = self;
        (identity, DrugCivicPart { civic })
    }
}
impl DrugSectionBody for DrugLabel {
    type Part = DrugLabelPart;
    fn split(self, query: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self {
            identity,
            boxed_warning_notice,
            hint,
            outline,
            label,
        } = self;
        (
            identity,
            DrugLabelPart {
                label_section: query.label_section().cloned(),
                boxed_warning_notice,
                outline,
                label,
                hint,
            },
        )
    }
}
impl DrugSectionBody for DrugApprovals {
    type Part = DrugApprovalsPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self {
            identity,
            products,
            source_updated,
            approvals,
            order,
        } = self;
        (
            identity,
            DrugApprovalsPart {
                products,
                source_updated,
                approvals,
                order,
            },
        )
    }
}
impl DrugSectionBody for DrugLabelHistory {
    type Part = DrugLabelHistoryPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self {
            identity,
            section,
            answer,
            method,
            versions,
            first,
            before,
            on_or_before,
            not_opened,
            stopped,
            read,
            history,
            sections,
        } = self;
        (
            identity,
            DrugLabelHistoryPart {
                section,
                answer,
                method,
                versions,
                first,
                before,
                on_or_before,
                not_opened,
                stopped,
                read,
                history,
                sections,
            },
        )
    }
}
impl DrugSectionBody for DrugRegulatory {
    type Part = DrugRegulatoryPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        (self.identity, self.part)
    }
}
impl DrugSectionBody for DrugInteractions {
    type Part = DrugInteractionsPart;
    fn split(self, _: &DrugGet) -> (DrugHeader, Self::Part) {
        let Self {
            identity,
            interactions,
            partners,
            hint,
            levels,
        } = self;
        (
            identity,
            DrugInteractionsPart {
                interactions,
                partners,
                hint,
                levels,
            },
        )
    }
}

impl ResponseBody for DrugSections {
    const SCHEMA: &'static str = "biomcp.drug-sections/6";
    type Query = DrugGet;
}
