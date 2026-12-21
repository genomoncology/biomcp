//! The default `fetch` feature links the network layer; without it only the source conversions build.

/// Keep items only in builds with the default `fetch` feature.
macro_rules! fetch {
    ($($item:item)*) => { $( #[cfg(feature = "fetch")] $item )* };
}
