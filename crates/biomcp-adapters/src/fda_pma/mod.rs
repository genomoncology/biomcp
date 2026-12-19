//! Canonical diagnostic publisher declaration; runtime dispatch belongs to later slices.
mod raw;

/// Turn a saved openFDA premarket approval reply (`/device/pma.json`) into its BioData
/// submissions, in page order, with no network; a no-match reply has none. The page must hold
/// every row its reported window promises. BioMCP's PMA rows show each submission's header and
/// metadata, and its regulatory pages the approval order statement.
pub fn to_submissions(reply: &[u8]) -> Result<Vec<biodata::DeviceSubmission>, crate::ConvertError> {
    Ok(crate::openfda::rows::<raw::Record>(reply)?
        .into_iter()
        .map(|row| row.mapped().value)
        .collect())
}

fetch! {
use biomcp_fetch::SourceSpec;
use biomcp_types::Source;
use std::time::Duration;
/// One publisher declaration for health, outcomes and admission before any I/O.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::FdaPma,
    base: "https://api.fda.gov/device/pma.json",
    terms: crate::openfda::TERMS,
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod map;
pub use crate::text_parts::escaped_bytes;
mod detail;
pub use detail::{Records, get};
pub use map::{fragments, header, record_url, regulatory};

/// Complete source policy and command declaration.
pub(crate) mod decl;

mod search;
pub use search::{expression, search};

/// FDA document downloads retain their API source identity and never send its key.
pub static DOCUMENTS: biomcp_fetch::SourceSpec = biomcp_fetch::SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::FdaPma,
    base: "https://www.accessdata.fda.gov",
    terms: SPEC.terms,
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::OPENFDA,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};

pub use crate::device_search::Page as SearchPage;

/// The FDA premarket approval route covers P-number submissions only.
pub const HUMANITARIAN_DEVICE_SCOPE: &str = "FDA premarket approval covers P-number applications and their supplements. \
     BioMCP has no route for FDA humanitarian device exemptions.";
}
