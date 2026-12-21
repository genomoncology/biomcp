//! HGNC without the fetch layer: only the withdrawn-symbols reader, for its public conversion.
mod withdrawn;
pub use withdrawn::to_withdrawn;
