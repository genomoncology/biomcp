//! Batch `get drug` reply carrying per-item outcomes in caller order.
use super::{
    DrugApprovals, DrugBatchGet, DrugCard, DrugCivic, DrugCrlCard, DrugEssentialMedicines,
    DrugIndications, DrugInteractions, DrugLabel, DrugLabelHistory, DrugMarkets, DrugPage,
    DrugRecallCard, DrugRegulatory, DrugSafetyCommunicationCard, DrugSections, DrugTargets,
    DrugWhoCard, DrugXrefs,
};
use crate::{CacheProblem, PageInfo, Problem, ResponseBody, SourceOutcome, Status, Step};
use biodata::Text;
use serde::{Deserialize, Serialize};

/// Multiple drug lookups in caller order within one byte-bounded reply.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugBatch {
    /// One result per fetched input in caller order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub items: Box<[DrugBatchItem]>,
}

/// One drug lookup in a batch `get drug` reply, preserving scalar lookup parity.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugBatchItem {
    /// Original caller drug identifier or name for this item.
    pub input: Text,
    /// Independent outcome for this drug lookup.
    pub status: Status,
    /// Bounded local cache failure, independent of provider outcomes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_error: Option<CacheProblem>,
    /// Item-level page metadata when the requested section is itself paged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<PageInfo>,
    /// Exact scalar lookup payload, absent when the record was not found or failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<DrugBatchBody>,
    /// Sources actually asked for this item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceOutcome>,
    /// Rejected source fields for this item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<Problem>,
    /// Available next commands for this item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<Step>,
}

/// Scalar drug reply payload preserved unchanged inside a batch item, discriminated by `kind`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", content = "data", rename_all = "kebab-case")]
pub enum DrugBatchBody {
    /// Identity card.
    Card(Box<DrugCard>),
    /// FDA recall card.
    Recall(Box<DrugRecallCard>),
    /// FDA Complete Response Letter card.
    Crl(Box<DrugCrlCard>),
    /// FDA Drug Safety Communication card.
    SafetyCommunication(Box<DrugSafetyCommunicationCard>),
    /// WHO prequalification card.
    Who(Box<DrugWhoCard>),
    /// Cross-market authorization comparison.
    Markets(Box<DrugMarkets>),
    /// Identity cross-references.
    Xrefs(Box<DrugXrefs>),
    /// Target and mechanism relations.
    Targets(Box<DrugTargets>),
    /// Indication rows.
    Indications(Box<DrugIndications>),
    /// CIViC therapy context.
    Civic(Box<DrugCivic>),
    /// Current FDA label heading.
    Label(Box<DrugLabel>),
    /// Historical FDA label PDF search.
    LabelHistory(Box<DrugLabelHistory>),
    /// Drugs@FDA approval and product history.
    Approvals(Box<DrugApprovals>),
    /// Source-scoped regulator events.
    Regulatory(Box<DrugRegulatory>),
    /// DDInter drug-drug interactions.
    Interactions(Box<DrugInteractions>),
    /// WHO eEML listings.
    EssentialMedicines(Box<DrugEssentialMedicines>),
    /// Several sections of one drug.
    Sections(Box<DrugSections>),
    /// Disambiguation or candidate page, such as multiple labels under one FDA application.
    Page(Box<DrugPage>),
}

impl ResponseBody for DrugBatch {
    const SCHEMA: &'static str = "biomcp.drug-batch/1";
    type Query = DrugBatchGet;
}
