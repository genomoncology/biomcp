//! NCI trial sections hold shared trial records; BioMCP adds paging and record positions.
use crate::{Section, TrialRecords};
use serde::{Deserialize, Serialize};
/// Independently paged native collections from one immutable source record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialSections {
    /// Complete native summary with character continuations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<Section<NciTextPage>>,
    /// Source criteria and structured eligibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eligibility: Option<Section<NciEligibilityPage>>,
    /// Outcomes in BioMCP's shared trial fields, each keeping the registry's own collection code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcomes: Option<Section<TrialRecords<biodata::TrialCodedOutcome>>>,
    /// Arm headers and their attached intervention records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arms: Option<Section<TrialRecords<NciArmRecord>>>,
    /// Every source disease concept in unchanged order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diseases: Option<Section<TrialRecords<biodata::TrialDisease>>>,
}
/// Native eligibility fields and whole unclassified criteria.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciEligibilityPage {
    /// Source structured bounds and sex, without interpretation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured: Option<biodata::TrialStructuredEligibility>,
    /// Whole source criteria in original order.
    pub unstructured: TrialRecords<biodata::TrialCriterion>,
}
/// A record position preserves every arm/intervention relationship without invented identity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "record", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum NciArmRecord {
    /// Original arm header, followed by its intervention rows.
    Arm {
        /// Zero-based original arm position.
        arm_index: u32,
        /// Source arm header.
        data: biodata::TrialCodedArm,
    },
    /// Original intervention and its unchanged parent position.
    Intervention {
        /// Zero-based parent arm position.
        arm_index: u32,
        /// Zero-based position inside that arm.
        index: u32,
        /// Source intervention fields.
        data: biodata::TrialInterventionConcept,
    },
}

/// Exact source text fragment with an honest original character count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTextPage {
    /// Checked request for the next original characters, absent when complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuation: Option<crate::TrialGet>,
    /// Original source fragment, including whitespace.
    pub text: biodata::NciTrialText,
    /// Original Unicode scalar position.
    pub offset: u32,
    /// Complete source length in Unicode scalar values.
    pub total_characters: u32,
}
