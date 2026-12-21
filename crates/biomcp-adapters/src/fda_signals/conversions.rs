//! FDA's quarterly safety signals without the fetch layer: only the quarterly table conversion
//! and FDA's caveat on what a listing means.
mod record;
mod table;
pub use record::{report, to_signals};
