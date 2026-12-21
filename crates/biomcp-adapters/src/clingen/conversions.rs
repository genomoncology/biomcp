//! ClinGen without the fetch layer: only the validity and dosage summary readers, for their
//! public conversions.
mod convert;
mod raw;
pub use convert::{to_dosage, to_validity};
