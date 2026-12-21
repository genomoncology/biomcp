//! NIH RePORTER project search: one row per project and fiscal year.
//!
//! Only named fields are asked for, so grantee-written abstracts are never read or kept.
mod rows;
pub use rows::to_grants;
#[cfg(feature = "fetch")]
mod search;
#[cfg(feature = "fetch")]
pub use search::{SPEC, search};

/// Complete source policy and command declaration.
#[cfg(feature = "fetch")]
pub(crate) mod decl;
