use super::{CompanionDiagnosticRow, DiagnosticProductCodeCounts};
use crate::{DiagnosticGet, DiagnosticSearch, DiagnosticSection, Problem, ResponseBody};
use biodata::{GtrMethod, GtrTestId, Text, WhoIvdProduct};
use serde::{Deserialize, Serialize};

/// Small resolved GTR candidate; broad gene and condition arrays stay off the header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GtrHeader {
    /// The test version's identity, name, laboratory, method categories and specimens.
    #[serde(flatten)]
    pub test: biodata::GtrTestHeader,
    /// Distinct symbols in the native genes cell: 1 is a single-gene test, hundreds an exome-scale one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gene_count: Option<u64>,
    /// Source record URL.
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Text,
}
biodata::wire_enum! {
    /// How `--name` text sits in a GTR test name, ignoring letter case; hyphens and spaces in your text are optional; whole-word rows come first.
    GtrNameMatch {
        /// The text appears with no letter or digit touching either end.
        WholeWord => "whole-word",
        /// The text appears only inside a longer word.
        PartialWord => "partial-word"
    }
}
/// A conflict is visible once without a selected name or card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "identity_status", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum DiagnosticCandidate {
    /// Native PMA submission; supplements retain their own identity.
    PmaSubmission {
        /// Exact native submission header.
        header: DiagnosticPmaHeader,
    },
    /// Native 510(k) record.
    Clearance {
        /// Native clearance fields.
        header: DiagnosticClearance,
    },
    /// One native product recall record; repeated event numbers remain separate records.
    DeviceRecall {
        /// The recall's header, classification, product description and reason; a device name search matches the product description.
        #[serde(flatten)]
        recall: biodata::DeviceRecallSummary,
    },
    /// One matched WHO product with cells from its first matching native row.
    WhoIvd {
        /// The product's identifier and the cells of its first matching row.
        #[serde(flatten)]
        product: biodata::WhoIvdSummary,
    },
    /// One resolved native identity.
    Resolved {
        /// Compact source header.
        header: GtrHeader,
        /// Complete native relation that matched the source selector.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        matched: Option<biodata::GtrTestRelation>,
        /// How `--name` matched the test name; absent without `--name`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name_match: Option<GtrNameMatch>,
    },
    /// A native relation remains visible without a current card.
    MissingCard {
        /// Exact relation-owned test accession and version.
        id: GtrTestId,
        /// The original matched relation; no manufactured header.
        matched: biodata::GtrTestRelation,
    },
    /// Several incompatible native rows with the same exact accession/version.
    Conflict {
        /// Exact conflicting identity.
        id: GtrTestId,
        /// Explicit source identity problem; no chosen winner.
        problem: Problem,
        /// How `--name` matched any conflicting row's test name; absent without `--name`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name_match: Option<GtrNameMatch>,
    },
}
/// Exact GTR card retains native context but never embeds its broad relation lists.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(inline))]
pub struct GtrCard {
    /// Source identity header.
    pub header: GtrHeader,
    /// The version's status flags, dates, laboratory codes, certifications, address, directors and links.
    #[serde(flatten)]
    pub details: biodata::GtrTestDetails,
    /// The GTR file that `header.specimens` and the laboratory and link fields came from; absent when none is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub xml_release_url: Option<Text>,
    /// Source-supported named pages.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[DiagnosticSection]>,
}
/// Exactly one source-owned diagnostic card; conflicts have no card variant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum DiagnosticCard {
    /// Exact native medical device recall with an optional exact enforcement classification.
    DeviceRecall {
        /// The device recall record, with its fields at the card's top level.
        #[serde(flatten)]
        recall: Box<biodata::DeviceRecall>,
    },
    /// Exact resolved GTR accession/version.
    GtrTest(Box<GtrCard>),
    /// All native rows under one WHO Product ID.
    WhoIvdProduct(WhoIvdProduct),
    /// Exact native FDA base or supplement, never an application-wide inferred claim.
    PmaSubmission(DiagnosticPmaCard),
    /// Exact native 510(k) clearance, separate from PMA approval.
    Clearance(DiagnosticClearance),
}
impl ResponseBody for DiagnosticCard {
    const SCHEMA: &'static str = "biomcp.diagnostic-card/6";
    type Query = DiagnosticGet;
}
/// One bounded regulatory fragment from the exact selected native submission.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiagnosticRegulatoryFragment {
    /// Exact selected native record and its dated regulatory metadata.
    pub submission: DiagnosticPmaHeader,
    /// Native metadata for this exact record, without a duplicated whole statement.
    pub metadata: biodata::DeviceSubmissionMetadata,
    /// Native text field being continued.
    pub field: DiagnosticRegulatoryField,
    /// Fragment offset, independent of characters and supplement rows.
    pub offset: u32,
    /// Total mechanical fragments.
    pub total: u32,
    /// Complete unmodified text fragment; omitted when the source statement is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "biodata::PmaApprovalOrderText"))]
    pub text: Option<biodata::PmaApprovalOrderText>,
}
biodata::wire_enum! {
    /// Regulatory text available in this source tier.
    DiagnosticRegulatoryField { #[doc = "Native ApprovalOrderStatement spelling."] ApprovalOrderStatement => "ao_statement" }
}
biodata::wire_enum! {
    /// Meaning of the envelope's total for a source-owned diagnostic page.
    DiagnosticCountUnit {
        /// Native product recall records, without deduplication by event or harm inference.
        RecallRecords => "recall-records",
        /// Native PMA submissions or 510(k) clearances.
        DeviceSubmissions => "device-submissions",
        /// Distinct WHO Product IDs, grouping repeated code rows.
        ProductIdentities => "product-identities",
        /// Distinct exact GTR accession and version identities.
        TestIdentities => "test-identities",
        /// Native relation rows, including repeated IDs and label-only rows.
        NativeRelationRows => "native-relation-rows",
        /// Independent source list entries, without positional pairing.
        NativeMethodEntries => "native-method-entries"
    }
}

page!(
    diagnostic,
    DiagnosticPage,
    DiagnosticCandidate,
    DiagnosticSearch,
    "biomcp.diagnostic-page/8",
    "Source-ordered native diagnostic and medical-device submission candidates.",
    [
        /// Exact openFDA search expression sent for a PMA, 510(k) or device recall page; it names the field each filter matched.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_query: Option<Box<str>>,
        /// 510(k) records by product code; present only when `--aggregate product-code` was asked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub product_code_counts: Option<DiagnosticProductCodeCounts>,
    ]
);
page!(
    diagnostic,
    DiagnosticMethods,
    GtrMethod,
    DiagnosticGet,
    "biomcp.diagnostic-methods/5",
    "Independent native method entries without positional pairing."
);
page!(
    diagnostic,
    DiagnosticRegulatory,
    DiagnosticRegulatoryFragment,
    DiagnosticGet,
    "biomcp.diagnostic-regulatory/4",
    "Exact selected submission regulatory text fragments."
);
page!(
    diagnostic,
    DiagnosticSupplements,
    DiagnosticPmaHeader,
    DiagnosticGet,
    "biomcp.diagnostic-supplements/4",
    "Native supplement records retaining exact identity and independent dated decisions."
);
page!(
    diagnostic,
    DiagnosticCompanion,
    CompanionDiagnosticRow,
    DiagnosticSearch,
    "biomcp.diagnostic-companion/7",
    "Whole distinct physical companion-table rows, each cell's text stated once, with cell-owned identifiers.",
    [
    /// Immutable local snapshot revision every row of this page was read from, not a publisher row ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Box<str>>,
    ]
);
/// Compact exact PMA row identity; its native empty base cell is explicit.
// PMA and 510(k) dates stay openFDA's raw text on purpose: these rows copy openFDA's cells,
// and an explicit empty cell must stay distinct from a missing one, which a parsed date
// cannot hold. Recall dates are parsed (`PartialDate`) because recall cards carry no such
// empty-cell promise. Whether to unify them is a schema decision for the next schema cut.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiagnosticPmaHeader {
    /// The submission's application, supplement, trade name, applicant and decision.
    #[serde(flatten)]
    pub submission: biodata::DeviceSubmissionHeader,
    /// Exact source record URL.
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Text,
}
/// Selected PMA card; statement text stays behind its bounded regulatory page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(inline))]
pub struct DiagnosticPmaCard {
    /// Exact selected source header.
    pub header: DiagnosticPmaHeader,
    /// Source-supported pages for this exact base or supplement.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[DiagnosticSection]>,
}
/// Native 510(k) fields without harmonized or inferred clinical content.
// Dates stay raw text on purpose, as the PMA header's dates above say.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(inline))]
pub struct DiagnosticClearance {
    /// The clearance as openFDA states it. Its decision_description is left out when openFDA's value is "Unknown" and decision_reading is present.
    #[serde(flatten)]
    pub clearance: biodata::DeviceClearance,
    /// BioMCP's reading of a decision_code whose openFDA description does not name it, such as de-novo-granted for DENG; absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_reading: Option<DecisionReading>,
}

biodata::wire_enum! {
    /// Plain reading of a 510(k) decision code.
    DecisionReading {
        /// Decision code DENG: FDA granted a De Novo request; openFDA describes it as Unknown.
        DeNovoGranted => "de-novo-granted"
    }
}
/// FDA-published SSED text for one PMA base application.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiagnosticSummary {
    /// Mechanical document text with explicit extraction state.
    pub document: super::PdfText,
    /// Passages matching a find, in document order; the page counts passages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hits: Option<Box<[super::PdfTextHit]>>,
}
impl ResponseBody for DiagnosticSummary {
    const SCHEMA: &'static str = "biomcp.diagnostic-summary/2";
    type Query = DiagnosticGet;
}
