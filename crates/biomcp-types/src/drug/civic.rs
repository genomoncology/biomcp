use super::{DrugGet, DrugHeader};
use crate::CivicClaimPage;
use biodata::Text;
use serde::{Deserialize, Serialize};

/// Independent native therapy claim collections, without profile count inference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCivicStreams {
    /// Evidence items filtered by the selected native therapy and optional profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<DrugCivicPage>,
    /// Assertions filtered independently by the selected native therapy and optional profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assertions: Option<DrugCivicPage>,
}
/// One native claim stream and its own continuation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCivicPage {
    // Totals come before the rows (0939): an agent that reads only the start of a long reply
    // sees that the rows are one page of more.
    /// Stream totals and continuation, independent of every other stream.
    pub page: CivicClaimPage<DrugGet>,
    /// Native claim order; each row carries the profile to which that claim belongs.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub records: Box<[DrugCivicClaim]>,
}
/// One native claim with its complete source therapy set and molecular profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCivicClaim {
    /// Source molecular profile context; its member expression is never collapsed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<biodata::CivicProfile>,
    /// Existing source claim mapping, including unmapped native facts.
    pub claim: biodata::CivicStatement,
    /// Complete native therapy identities, without cross-source equivalence.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub therapies: Box<[DrugHeader]>,
    /// Missing source context prevents a keyed variant annotation next command.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub oncokb_missing: Box<[DrugOncokbMissing]>,
    /// Scoped lookup of a source-listed genomic description, with no evidence transfer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oncokb_lookup: Option<DrugOncokbLookup>,
}
biodata::wire_enum! {
    /// Context absent or insufficient for an exact source-owned annotation command.
    DrugOncokbMissing {
        /// No single checked gene in the native profile.
        Gene => "gene",
        /// No explicit supported native reference build.
        Build => "build",
        /// No single genomic description on that build, or a compound profile.
        Variant => "variant",
        /// No source claim tumor label.
        TumorType => "tumor-type",
    }
}

/// Link one source member to a checked variant lookup in its claim's tumor context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugOncokbLookup {
    /// Native CIViC member ID to which the genomic description belongs.
    pub member: Text,
    /// Scope visible alongside the generated command.
    pub label: Text,
    /// Checked owning-entity request; input preserves the selected source HGVS.
    pub query: crate::VariantGet,
}
