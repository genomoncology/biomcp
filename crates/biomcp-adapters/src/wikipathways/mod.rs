//! Publisher policy for explicit WikiPathways catalog synchronization.
mod catalog;
pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = catalog::SCHEDULED;
mod catalog_row;
mod convert;
pub use convert::to_pathways;
mod gpml;
mod gpml_raw;
mod pvjson;
pub use gpml::{Members, members};
pub use pvjson::{GeneXrefs, gene_xrefs};
mod raw;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::{Source, Use};
pub use catalog::{card, search, sync};
use std::time::Duration;

/// One declaration owns publisher terms, admission and bundle download policy.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::WikiPathways,
    base: "https://www.wikipathways.org",
    terms: Terms {
        name: "CC0 1.0 waiver",
        url: "https://www.wikipathways.org/help.html",
        usage: Use::Open,
    },
    key: KeyUse::None,
    quota: &crate::quotas::WIKIPATHWAYS,
    deadline: Duration::from_secs(120),
    command_budget: None,
};

pub(crate) use catalog::bundle_state;

/// Complete source policy and command declaration.
pub(crate) mod decl;
