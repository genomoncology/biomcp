//! DDInter native pair rows and the canonical publisher declaration.
mod identity;
mod pairs;
use identity::candidates;
mod bundle;
mod parts;
mod raw;
mod record;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Source;
pub use bundle::{card, interactions, interactions_with_forms, search, sync};
pub use pairs::is_route;
use pairs::{PartRow, level_counts, partners};
use raw::NativeRow;
pub use record::to_interactions;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Ddinter,
    base: "https://ddinter.scbdd.com",
    terms: Terms {
        name: crate::drug_sources::DDINTER_TERMS.name,
        url: crate::drug_sources::DDINTER_TERMS.url,
        usage: crate::drug_sources::DDINTER_TERMS.usage,
    },
    quota: &crate::quotas::DDINTER,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

pub(crate) use bundle::bundle_state;

/// Publisher's stated update date for the legacy v1.0 partition export.
pub const EXPORT_DATE: &str = "2020-09-04";

/// Complete source policy and command declaration.
pub(crate) mod decl;
