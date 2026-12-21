//! WikiPathways without the fetch layer: only the catalog reader, for its public conversion.
mod convert;
mod raw;
pub use convert::to_pathways;
