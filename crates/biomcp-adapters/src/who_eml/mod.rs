//! WHO Model List of Essential Medicines listings, read live from the WHO eEML's JSON-LD pages.
pub(crate) mod decl;
mod matching;
pub use matching::alternate_name;
mod medicine;
mod raw;
mod read;
mod record;
pub use record::to_listing;
mod search;
pub use read::{LISTINGS_SCOPE, Listings, SPEC, essential_medicines};
pub use search::{SearchResults, medicines};
