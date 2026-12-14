//! A trial search row: the protocol summary record, the condition and intervention names capped
//! by BioMCP, and the arms BioMCP matched.
use crate::{NctId, Text};
use serde::{Deserialize, Serialize};
/// Small source-attributed trial discovery record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = narrowable))]
pub struct TrialHeader {
    /// Exact registry identity.
    pub nct_id: NctId,
    /// The registry's protocol values a row shows; `get trial` holds the whole protocol.
    #[serde(flatten)]
    pub summary: biodata::TrialProtocolSummary,
    /// The first registered condition names, with the registry's total.
    pub conditions: crate::Capped<Text>,
    /// The first registered intervention names, with the registry's total.
    pub interventions: crate::Capped<Text>,
    /// Registry arms linked to the intervention selected with --arms-for.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub matched_arms: Box<[crate::TrialArm]>,
}

/// Default rows always carry these; a caller's chosen fields may leave them out. A search row
/// fills the study purpose only with --arms-for, so its description says so.
#[cfg(feature = "schema")]
fn narrowable(schema: &mut schemars::Schema) {
    if let Some(required) = schema
        .get_mut("required")
        .and_then(|required| required.as_array_mut())
    {
        required.retain(|name| !matches!(name.as_str(), Some("conditions" | "interventions")));
    }
    if let Some(purpose) = schema
        .get_mut("properties")
        .and_then(|properties| properties.get_mut("primary_purpose"))
        .and_then(|purpose| purpose.as_object_mut())
    {
        purpose.insert(
            "description".into(),
            "Registry study purpose, when --arms-for is requested and the source provides it."
                .into(),
        );
    }
}
