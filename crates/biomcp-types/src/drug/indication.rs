//! Indication rows share the identity of the requested drug.
use super::{DrugGet, DrugHeader, DrugRecords};
use crate::{ResponseBody, Section};
use biodata::{Attribution, DrugId, DrugIndication, DrugIndicationClaim};
use serde::{Deserialize, Serialize};

/// Source-native indication wording, populations and combinations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugIndications {
    /// Source-native drug identity shared by all indication records.
    pub identity: DrugHeader,
    /// Indication facts and how to find related FDA application facts.
    #[serde(flatten)]
    pub part: DrugIndicationsPart,
}

/// Indication facts for the reply's drug identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugIndicationsPart {
    /// Attribution shared by Open Targets indications. ChEMBL identifies each claim separately.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indication_attribution: Option<Attribution>,
    /// The command for FDA application events matched independently by drug name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regulatory_context: Option<Box<str>>,
    /// Existing typed section state, preserving empty, unavailable and skipped outcomes.
    pub indications: Section<DrugRecords<DrugIndicationRow>>,
}

/// One claim about the drug identified by the reply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugIndicationRow {
    /// ChEMBL molecule ID on which the indication was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
    pub source_molecule: Option<DrugId>,
    /// The indication's wording, disease references, stage, references, population and combination.
    #[serde(flatten)]
    pub statement: DrugIndication,
    /// Provenance of an individual claim when the source identifies it separately.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
    pub attribution: Option<Attribution>,
}

impl DrugIndicationRow {
    /// The owning reply supplies the drug identity and, for Open Targets, attribution.
    pub fn from_claim(claim: DrugIndicationClaim, include_attribution: bool) -> Self {
        Self {
            source_molecule: (claim.attribution.source.as_str() == "chembl")
                .then_some(claim.drug.id),
            statement: claim.statement,
            attribution: include_attribution.then_some(claim.attribution),
        }
    }
}

impl ResponseBody for DrugIndications {
    const SCHEMA: &'static str = "biomcp.drug-indications/11";
    type Query = DrugGet;
}
