//! Orphadata Science published epidemiology and identifier mappings.
#[cfg(feature = "fetch")]
mod api;
#[cfg(feature = "fetch")]
mod api_epidemiology;
#[cfg(feature = "fetch")]
mod bundle;
/// Complete source policy and command declaration.
#[cfg(feature = "fetch")]
pub(crate) mod decl;
mod mappings;
mod product1;
#[cfg(feature = "fetch")]
mod raw;
#[cfg(feature = "fetch")]
mod read;
mod xml;
#[cfg(feature = "fetch")]
pub use api::{API_SPEC, api_card, api_omim_xrefs};
#[cfg(feature = "fetch")]
pub use api_epidemiology::api_epidemiology;
#[cfg(feature = "fetch")]
pub(crate) use bundle::{HEALTH_PATH, SCHEDULED, bundle_state};
#[cfg(feature = "fetch")]
pub use bundle::{NOTICE, SPEC, epidemiology_stored, sync};
#[cfg(feature = "fetch")]
pub(crate) use mappings::SCHEDULED as SCHEDULED_XREFS;
pub use mappings::to_diseases;
#[cfg(feature = "fetch")]
pub use mappings::{card, omim_xrefs, xrefs_stored};
#[cfg(feature = "fetch")]
pub use read::{epidemiology, orpha_code};
