//! Warm checked FDA reports in the same cache that ordinary searches read.
use super::SPEC;
use crate::{Mapped, decl::BundleReply};
use biomcp_fetch::{Fetch, Leg, RequestError};
use biomcp_types::{LocalBundleState, SyncResult};

pub(super) fn sync(fetch: &Fetch) -> BundleReply {
    let leg = fetch.sync_leg(&SPEC);
    BundleReply::Standard(sync_result(&leg), false)
}

fn sync_result(leg: &Leg<'_>) -> Result<Mapped<SyncResult>, RequestError> {
    let report = super::read::gather(leg, None, true)?;
    if !report.unread.is_empty() {
        return Err(report.read_error.unwrap_or_else(super::read::malformed));
    }
    Ok(Mapped {
        value: SyncResult {
            data_date: None,
            snapshot: None,
            etag: None,
            last_modified: None,
            native_rows: None,
            rows: report.items.len() as u64,
            bytes: 0,
            downloaded_bytes: 0,
            duplicate_identities: None,
        },
        problems: report.problems,
        refusals: report.refusals,
    })
}

pub(super) fn state(leg: &Leg<'_>) -> Result<LocalBundleState, RequestError> {
    Ok(if super::read::archive_ready(leg)? {
        LocalBundleState::Fresh
    } else {
        LocalBundleState::Missing
    })
}
