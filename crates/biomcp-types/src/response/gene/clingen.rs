use crate::Text;
use serde::{Deserialize, Serialize};
/// ClinGen gene validity, dosage and actionability in published source order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ClinGenGene {
    /// Outcome of the gene–disease validity source read.
    pub validity_status: crate::SourceOutcome,
    /// Outcome of the dosage sensitivity source read.
    pub dosage_status: crate::SourceOutcome,
    /// Whole gene–disease validity records in file order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub validity: Box<[biodata::ClinGenValidity]>,
    /// The gene's row in the dosage summary; its fields sit on this object.
    #[serde(flatten)]
    pub dosage: biodata::ClinGenDosage,
    /// Outcome of reading the detailed gene dosage file, when the gene has an NCBI ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dosage_evidence_status: Option<crate::SourceOutcome>,
    /// Published copy-loss score and the papers supporting it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub haploinsufficiency_evidence: Option<biodata::ClinGenGeneDosage>,
    /// Published copy-gain score and the papers supporting it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triplosensitivity_evidence: Option<biodata::ClinGenGeneDosage>,
    /// Clinical actionability summaries for single-gene requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actionability: Option<Box<ClinGenActionability>>,
}

/// ClinGen's independent adult and pediatric summaries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ClinGenActionability {
    /// Publisher's index of clinical actionability reports.
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub report_index: Text,
    /// Adult working group summary.
    pub adult: ClinGenActionabilityContext,
    /// Pediatric working group summary.
    pub pediatric: ClinGenActionabilityContext,
}

/// Result of looking up one gene in one actionability summary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ClinGenActionabilityContext {
    /// Read outcome and matching row count when available.
    pub status: crate::SourceOutcome,
    /// Matching rows in publisher order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub curations: Box<[biodata::ClinGenActionabilityRow]>,
}
