//! OncoKB without the fetch layer: only the variant annotation and curated-gene readers, for
//! their public conversions.
mod gene;
mod narrative;
mod raw;
mod variant;
mod variant_groups;
mod variant_map;
mod variant_map_support;

pub use gene::to_gene;
pub use variant_map::to_variant;
