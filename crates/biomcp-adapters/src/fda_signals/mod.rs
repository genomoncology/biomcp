//! FDA quarterly safety-signal tables, with a shipped copy for first and offline reads.
mod archive;
pub(crate) mod decl;
mod read;
mod record;
mod sync;
mod table;
pub use decl::NAME;
pub use decl::SPEC;
pub use read::{Signals, read};
pub use record::{report, to_signals};
