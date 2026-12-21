//! The WHO eEML without the fetch layer: only the listing conversion.
mod raw;
mod record;
pub use record::to_listing;
