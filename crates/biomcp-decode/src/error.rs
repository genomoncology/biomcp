//! The one decode failure, which carries no provider text.
use std::fmt;

/// A rejected decoded reply; carries no provider text.
#[derive(Clone, Copy, Debug)]
pub struct BadReply;
impl fmt::Display for BadReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fetch.bad_reply")
    }
}
impl std::error::Error for BadReply {}
