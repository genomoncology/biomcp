//! Stored FDA companion diagnostic tables with source-owned association selectors.
mod html;
mod identity;
mod raw;

/// Turn a saved copy of FDA's companion diagnostics page (its HTML) into BioData companion
/// table rows, individual table first, in page order, with no network. Each row's snapshot is
/// empty: BioMCP fills it with the revision of its local copy. BioMCP's companion rows state the
/// same cells once under one name in both tables.
pub fn to_relations(
    reply: &[u8],
) -> Result<Vec<biodata::CompanionDiagnosticRelation>, crate::ConvertError> {
    let mut relations = Vec::new();
    for (table, rows) in html::decode(reply)
        .map_err(|_| crate::ConvertError::Decode)?
        .into_iter()
        .enumerate()
    {
        for (index, cells) in rows.into_iter().enumerate() {
            relations.push(raw::native(table, index, cells)?.relation);
        }
    }
    Ok(relations)
}

fetch! {
mod biomarker;
mod bundle;
pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = bundle::SCHEDULED;
mod date;
mod row;
mod search;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::{Source, Use};
pub(crate) use bundle::state as bundle_state;
pub use bundle::sync;
pub use search::{BIOMARKER_SCOPE, Search, search};
use std::time::Duration;
/// One publisher declaration for health, outcomes and admission before any I/O.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::FdaCdx,
    base: "https://www.fda.gov",
    terms: Terms {
        name: "FDA website policies; third-party exceptions retained",
        url: "https://www.fda.gov/about-fda/about-website/website-policies",
        usage: Use::Open,
    },
    quota: &crate::quotas::FDA_WEBSITE,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

/// Small read-only publisher probe; never an export or synchronization.
pub(crate) const HEALTH_PATH: &str = "/about-fda/about-website/website-policies";

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
