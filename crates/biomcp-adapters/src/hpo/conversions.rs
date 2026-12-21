//! HPO without the fetch layer: only the term reader, for its public conversion.
mod raw;
mod term;
pub use term::to_term;
