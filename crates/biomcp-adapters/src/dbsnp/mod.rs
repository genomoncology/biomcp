//! NCBI dbSNP merge history: the current rsID for an rsID dbSNP merged into another.
mod merge;
pub use merge::{SPEC, merged_into};

/// Source facts shared by discovery, health and commands.
pub(crate) mod decl;
