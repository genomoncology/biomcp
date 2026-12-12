use crate::{Source, VariantNormalize, VariantResolution};
use serde::{Deserialize, Serialize};
/// Independent service results without local correction or transcript selection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantNormalization {
    /// Service results in declared order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub results: Box<[NormalizationResult]>,
}
impl super::ResponseBody for VariantNormalization {
    const SCHEMA: &'static str = "biomcp.variant-normalization/9";
    type Query = VariantNormalize;
}
/// One provider's own descriptions, messages and version metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NormalizationResult {
    /// Responsible service.
    pub source: Source,
    /// Provider outcome; warning rejection remains distinct from transport failure.
    pub outcome: VariantResolution,
    /// The service's normalized and corrected descriptions, mapping and version rows, resolved
    /// description and transcript fits, as it states them.
    #[serde(flatten)]
    pub normalization: biodata::HgvsNormalization,
    /// Count before mapping pagination.
    pub total_mappings: u32,
    /// Provider messages with original codes, text and category.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub messages: Box<[NormalizationMessage]>,
    /// Count before provider message pagination.
    #[serde(default)]
    pub total_messages: u32,
}
/// Provider warning, error or informational message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NormalizationMessage {
    /// Native message category.
    pub category: biodata::SourceText,
    /// Native code when supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<biodata::SourceText>,
    /// Unchanged message body, including whitespace.
    pub text: biodata::HgvsNormalizationMessage,
}
impl NormalizationResult {
    /// An unavailable service has no fabricated descriptions or version.
    pub fn unavailable(source: Source) -> Self {
        Self {
            source,
            outcome: VariantResolution::Unavailable,
            normalization: biodata::HgvsNormalization {
                normalized: None,
                corrected: None,
                mappings: Box::default(),
                version: Box::default(),
                hgvs: None,
                fits: Box::default(),
            },
            total_mappings: 0,
            messages: Box::default(),
            total_messages: 0,
        }
    }
}
