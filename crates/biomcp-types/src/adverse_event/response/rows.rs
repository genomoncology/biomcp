use biodata::{FaersDrug, FaersReaction, MaudeDevice, MaudeNarrative};
use serde::{Deserialize, Serialize};
/// Lengths of present native harmonized lists; missing stays absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventIdentityCounts {
    /// Actual native unii list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unii: Option<u32>,
    /// Actual native rxcui list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rxcui: Option<u32>,
    /// Actual native product_ndc list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_ndc: Option<u32>,
    /// Actual native package_ndc list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_ndc: Option<u32>,
    /// Actual native spl_id list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spl_id: Option<u32>,
    /// Actual native spl_set_id list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spl_set_id: Option<u32>,
    /// Actual native application_number list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_number: Option<u32>,
}
/// One absolute native drug row without its unbounded identifier arrays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventDrug {
    /// Absolute native array index.
    pub index: u32,
    /// The source drug row; its identifier lists stay behind named pages.
    #[serde(flatten)]
    pub drug: FaersDrug,
    /// Sizes only; original lists live behind named pages.
    pub identity_counts: AdverseEventIdentityCounts,
}
/// Independent native reaction row without drug attribution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventReaction {
    /// Absolute native reaction index.
    pub index: u32,
    /// The source reaction row.
    #[serde(flatten)]
    pub reaction: FaersReaction,
}
/// Native device fields; administrative addresses are excluded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventDevice {
    /// Absolute native device index.
    pub index: u32,
    /// The source device row.
    #[serde(flatten)]
    pub device: MaudeDevice,
}
/// Whole unchanged narrative row; oversized rows require a too-large Problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventNarrativeItem {
    /// Absolute native narrative index.
    pub index: u32,
    /// The source narrative row, its complete text never silently truncated.
    #[serde(flatten)]
    pub narrative: MaudeNarrative,
}
