//! A search whose drug terms the drug resolver settled (1426). An adapter that sends a search's
//! drug terms to a source takes a `ResolvedSearch`, not the query as typed, so a command that
//! hands a source the caller's typed drug name without resolving it does not compile.
use std::ops::Deref;

/// A search query whose drug terms are the drug resolver's. The query types' drug-term builders,
/// which take only resolver-stated `SearchName`s, make one. `ResolvedSearch::as_typed` is the
/// one reviewed escape, for terms sent as typed: an exact-term search, a query that names no
/// drug, a source that takes no other names, a page that continues terms already sent, or a
/// provider that refused the resolver's names. It is a disallowed method in the crates' Clippy
/// configuration, allowed only in the resolver's own file.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSearch<Q>(Q);

impl<Q> ResolvedSearch<Q> {
    /// A query whose drug terms a builder just set from resolver-stated names.
    pub(crate) fn stated(query: Q) -> Self {
        Self(query)
    }
    /// The query with its drug terms sent as typed; see the type's documentation for when.
    pub fn as_typed(query: Q) -> Self {
        Self(query)
    }
    /// The same resolved terms with other, non-drug selectors changed.
    pub(crate) fn keeping_drugs(&self, change: impl FnOnce(&Q) -> Q) -> Self {
        Self(change(&self.0))
    }
}

impl<Q> Deref for ResolvedSearch<Q> {
    type Target = Q;
    fn deref(&self) -> &Q {
        &self.0
    }
}
