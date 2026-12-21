//! Keep indexed reads on the bundle revision written to their recording.
use super::{Bundle, BundleInfo, Find, Row, download::fresh_until, parse, store};
use crate::{CacheError, Leg, ReplayCache, RequestError, cache::Cache};
use biomcp_types::Reason;
use std::collections::btree_map::Entry;

#[derive(Debug)]
pub(crate) struct RecordedBundle {
    meta: store::Meta,
    restored: Option<ReplayCache>,
}

impl Leg<'_> {
    pub(super) fn recorded_rows<R: Row>(
        &self,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<store::StoredBundle, RequestError> {
        self.bundle_source(bundle)?;
        let cache = self.bundle_cache()?;
        let mut reads = self
            .recorded_bundles
            .lock()
            .map_err(|_| CacheError::Internal)?;
        let captured = match reads.entry(bundle.name) {
            Entry::Vacant(entry) => {
                let info = self.sync_for_read(bundle, None)?;
                entry.insert(RecordedBundle::new(bundle, info)?)
            }
            Entry::Occupied(entry) => {
                self.observe_stored_bundle(bundle);
                entry.into_mut()
            }
        };
        captured.rows(self, cache, bundle, find)
    }
}

impl RecordedBundle {
    fn new<R: Row>(bundle: &Bundle<R>, info: BundleInfo) -> Result<Self, CacheError> {
        let retrieved = info.retrieved_at.ok_or(CacheError::Internal)?;
        Ok(Self {
            meta: store::Meta {
                rejections: info.rejections,
                bytes: info.bytes,
                rows: info.rows,
                fresh_until: fresh_until(bundle, retrieved),
                etag: info.etag.map(Into::into),
                modified: info.last_modified.map(Into::into),
                content_revision: info.content_revision.map(Into::into),
                retrieved_at: Some(retrieved),
            },
            restored: None,
        })
    }

    fn rows<R: Row>(
        &mut self,
        leg: &Leg<'_>,
        cache: &Cache,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<store::StoredBundle, RequestError> {
        if let Some(restored) = &self.restored {
            return self.read_restored(leg, restored, bundle, find);
        }
        if let Some(mut snapshot) = cache.stored_bundle(bundle.name, find, leg.budget())?
            && snapshot.meta.content_revision == self.meta.content_revision
        {
            snapshot.meta = self.meta.clone();
            return Ok(snapshot);
        }
        // A separate process replaced the shared copy. Restore only this capture and
        // keep the other process's publication in the ordinary cache.
        let restored = self.restore(leg, bundle)?;
        let snapshot = self.read_restored(leg, &restored, bundle, find)?;
        self.restored = Some(restored);
        Ok(snapshot)
    }

    fn restore<R: Row>(
        &self,
        leg: &Leg<'_>,
        bundle: &Bundle<R>,
    ) -> Result<ReplayCache, RequestError> {
        let url = format!("{}{}", leg.spec.base.trim_end_matches('/'), bundle.path);
        let key = crate::retry::identity(&url);
        let revision = self
            .meta
            .content_revision
            .as_deref()
            .ok_or(CacheError::Internal)?;
        let body = leg
            .fetch
            .recordings
            .captured_bundle(leg.spec.source, &key, revision)
            .map_err(RequestError::Recording)?;
        let rows = parse::rows::<R>(&body, bundle.format)
            .map_err(|_| leg.failure(Reason::BadReply, Some(200)))?;
        let restored = ReplayCache::temporary()?;
        if !restored
            .cache()
            .publish(bundle, None, &self.meta, Some(&rows), leg.budget())?
        {
            return Err(CacheError::Internal.into());
        }
        Ok(restored)
    }

    fn read_restored<R: Row>(
        &self,
        leg: &Leg<'_>,
        restored: &ReplayCache,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<store::StoredBundle, RequestError> {
        restored
            .cache()
            .stored_bundle(bundle.name, find, leg.budget())?
            .ok_or_else(|| CacheError::Internal.into())
    }
}
