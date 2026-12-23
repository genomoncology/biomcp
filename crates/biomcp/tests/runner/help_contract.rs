//! Help and command discovery contracts.
mod arguments;
mod sources;
#[cfg(unix)]
mod terminal;

pub(super) use arguments::trials;
