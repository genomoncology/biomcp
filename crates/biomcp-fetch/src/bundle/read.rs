//! Read admitted bundle rows from the selected store.
use super::{Bundle, BundleInfo, Find, Row, store};
use crate::{CacheError, Leg, Mode, RequestError};
use biomcp_types::Reason;
impl Leg<'_> {
    /// Inspect the admitted publisher dataset date without synchronization or a full row scan.
    pub fn stored_data_date<R: Row>(
        &self,
        bundle: &Bundle<R>,
    ) -> Result<Option<Box<str>>, RequestError> {
        self.bundle_source(bundle)?;
        let cache = self.bundle_cache()?;
        data_date::<R>(cache.bundle_first_row(bundle.name, self.budget())?)
    }
    /// Inspect the selected store metadata without reading rows, importing or synchronizing.
    pub fn stored_bundle_state<R: Row>(
        &self,
        bundle: &Bundle<R>,
    ) -> Result<biomcp_types::LocalBundleState, RequestError> {
        use biomcp_types::LocalBundleState;
        // A publisher can serve its catalog and its API from separate origins.
        if self.spec.source == bundle.spec.source && !std::ptr::eq(self.spec, bundle.spec) {
            return self
                .fetch
                .leg(bundle.spec, self.deadline)
                .stored_bundle_state(bundle);
        }
        self.bundle_source(bundle)?;
        let Some(cache) = self.fetch.cache.as_deref() else {
            return Ok(LocalBundleState::Missing);
        };
        Ok(match cache.bundle_info(bundle.name, self.budget())? {
            None => LocalBundleState::Missing,
            Some(meta) if meta.fresh_until > crate::cache::now() => LocalBundleState::Fresh,
            Some(_) => LocalBundleState::Stale,
        })
    }

    /// Find checked rows, synchronizing absent or stale data when policy permits.
    pub fn rows<R: Row>(&self, bundle: &Bundle<R>, find: Find<'_>) -> Result<Vec<R>, RequestError> {
        if self.fetch.hosted || matches!(find, Find::Then(..)) || self.is_recording() {
            return self.rows_with_info(bundle, find).map(|(rows, _)| rows);
        }
        self.report_read_deadline(
            self.prepare_rows(bundle)
                .and_then(|cache| decode(cache.bundle_rows(bundle.name, find, self.budget())?)),
        )
    }
    /// Read rows using the usual refresh policy and return metadata from the selected snapshot.
    pub fn rows_with_info<R: Row>(
        &self,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<(Vec<R>, BundleInfo), RequestError> {
        self.report_read_deadline(self.indexed_snapshot(bundle, find).and_then(|snapshot| {
            self.hosted_bundle_date(&snapshot.meta);
            Ok((decode(snapshot.rows)?, store::info(bundle, &snapshot.meta)))
        }))
    }
    fn indexed_snapshot<R: Row>(
        &self,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<store::StoredBundle, RequestError> {
        if self.is_recording() {
            return self.recorded_rows(bundle, find);
        }
        self.prepare_rows(bundle)?
            .stored_bundle(bundle.name, find, self.budget())?
            .ok_or_else(|| self.failure(Reason::Unavailable, None).into())
    }
    fn is_recording(&self) -> bool {
        matches!(self.fetch.mode, Mode::Record { .. })
    }
    fn prepare_rows<R: Row>(
        &self,
        bundle: &Bundle<R>,
    ) -> Result<&crate::cache::Cache, RequestError> {
        self.bundle_source(bundle)?;
        if self.fetch.cache.is_none() && matches!(self.fetch.mode, Mode::Offline) {
            return Err(self.failure(biomcp_types::Reason::Offline, None).into());
        }
        let cache = self.bundle_cache()?;
        // A fresh leg revalidates each bundle once, including in its concurrent children.
        let mut refreshed = self.fresh.then(|| {
            self.refreshed_bundles
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        });
        let force_fresh = refreshed
            .as_ref()
            .is_some_and(|names| !names.contains(bundle.name));
        self.import_predecessor(cache, bundle.name)?;
        let old = cache.bundle_info(bundle.name, self.budget())?;
        let replay = matches!(self.fetch.mode, Mode::Replay { .. });
        let offline = matches!(self.fetch.mode, Mode::Offline);
        let fresh = old
            .as_ref()
            .is_some_and(|m| m.fresh_until > crate::cache::now());
        if offline && old.is_none() {
            return Err(self.failure(biomcp_types::Reason::Offline, None).into());
        }
        let forced = replay || force_fresh;
        let background = old.is_some()
            && !fresh
            && !forced
            && (self.fetch.hosted || self.background_read(bundle));
        if background && !self.fetch.hosted {
            self.past_refresh(old.as_ref().and_then(|meta| meta.retrieved_at));
        }
        if !offline && !background && (!fresh || forced) {
            match self.sync_for_read(bundle, None) {
                Ok(_) => {
                    if let Some(names) = &mut refreshed {
                        names.insert(bundle.name);
                    }
                }
                Err(RequestError::Source(error))
                    if old.is_some()
                        && matches!(self.fetch.mode, Mode::Live { .. })
                        && !self.fresh =>
                {
                    let mut report = self
                        .report
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    report.stale = true;
                    report.failures.push(error);
                }
                Err(error) => return Err(error),
            }
        }
        if !forced && fresh {
            self.observe_stored_bundle(bundle);
        }
        if offline && !fresh && !self.fetch.hosted {
            self.past_refresh(old.as_ref().and_then(|meta| meta.retrieved_at));
        }
        Ok(cache)
    }
    pub(super) fn observe_stored_bundle<R: Row>(&self, bundle: &Bundle<R>) {
        let url = format!("{}{}", self.spec.base.trim_end_matches('/'), bundle.path);
        self.observed(
            &crate::retry::identity(&url),
            Some(200),
            0,
            crate::Shape::default(),
            std::time::Duration::ZERO,
            ("bundle", true, &url, crate::Provenance::default(), None),
        );
    }
    // Live readers share the last complete snapshot. Only an absent snapshot
    // waits for its first publisher, within the existing leg deadline.
    pub(super) fn sync_for_read<R: Row>(
        &self,
        bundle: &Bundle<R>,
        size: Option<&super::first::Size>,
    ) -> Result<BundleInfo, RequestError> {
        let cache = self.bundle_cache()?;
        let live = matches!(self.fetch.mode, Mode::Live { .. });
        let mut waited = false;
        loop {
            let active = live && cache.syncing(bundle.name, self.budget())?;
            if active && self.fresh {
                self.wait_for_bundle(bundle, waited)?;
                waited = true;
                continue;
            }
            if active || waited {
                if let Some(meta) = cache.bundle_info(bundle.name, self.budget())?
                    && (!self.fresh || meta.fresh_until > crate::cache::now())
                {
                    if meta.fresh_until <= crate::cache::now() {
                        self.past_refresh(meta.retrieved_at);
                    }
                    return Ok(store::info(bundle, &meta));
                }
                if active {
                    self.wait_for_bundle(bundle, waited)?;
                    waited = true;
                    continue;
                }
            }
            match self
                .sync_bundle(bundle, true, size)
                .and_then(|result| result.published(self))
            {
                Err(RequestError::Source(error))
                    if live
                        && error.reason == biomcp_types::Reason::Syncing
                        && cache.syncing(bundle.name, self.budget())? => {}
                result => return result,
            }
        }
    }
    pub(super) fn wait_for_bundle<R: Row>(
        &self,
        bundle: &Bundle<R>,
        waited: bool,
    ) -> Result<(), RequestError> {
        if !waited && self.fetch.config.observations.is_some() {
            let url = format!("{}{}", self.spec.base.trim_end_matches('/'), bundle.path);
            self.observed(
                &crate::retry::identity(&url),
                None,
                0,
                crate::Shape::default(),
                std::time::Duration::ZERO,
                (
                    "bundle-wait",
                    false,
                    &url,
                    crate::Provenance::default(),
                    None,
                ),
            );
        }
        if crate::retry::wait(std::time::Duration::from_millis(10), self.budget()) {
            Ok(())
        } else {
            self.first_notice(
                "The read ran out of time waiting for synchronization to finish.".into(),
                None,
            );
            Err(self.failure(Reason::DeadlineExceeded, None).into())
        }
    }
    /// Read the last validated local bundle; a stored copy is never refreshed on read.
    /// A first live reader waits for an active publisher within its deadline. With no
    /// copy and no publisher, a live reader fetches it once within `auto_sync_max_bytes`.
    pub fn stored_rows<R: Row>(
        &self,
        bundle: &Bundle<R>,
        find: Find<'_>,
    ) -> Result<(Vec<R>, BundleInfo), RequestError> {
        self.report_read_deadline(self.read_stored_rows(
            bundle,
            find,
            Reason::Unavailable,
            |size| self.sync_for_read(bundle, Some(size)).map(drop),
        ))
    }
    pub(super) fn read_stored_rows<R: Row>(
        &self,
        bundle: &Bundle<R>,
        find: Find<'_>,
        failure_reason: biomcp_types::Reason,
        first: impl FnOnce(&super::first::Size) -> Result<(), RequestError>,
    ) -> Result<(Vec<R>, BundleInfo), RequestError> {
        self.bundle_source(bundle)?;
        let cache = self.bundle_cache()?;
        self.import_predecessor(cache, bundle.name)?;
        let mut snapshot = cache.stored_bundle(bundle.name, find, self.budget())?;
        let mut waiting = false;
        while snapshot.is_none() {
            if !matches!(self.fetch.mode, Mode::Live { .. })
                || !cache.syncing(bundle.name, self.budget())?
            {
                // A publisher may have committed between the snapshot read and
                // the lease check. Read once more before declaring it absent.
                snapshot = cache.stored_bundle(bundle.name, find, self.budget())?;
                break;
            }
            self.wait_for_bundle(bundle, waiting)?;
            waiting = true;
            snapshot = cache.stored_bundle(bundle.name, find, self.budget())?;
        }
        // Offline and replay never fetch; a live first read fetches the missing copy (1055).
        if snapshot.is_none() && matches!(self.fetch.mode, Mode::Live { .. }) {
            self.first_fetch(bundle, failure_reason, first)?;
            snapshot = cache.stored_bundle(bundle.name, find, self.budget())?;
        }
        let store::StoredBundle { meta, rows, sample } = snapshot.ok_or_else(|| {
            self.failure(
                if matches!(self.fetch.mode, Mode::Replay { .. } | Mode::Offline) {
                    Reason::Offline
                } else {
                    failure_reason
                },
                None,
            )
        })?;
        let rows = decode(rows)?;
        if self.fetch.hosted {
            self.hosted_bundle_date(&meta);
        } else if meta.fresh_until <= crate::cache::now() {
            self.past_refresh(meta.retrieved_at);
        }
        let mut info = store::info(bundle, &meta);
        info.data_date = data_date::<R>(sample)?;
        if let Some(date) = &info.data_date {
            self.data_date(date);
        }
        Ok((rows, info))
    }
    fn hosted_bundle_date(&self, meta: &store::Meta) {
        if self.fetch.hosted {
            if meta.fresh_until <= crate::cache::now() {
                self.past_refresh(meta.retrieved_at);
            } else if self.fetch.config.hosted_bundle_refresh {
                self.hosted_copy_date(meta.retrieved_at, false);
            }
        }
    }

    pub(super) fn report_read_deadline<T>(
        &self,
        result: Result<T, RequestError>,
    ) -> Result<T, RequestError> {
        let result = self.name_busy(result);
        if matches!(result, Err(RequestError::Source(error)) if error.reason == Reason::DeadlineExceeded)
        {
            let mut report = self
                .report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if report.data_notices.is_empty() {
                report
                    .data_notices
                    .push(biomcp_types::SourceNotice::RequestGuidance {
                        message:
                            "The bundle read ran out of time at its command or source time limit."
                                .into(),
                        data_date: None,
                        retry_after_seconds: None,
                    });
            }
        }
        result
    }

    // SQLite also uses Busy when the caller has no time left for store access.
    pub(super) fn name_busy<T>(&self, result: Result<T, RequestError>) -> Result<T, RequestError> {
        if matches!(result, Err(RequestError::Cache(CacheError::Busy))) && self.budget().expired() {
            return Err(self.failure(Reason::DeadlineExceeded, None).into());
        }
        result
    }
    pub(super) fn import_predecessor(
        &self,
        cache: &crate::cache::Cache,
        name: &str,
    ) -> Result<(), RequestError> {
        if matches!(self.fetch.mode, Mode::Replay { .. })
            || self.fetch.config.replay_cache.is_some()
            || self.fetch.config.cache_predecessors.is_empty()
            || cache.bundle_info(name, self.budget())?.is_some()
        {
            return Ok(());
        }
        for path in &self.fetch.config.cache_predecessors {
            match path.try_exists() {
                Ok(false) => continue,
                Err(_) => return Err(crate::CacheError::Filesystem.into()),
                Ok(true) => {}
            }
            if cache.import_bundle(path, name, &self.fetch.config.cache_owners, self.budget())? {
                break;
            }
        }
        Ok(())
    }
    pub(super) fn bundle_source<R: Row>(&self, bundle: &Bundle<R>) -> Result<(), RequestError> {
        self.check_source()?;
        if self.licensed() {
            return Err(self.failure(biomcp_types::Reason::Rejected, None).into());
        }
        self.spec.admit(
            &format!("{}{}", self.spec.base.trim_end_matches('/'), bundle.path),
            false,
        )?;
        if self.budget().expired() {
            return Err(self
                .failure(biomcp_types::Reason::DeadlineExceeded, None)
                .into());
        }
        if !std::ptr::eq(self.spec, bundle.spec) {
            return Err(self.failure(biomcp_types::Reason::Rejected, None).into());
        }
        Ok(())
    }
    pub(super) fn bundle_cache(&self) -> Result<&crate::cache::Cache, RequestError> {
        self.fetch
            .cache
            .as_deref()
            .ok_or(crate::CacheError::Internal.into())
    }
}

pub(super) fn decode<R: Row>(rows: Vec<String>) -> Result<Vec<R>, RequestError> {
    rows.into_iter()
        .map(|row| serde_json::from_str(&row).map_err(|_| crate::CacheError::Encoding.into()))
        .collect()
}

pub(super) fn data_date<R: Row>(row: Option<String>) -> Result<Option<Box<str>>, RequestError> {
    row.map(|row| {
        serde_json::from_str::<R>(&row)
            .map(|row| row.data_date().map(Into::into))
            .map_err(|_| crate::CacheError::Encoding.into())
    })
    .transpose()
    .map(Option::flatten)
}
