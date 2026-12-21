//! CIViC without the fetch layer: only the molecular-profile and gene readers, for their public
//! conversions.
mod convert;
mod gene_map;
mod member_raw;
mod raw;
mod variant_subject;

pub use convert::{to_gene, to_profiles};
