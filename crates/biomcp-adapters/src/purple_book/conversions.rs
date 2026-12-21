//! The Purple Book without the fetch layer: only the monthly report conversion.
mod decode;
mod record;
pub use record::to_presentations;
