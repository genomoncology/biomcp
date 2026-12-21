//! DDInter without the fetch layer: only the partition file conversion.
mod identity;
mod pairs;
mod parts;
mod raw;
mod record;
use raw::NativeRow;
pub use record::to_interactions;
