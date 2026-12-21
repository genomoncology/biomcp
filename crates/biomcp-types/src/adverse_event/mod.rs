//! Source-specific adverse event requests and bounded report responses.
mod faers;
mod query;
mod receipt;
mod response;
mod selectors;
pub use faers::FAERS_SUSPECT_CODE;
pub use query::{AdverseEventGet, AdverseEventSearch};
pub use response::{
    AdverseEventDevice, AdverseEventDevices, AdverseEventDrug, AdverseEventDrugs,
    AdverseEventFaersCard, AdverseEventHeader, AdverseEventIdentifierRecords,
    AdverseEventIdentifiers, AdverseEventIdentityCounts, AdverseEventMaudeCard,
    AdverseEventNarrative, AdverseEventNarrativeItem, AdverseEventPage, AdverseEventReaction,
    AdverseEventReactionCount, AdverseEventReactionCounts, AdverseEventReactionMatch,
    AdverseEventReactions, AdverseEventReceivedCount, AdverseEventRecords, AdverseEventReportSort,
};
pub use selectors::{
    AdverseEventAggregate, AdverseEventDrugRole, AdverseEventIdentifierSection,
    AdverseEventSection, AdverseEventSerious, AdverseEventSource, MaudeEventType, ReportUnit,
};

mod vaers;
pub use vaers::{VAERS_INFLUENZA, VaersSection, VaersSort, VaersSummary, vaers_vaccine_code};

#[cfg(feature = "schema")]
mod command;
#[cfg(feature = "schema")]
pub use command::AdverseEventSearchCommand;
