//! Canonical openFDA publisher declaration; report dispatch belongs to its adapter slice.
mod map;
mod positions;
mod raw;
pub use positions::{Positions, Report};

/// Turn a saved openFDA device event reply (`/device/event.json`) into its BioData reports, in
/// page order, with no network; a no-match reply has none. The page must hold every row its
/// reported window promises, as BioMCP requires, and BioMCP maps each row the same way.
pub fn to_reports(reply: &[u8]) -> Result<Vec<biodata::MaudeReport>, crate::ConvertError> {
    Ok(crate::openfda::rows::<raw::Report>(reply)?
        .into_iter()
        .map(|row| map::report(row).value.data)
        .collect())
}

fetch! {
use biomcp_fetch::{SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, outcomes and request admission.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Maude,
    base: "https://api.fda.gov/device/event.json",
    terms: Terms {
        name: crate::adverse_event_sources::FDA_TERMS.name,
        url: crate::adverse_event_sources::FDA_TERMS.url,
        usage: biomcp_types::Use::Attribution,
    },
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod get;
mod search;
pub use get::get;
pub use search::{expression, header, search};

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
