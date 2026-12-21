//! Complete multi-file publication through the ordinary checked-byte transport.
use super::set_downloads::Parts;
use super::{Bundle, BundleInfo, Row, RowFormat, parse, store};
use crate::{Fetch, Freshness, RequestError, SourceSpec};
use biomcp_types::Reason;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::marker::PhantomData;

/// One independently published part of a complete replacement set.
#[derive(Clone, Copy, Debug)]
pub struct BundlePart {
    /// Stable source-native part identifier.
    pub name: &'static str,
    /// Exact path under the source declaration.
    pub path: &'static str,
    /// A part-specific encoding; absent uses the set encoding.
    pub format: Option<RowFormat>,
}
/// A source requires every declared part before any row becomes visible.
#[derive(Debug)]
pub struct BundleSet<R: Row + 'static> {
    /// Canonical source and policy declaration.
    pub spec: &'static SourceSpec,
    /// Stable store name for the whole set.
    pub name: &'static str,
    /// Native part order, also defining row order.
    pub parts: &'static [BundlePart],
    /// Common native row encoding.
    pub format: RowFormat,
    /// Client freshness policy, independent of publication cadence.
    pub fresh: Freshness,
    /// Decoded native row type.
    pub row: PhantomData<R>,
}
/// A checked source row with its original location in the replacement set.
#[derive(Debug, Deserialize)]
pub struct SetRow<R> {
    /// Native part identifier.
    pub part: Box<str>,
    /// One-based logical row number, counting the header.
    pub row: u64,
    /// Original decoded native record.
    pub value: R,
}
/// Rows read from one complete stored bundle set, its snapshot metadata, and whether `--fresh`
/// left the copy unrefreshed.
#[derive(Debug)]
pub struct SetRows<R> {
    /// Checked matching rows from the stored set.
    pub rows: Vec<SetRow<R>>,
    /// Exact local snapshot identity and retrieval metadata.
    pub info: BundleInfo,
    /// Why `--fresh` left an existing copy alone, when `--fresh` was requested and did not refresh.
    pub unrefreshed: Option<crate::Unrefreshed>,
}
impl<R: Row> Row for SetRow<R> {
    fn keys(&self) -> super::Keys {
        self.value.keys()
    }
}
impl<R: Row> BundleSet<R> {
    /// Inspect the complete stored set without downloading any part.
    pub fn state(
        &self,
        leg: &crate::Leg<'_>,
    ) -> Result<biomcp_types::LocalBundleState, RequestError> {
        leg.stored_bundle_state(&self.stored())
    }

    pub(super) fn stored(&self) -> Bundle<SetRow<R>> {
        Bundle {
            spec: self.spec,
            name: self.name,
            path: "",
            format: self.format,
            fresh: self.fresh,
            row: PhantomData,
        }
    }
}
impl Fetch {
    /// Download and check every part, then atomically replace the complete stored set.
    pub fn sync_set<R: Row>(&self, set: &BundleSet<R>) -> Result<BundleInfo, RequestError> {
        let leg = self.sync_leg(set.spec);
        let mut info = leg.name_busy(leg.publish_set(set, None))?;
        info.downloaded_bytes = leg.finish().downloaded_bytes;
        Ok(info)
    }
}
impl crate::Leg<'_> {
    /// Publish a whole set within this leg's deadline. An automatic first read passes its
    /// byte ceiling; a set over it, or out of time, stays missing.
    fn publish_set<R: Row>(
        &self,
        set: &BundleSet<R>,
        auto: Option<&super::first::Size>,
    ) -> Result<BundleInfo, RequestError> {
        let mut parts = Parts::default();
        let result = self.publish_set_with_parts(set, auto, &mut parts);
        parts.finish(self, result.is_ok());
        result
    }

    fn publish_set_with_parts<R: Row>(
        &self,
        set: &BundleSet<R>,
        auto: Option<&super::first::Size>,
        downloads: &mut Parts,
    ) -> Result<BundleInfo, RequestError> {
        let leg = self;
        let bundle = set.stored();
        leg.bundle_source(&bundle)?;
        let cache = leg.bundle_cache()?;
        let mut complete = Vec::new();
        let mut rejections = Vec::new();
        let mut revision = Sha256::new();
        let mut bytes = 0_u64;
        // Streamed parts have their own ceiling; the shared one covers every other part.
        let mut held = 0_u64;
        let max = auto.map(|_| {
            self.fetch
                .config
                .auto_sync_max_bytes
                .min(super::MAX_BUNDLE_BYTES)
        });
        for (index, part) in set.parts.iter().enumerate() {
            let format = part.format.unwrap_or(set.format);
            let streamed = matches!(format, RowFormat::StreamedXml { .. });
            let ceiling = max.map(|max| max.saturating_sub(bytes));
            if ceiling == Some(0) {
                return Err(leg.failure(biomcp_types::Reason::TooLarge, None).into());
            }
            let total = auto.filter(|_| index + 1 == set.parts.len());
            let body = part_body(leg, set, part, downloads, ceiling, |length| {
                if let Some(size) = total {
                    size.set(bytes.checked_add(length));
                }
            })?;
            bytes = bytes.saturating_add(body.len() as u64);
            if !streamed {
                held = held.saturating_add(body.len() as u64);
            }
            if held > super::MAX_BUNDLE_BYTES {
                return Err(leg
                    .failure(biomcp_types::Reason::BadReply, Some(200))
                    .into());
            }
            revision.update((part.path.len() as u64).to_be_bytes());
            revision.update(part.path.as_bytes());
            revision.update((body.len() as u64).to_be_bytes());
            revision.update(&body);
            let rows = checked_part::<R>(leg, downloads, part, format, &body)?;
            rejections.extend(rows.rejections.into_iter().map(|mut rejection| {
                rejection.reason = format!("{}: {}", part.name, rejection.reason);
                rejection
            }));
            append_part(leg, &mut complete, part, rows.rows)?;
        }
        if set.parts.is_empty() {
            return Err(leg.failure(Reason::BadReply, None).into());
        }
        if leg.budget().expired() {
            return Err(leg.failure(Reason::DeadlineExceeded, None).into());
        }
        let metadata = set_metadata(
            set.fresh,
            complete.len(),
            bytes,
            rejections,
            revision,
            downloads.retrieved_at(),
        );
        if !cache.publish(
            &bundle,
            downloads.holder(),
            &metadata,
            Some(&complete),
            leg.budget(),
        )? {
            return Err(leg.lost_transfer(bundle.name)?.into());
        }
        Ok(store::info(&bundle, &metadata))
    }
}
fn set_metadata(
    fresh: Freshness,
    rows: usize,
    bytes: u64,
    rejections: Vec<super::BundleRejection>,
    revision: Sha256,
    retrieved_at: i64,
) -> store::Meta {
    store::Meta {
        rejections,
        bytes,
        rows: rows as u64,
        fresh_until: retrieved_at
            .saturating_add(i64::try_from(fresh.seconds().unwrap_or(0)).unwrap_or(i64::MAX)),
        // Publisher HTTP validators never hold a computed set digest.
        etag: None,
        modified: None,
        content_revision: Some(format!(
            "sha256:{}",
            super::digest_hex(&revision.finalize())
        )),
        retrieved_at: Some(retrieved_at),
    }
}

fn checked_part<R: Row>(
    leg: &crate::Leg<'_>,
    downloads: &mut Parts,
    part: &BundlePart,
    format: RowFormat,
    body: &[u8],
) -> Result<parse::ParsedRows, RequestError> {
    let parsed = parse::part_rows::<R>(body, format, part.name, &|| leg.budget().expired());
    if let Ok(rows) = parsed
        && (!matches!(format, RowFormat::StreamedXml { .. }) || !rows.is_empty())
    {
        return Ok(rows);
    }
    // A check stopped by the time limit keeps the finished download for the next sync (1429).
    if leg.budget().expired() {
        return Err(leg.failure(Reason::DeadlineExceeded, None).into());
    }
    downloads.reject_last();
    Err(leg.failure(Reason::BadReply, Some(200)).into())
}
/// Read one part's checked body. A streamed part is decoded once, after download,
/// instead of once in the transport check and again for its rows.
fn part_body<R: Row>(
    leg: &crate::Leg<'_>,
    set: &BundleSet<R>,
    part: &BundlePart,
    downloads: &mut Parts,
    ceiling: Option<u64>,
    part_length: impl Fn(u64),
) -> Result<Vec<u8>, RequestError> {
    let format = part.format.unwrap_or(set.format);
    let limit = match format {
        RowFormat::NativeCsv { max_bytes } => max_bytes.min(super::MAX_BUNDLE_BYTES),
        RowFormat::StreamedXml { max_bytes, .. } => max_bytes.min(super::MAX_STREAMED_BYTES),
        _ => R::MAX_BYTES.min(super::MAX_BUNDLE_BYTES),
    }
    .min(ceiling.unwrap_or(u64::MAX));
    let endpoint = set.spec.get(part.path).bytes(limit).fresh(Freshness::Never);
    let check = |body: &[u8]| {
        let parsed = parse::part_rows::<R>(body, format, part.name, &|| false)
            .map_err(|_| biomcp_types::Reason::BadReply)?;
        if parsed.is_empty() {
            return Err(biomcp_types::Reason::BadReply);
        }
        Ok(())
    };
    let read = match format {
        RowFormat::StreamedXml { .. } => crate::Read::bytes().set_part(),
        _ => crate::Read::bytes().set_part().validate_body(&check),
    };
    let read = match format {
        RowFormat::Document { media } => read.document_media(media),
        _ => read,
    };
    let mut read = read;
    read.part_length = ceiling.map(|_| &part_length as &dyn Fn(u64));
    let body = downloads.read(leg, set, part, limit, || {
        Ok(leg
            .call(&endpoint, crate::Input::Params(&[]), read)?
            .value
            .0)
    })?;
    part_length(body.len() as u64);
    Ok(body)
}
fn append_part(
    leg: &crate::Leg<'_>,
    complete: &mut Vec<parse::Parsed>,
    part: &BundlePart,
    rows: Vec<parse::Parsed>,
) -> Result<(), RequestError> {
    for (index, row) in rows.into_iter().enumerate() {
        if index % 4096 == 0 && leg.budget().expired() {
            return Err(leg.failure(Reason::DeadlineExceeded, None).into());
        }
        let value: serde_json::Value =
            serde_json::from_str(&row.row).map_err(|_| crate::CacheError::Encoding)?;
        let document = serde_json::json!({"part":part.name,"row":row.number,"value":value});
        complete.push(parse::Parsed {
            number: row.number,
            row: document.to_string(),
            keys: row.keys,
        });
    }
    Ok(())
}
impl crate::Leg<'_> {
    /// Read one validated complete set; a stored set is never refreshed on read. With no
    /// set and no publisher, a live reader fetches it once within `auto_sync_max_bytes`.
    pub fn stored_set_rows<R: Row>(
        &self,
        set: &BundleSet<R>,
        find: super::Find<'_>,
    ) -> Result<(Vec<SetRow<R>>, BundleInfo), RequestError> {
        self.read_set_rows(set, find, Reason::Unavailable)
    }

    /// Read a stored complete set, refreshing it first once per leg when `--fresh` is set and
    /// the refresh fits this leg's time limit and `auto_sync_max_bytes`.
    /// When `--fresh` cannot refresh an existing copy (offline, timed out, or failed), returns
    /// the retained copy and the reason it was left alone.
    pub fn stored_set_rows_refreshing<R: Row>(
        &self,
        set: &BundleSet<R>,
        find: super::Find<'_>,
    ) -> Result<SetRows<R>, RequestError> {
        let read = |unrefreshed| {
            let (rows, info) = self.stored_set_rows(set, find)?;
            Ok(SetRows {
                rows,
                info,
                unrefreshed,
            })
        };
        if !self.fresh {
            return read(None);
        }
        let bundle = set.stored();
        self.bundle_source(&bundle)?;
        let cache = self.bundle_cache()?;
        self.import_predecessor(cache, set.name)?;
        if cache.bundle_info(set.name, self.budget())?.is_none() {
            return read(None);
        }
        let already_tried = {
            let mut refreshed = self
                .refreshed_bundles
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            !refreshed.insert(set.name)
        };
        if already_tried {
            return read(None);
        }
        if matches!(self.fetch.mode, crate::Mode::Offline) {
            return read(Some(crate::Unrefreshed::Offline));
        }
        if self.fetch.hosted {
            return read(Some(crate::Unrefreshed::Failed));
        }
        let size = super::first::Size::default();
        match self.publish_set(set, Some(&size)) {
            Ok(_) => read(None),
            Err(error) => self.retained_after_refresh_failure(&bundle, cache, find, error),
        }
    }

    fn retained_after_refresh_failure<R: Row>(
        &self,
        bundle: &Bundle<SetRow<R>>,
        cache: &crate::cache::Cache,
        find: super::Find<'_>,
        error: RequestError,
    ) -> Result<SetRows<R>, RequestError> {
        let timed_out = matches!(
            error,
            RequestError::Source(source) if source.reason == Reason::DeadlineExceeded
        ) || (error == RequestError::Cache(crate::CacheError::Busy)
            && self.budget().expired());
        if matches!(error, RequestError::Cache(_)) && !timed_out {
            return Err(error);
        }
        let unrefreshed = if timed_out {
            crate::Unrefreshed::TimedOut
        } else {
            crate::Unrefreshed::Failed
        };
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        report.stale = true;
        match error {
            RequestError::Source(source) => report.failures.push(source),
            _ if timed_out => report
                .failures
                .push(self.failure(Reason::DeadlineExceeded, None)),
            _ => {}
        }
        drop(report);
        // Reading the retained local copy still needs a brief SQLite budget when the
        // upstream refresh spent the leg's deadline.
        let local_budget = crate::Deadline::start(std::time::Duration::from_secs(1), None);
        let stored = cache
            .stored_bundle(bundle.name, find, local_budget)?
            .ok_or_else(|| self.failure(Reason::Unavailable, None))?;
        let rows = super::read::decode(stored.rows)?;
        let mut info = store::info(bundle, &stored.meta);
        info.data_date = super::read::data_date::<SetRow<R>>(stored.sample)?;
        if let Some(date) = &info.data_date {
            self.data_date(date);
        }
        Ok(SetRows {
            rows,
            info,
            unrefreshed: Some(unrefreshed),
        })
    }

    /// Read a complete set and report a finished first-fetch failure as unavailable.
    /// Active publishers still report syncing, and publisher HTTP refusals keep their reasons.
    pub fn stored_set_rows_reporting_failure<R: Row>(
        &self,
        set: &BundleSet<R>,
        find: super::Find<'_>,
    ) -> Result<(Vec<SetRow<R>>, BundleInfo), RequestError> {
        self.read_set_rows(set, find, Reason::Unavailable)
    }

    fn read_set_rows<R: Row>(
        &self,
        set: &BundleSet<R>,
        find: super::Find<'_>,
        failure_reason: Reason,
    ) -> Result<(Vec<SetRow<R>>, BundleInfo), RequestError> {
        self.report_read_deadline(self.read_stored_rows(
            &set.stored(),
            find,
            failure_reason,
            |size| self.publish_set(set, Some(size)).map(drop),
        ))
    }
}
