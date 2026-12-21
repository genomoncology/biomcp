//! EMA without the fetch layer: only the medicines file conversion.
mod map;
mod raw;
mod record;
pub use record::{Authorization, to_authorizations};
