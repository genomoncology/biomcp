//! STRING functional association partners of one human protein, in STRING's score order.
mod convert;
mod raw;
pub use convert::to_interactions;
pub use raw::REQUIRED_SCORE;
/// Complete source policy and command declaration.
#[cfg(feature = "fetch")]
pub(crate) mod decl;
#[cfg(feature = "fetch")]
mod read;
#[cfg(feature = "fetch")]
pub use read::{SPEC, VERSION, partners};
