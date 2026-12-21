//! GenCC without the fetch layer: only the submissions reader, for its public conversion.
mod submission;
pub use submission::to_submissions;
