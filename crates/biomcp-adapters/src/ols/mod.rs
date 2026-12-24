//! Canonical ols publisher declaration.
mod map;
mod raw;

/// Turn a saved OLS term reply (`/api/ontologies/{ontology}/terms?obo_id={id}`) into the BioData
/// disease its one term states, with no network. BioMCP's OLS disease get maps the same term the
/// same way.
pub fn to_disease(reply: &[u8]) -> Result<biodata::Disease, crate::ConvertError> {
    let exact: raw::Exact = crate::convert::json(reply)?;
    let mut terms = exact.embedded.terms.into_iter();
    match (terms.next(), terms.next()) {
        (Some(term), None) => Ok(map::term_disease(term)?),
        _ => Err(crate::ConvertError::Record),
    }
}

fetch! {
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::{Source, Use};
use std::time::Duration;
/// Publisher policy shared by health, admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Ols,
    base: "https://www.ebi.ac.uk/ols4",
    terms: Terms {
        name: "EMBL-EBI Terms of Use; ontology-specific rights",
        url: "https://www.ebi.ac.uk/about/terms-of-use/",
        usage: Use::Attribution,
    },
    quota: &crate::quotas::OLS,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

mod ancestors;
mod descendants;
mod diseases;
mod get;
mod named;
mod search;
mod xrefs;
pub use ancestors::{Ancestors, ancestors};
pub use descendants::{DescendantLookup, Descendants, MAX_DESCENDANTS, descendants};
use diseases::exact_labels;
pub use diseases::{NameScope, NamedDisease, diseases_named, opened_by_name};
pub use get::{Record, get};
pub use map::components;
pub use named::{NamedTerms, named, plain_name};
pub use search::{SearchPage, search};

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
