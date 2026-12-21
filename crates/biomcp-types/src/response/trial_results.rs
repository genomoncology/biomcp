//! A trial card: the registry protocol record plus BioMCP's pointer to the full identifier list.
use serde::{Deserialize, Serialize};

/// The registry protocol card, with its enrollment, stop reason and results date.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialPostedCard {
    /// Unchanged registry protocol card.
    #[serde(flatten)]
    pub protocol: biodata::TrialProtocol,
    /// Secondary IDs are on the full card. Run `biomcp get trial <NCT ID>` with no section
    /// arguments, using the canonical NCT ID from this card's `id.id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub more_ids: Option<bool>,
}
