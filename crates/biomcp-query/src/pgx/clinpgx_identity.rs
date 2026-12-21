//! Classify ClinPGx collections; the gene was looked up in HGNC before they were read (1427).
use crate::{Outcome, status};
use biomcp_types::SourceState;

/// Classify a clean empty collection as absent, including an upstream no-match reply.
pub(super) fn collection_status(out: &mut Outcome, total: u64) {
    let incomplete = out.dropped || out.sources.iter().any(|s| s.state == SourceState::Stale);
    status::item(out, total > 0 || incomplete, false, incomplete);
}
