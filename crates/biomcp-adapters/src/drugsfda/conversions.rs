//! Drugs@FDA without the fetch layer: only the approvals conversion.
mod admit;
mod map;
mod parts;
mod raw;
mod record;
mod wire;
pub use map::Approval;
pub use parts::SubmissionRecord;
pub(crate) use raw::date;
pub use record::to_approvals;
