//! openFDA drug enforcement without the fetch layer: only the recall conversion.
mod map;
mod raw;
mod record;
pub use record::to_recalls;
