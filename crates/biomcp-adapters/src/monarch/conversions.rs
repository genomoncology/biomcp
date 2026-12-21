//! Monarch without the fetch layer: only the similarity search reader, for its public conversion.
#[path = "phenotype/matches_raw.rs"]
mod matches_raw;
#[path = "phenotype/ranking.rs"]
mod ranking;
pub use ranking::to_phenotype_matches;
