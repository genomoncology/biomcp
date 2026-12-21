//! Dated FDA Purple Book snapshots from bundled public data or manual CSV imports.
mod cber;
pub use cber::{CberProduct, cber_capture_date, cber_product};
mod dates;
pub(crate) mod decl;
mod decode;
mod notice;
mod products;
pub use products::summarize;
mod read;
mod record;
pub use record::to_presentations;
mod stored;
pub use notice::unavailable_notice;
pub use read::SPEC;
pub use read::{SnapshotSearch, reference_products, search, sync_file};
