//! Checked cache reuse around the single live request path.
use crate::read::Read;
use crate::{
    Endpoint, Leg, Mode, Reply, RequestError,
    cache::{Cache, Entry, now},
};
use biomcp_types::{CopyOrigin, Reason};

type CachedReply<T> = (
    T,
    CopyOrigin,
    Option<i64>,
    Option<crate::ContentRange>,
    Option<crate::Pagination>,
    // An expired copy, served because its refresh failed or the run is offline.
    bool,
);

const NEGATIVE_SECONDS: u64 = 600;
enum Checked<T> {
    Positive(
        T,
        bool,
        Option<i64>,
        Option<crate::ContentRange>,
        Option<crate::Pagination>,
    ),
    Absent {
        fresh: bool,
    },
}

/// What a fresh read leaves of its time to read stored copies after the source failed.
const STORE_READ: std::time::Duration = std::time::Duration::from_secs(1);

impl Leg<'_> {
    fn fetched_origin(&self) -> CopyOrigin {
        if matches!(self.fetch.mode, Mode::Replay { .. }) {
            CopyOrigin::Archive
        } else {
            CopyOrigin::Live
        }
    }

    fn cache_result(&self, result: Result<(), crate::CacheError>) {
        if let Err(error) = result {
            let mut report = self
                .report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !report.cache_problems.contains(&error) {
                report.cache_problems.push(error);
            }
        }
    }

    pub(crate) fn cached<T: Reply>(
        &self,
        endpoint: &Endpoint,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
        live: impl FnOnce(&Leg<'_>) -> Result<crate::request::Decoded<T>, RequestError>,
    ) -> Result<CachedReply<T>, RequestError> {
        let url = prepared.url.as_str();
        if self.budget().expired() {
            return Err(self.failure(Reason::DeadlineExceeded, None).into());
        }
        if self.fetch.mode == Mode::Offline {
            return self.offline(endpoint, prepared, codec);
        }
        if codec.cache_only {
            return if self.fresh {
                Err(self.failure(Reason::Offline, None).into())
            } else {
                self.offline(endpoint, prepared, codec)
            };
        }
        let Some((cache, seconds)) = self.fetch.cache.as_ref().zip(endpoint.fresh.seconds()) else {
            return live(self).map(|decoded| self.uncached(decoded));
        };
        let mut stale = None;
        if matches!(self.fetch.mode, Mode::Live { .. } | Mode::Replay { .. })
            && (!self.fresh || endpoint.saved_after.is_some())
        {
            match self.checked_cached(cache, prepared, codec)? {
                Some(Checked::Positive(reply, true, fetched, range, pagination)) if !self.fresh => {
                    return Ok((reply, CopyOrigin::Cache, fetched, range, pagination, false));
                }
                Some(Checked::Positive(reply, _, fetched, range, pagination)) => {
                    stale = Some((reply, fetched, range, pagination))
                }
                Some(Checked::Absent { fresh: true }) if !self.fresh => {
                    return Err(self.failure(Reason::NotFound, Some(404)).into());
                }
                Some(Checked::Absent { .. }) | None => {}
            }
        }
        let short = endpoint.saved_after.filter(|_| stale.is_some());
        let answer = match short {
            Some(wait) => self.within(self.saved_wait(wait), live),
            None => live(self),
        };
        match answer {
            Ok(decoded) => self.admit_live(cache, prepared, codec, seconds, decoded),
            Err(RequestError::Source(error)) if error.reason == Reason::NotFound => {
                // A current absence replaces a formerly positive entry; no stale
                // result can override it and the provider body is never stored.
                self.cache_result(cache.write(
                    &prepared.cache_key(codec.cache_revision),
                    self.spec.source,
                    url,
                    &Entry::new(404, Vec::new(), NEGATIVE_SECONDS, codec.name()),
                    self.budget(),
                ));
                Err(error.into())
            }
            Err(RequestError::Source(error)) => {
                if codec.json_absence && error.status == Some(404) {
                    return Err(error.into());
                }
                if let Some((reply, fetched, range, pagination)) = stale
                    && !(matches!(self.spec.key, crate::KeyUse::Required(_))
                        && matches!(error.status, Some(401 | 403)))
                {
                    let now = self.budget().now();
                    let mut report = self
                        .report
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    report.stale = true;
                    if let Some(wait) = short.filter(|_| report.saved_after.is_none()) {
                        let waited = !self.fresh && error.reason == Reason::DeadlineExceeded;
                        report.saved_after = Some(if waited { wait } else { Default::default() });
                        report.saved_until = Some(now);
                    }
                    report.failures.push(error);
                    Ok((reply, CopyOrigin::Cache, fetched, range, pagination, true))
                } else {
                    Err(error.into())
                }
            }
            Err(error) => Err(error),
        }
    }

    /// What is left of the one wait that all requests of this leg share. A fresh read takes the
    /// source's own limit, less the time to read the stored copies of other pages when the rest is
    /// still enough for an ordinary answer.
    fn saved_wait(&self, ordinary: std::time::Duration) -> std::time::Duration {
        let limit = self.remaining();
        let wait = if self.fresh {
            let rest = limit.saturating_sub(STORE_READ);
            if rest < ordinary { limit } else { rest }
        } else {
            ordinary
        };
        let now = self.budget().now();
        let until = *self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .saved_until
            .get_or_insert(now.checked_add(wait).unwrap_or(now));
        until.saturating_duration_since(now)
    }

    fn uncached<T>(&self, decoded: crate::request::Decoded<T>) -> CachedReply<T> {
        let range = decoded.content_range.as_deref();
        (
            decoded.reply,
            self.fetched_origin(),
            decoded.fetched,
            range.and_then(crate::ContentRange::parse),
            decoded.pagination,
            false,
        )
    }

    fn admit_live<T: Reply>(
        &self,
        cache: &Cache,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
        seconds: u64,
        decoded: crate::request::Decoded<T>,
    ) -> Result<CachedReply<T>, RequestError> {
        let crate::request::Decoded {
            reply,
            status,
            body,
            fetched,
            content_range: range,
            pagination,
        } = decoded;
        let mut entry = Entry::new(status, body, seconds, codec.name());
        let key = prepared.cache_key(codec.cache_revision);
        if codec.json_absence && status == 404 {
            self.cache_result(cache.remove(&key, self.budget()));
        }
        // A recording without acquisition time cannot establish cache freshness.
        let Some(acquired) = fetched else {
            return Ok((
                reply,
                self.fetched_origin(),
                None,
                range.as_deref().and_then(crate::ContentRange::parse),
                pagination,
                false,
            ));
        };
        entry.fetched_at = acquired;
        entry.content_range = range;
        entry.pagination = pagination;
        if (200..300).contains(&status) && codec.cacheable(&reply) && !self.license_unchecked() {
            self.cache_result(cache.write(
                &key,
                self.spec.source,
                &prepared.url,
                &entry,
                self.budget(),
            ));
        }
        Ok((
            reply,
            self.fetched_origin(),
            fetched,
            entry
                .content_range
                .as_deref()
                .and_then(crate::ContentRange::parse),
            entry.pagination,
            false,
        ))
    }

    fn offline<T: Reply>(
        &self,
        endpoint: &Endpoint,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
    ) -> Result<CachedReply<T>, RequestError> {
        if let Some(cache) = self
            .fetch
            .cache
            .as_ref()
            .filter(|_| endpoint.fresh.seconds().is_some())
        {
            match self.checked_cached(cache, prepared, codec)? {
                Some(Checked::Positive(reply, fresh, fetched, range, pagination)) => {
                    if !fresh {
                        let mut report = self
                            .report
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        report.stale = true;
                        report.saved_after = endpoint.saved_after.map(|_| Default::default());
                    }
                    return Ok((reply, CopyOrigin::Cache, fetched, range, pagination, !fresh));
                }
                Some(Checked::Absent { fresh: true }) => {
                    return Err(self.failure(Reason::NotFound, Some(404)).into());
                }
                Some(Checked::Absent { fresh: false }) => {
                    let notice = biomcp_types::SourceNotice::RequestGuidance {
                        data_date: None,
                        message: "A previously cached not-found result has expired; current absence is unknown.".into(),
                        retry_after_seconds: None,
                    };
                    let mut report = self
                        .report
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    if !report.data_notices.contains(&notice) {
                        report.data_notices.push(notice);
                    }
                }
                None => {}
            }
        }
        Err(self.failure(Reason::Offline, None).into())
    }

    fn checked_cached<T: Reply>(
        &self,
        cache: &Cache,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
    ) -> Result<Option<Checked<T>>, RequestError> {
        let key = &prepared.cache_key(codec.cache_revision);
        let entry = match cache.read(
            key,
            codec.limit.unwrap_or(self.fetch.config.max_body),
            self.budget(),
            !matches!(self.fetch.mode, Mode::Offline | Mode::Replay { .. }),
        ) {
            Ok(entry) => entry,
            Err(crate::CacheError::Busy) => {
                self.cache_result(Err(crate::CacheError::Busy));
                None
            }
            Err(error) => return Err(error.into()),
        };
        let Some(mut entry) = entry else {
            return Ok(None);
        };
        if codec.json_absence && entry.status == 404 {
            // A status-only legacy entry cannot establish a checked absence.
            return Ok(None);
        }
        self.contain_response(prepared, &entry, &entry.body, entry.status)?;
        self.filter_cached(cache, prepared, codec, &mut entry)?;
        let fresh = entry.fresh_until > now();
        if entry.status == 404 {
            if fresh {
                self.observe_cached(prepared, codec, &entry, crate::Shape::default());
            }
            return Ok(Some(Checked::Absent { fresh }));
        }
        let reply = (entry.content_type.as_deref() == Some(codec.name())
            && codec.validate(&entry.body).is_ok())
        .then(|| codec.decode_response(&entry.body, entry.content_range.as_deref(), entry.status))
        .flatten()
        .filter(|reply| codec.cacheable(reply));
        let Some(reply) = reply else {
            // A type or limit change invalidates this entry. It is a miss and
            // cannot become a stale fallback after the live request fails.
            self.cache_result(cache.remove(key, self.budget()));
            return Ok(None);
        };
        if self.budget().expired() {
            return Err(self
                .failure(Reason::DeadlineExceeded, Some(entry.status))
                .into());
        }
        if self.fetch.config.observations.is_some() && (fresh || self.fetch.mode == Mode::Offline) {
            self.observe_cached(
                prepared,
                codec,
                &entry,
                crate::Shape::inspect(&entry.body, codec.name()),
            );
        }
        Ok(Some(Checked::Positive(
            reply,
            fresh,
            Some(entry.fetched_at),
            entry
                .content_range
                .as_deref()
                .and_then(crate::ContentRange::parse),
            entry.pagination,
        )))
    }
    fn observe_cached<T: Reply>(
        &self,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
        entry: &Entry,
        shape: crate::Shape,
    ) {
        self.observed(
            &prepared.identity,
            Some(entry.status),
            0,
            shape,
            std::time::Duration::ZERO,
            (
                std::any::type_name::<T>(),
                true,
                &prepared.url,
                codec.provenance(prepared, &entry.body, Some(entry.status)),
                None,
            ),
        );
    }

    /// Sanitize a checked positive entry before either reuse or a persistent rewrite.
    fn filter_cached<T: Reply>(
        &self,
        cache: &Cache,
        prepared: &crate::prepared::Prepared,
        codec: &Read<T>,
        entry: &mut Entry,
    ) -> Result<(), RequestError> {
        if (200..300).contains(&entry.status) {
            let filtered = codec
                .filtered_body(&entry.body)
                .map_err(|_| self.failure(Reason::BadReply, Some(entry.status)))?;
            if filtered.len() as u64 > codec.limit.unwrap_or(self.fetch.config.max_body) {
                return Err(self
                    .failure(codec.overflow_reason, Some(entry.status))
                    .into());
            }
            if filtered.as_ref() != entry.body.as_slice() {
                entry.body = filtered.into_owned();
                // Text filtered on an unfinished lookup serves this read only.
                if !self.license_unchecked() {
                    let saved = cache.write(
                        &prepared.cache_key(codec.cache_revision),
                        self.spec.source,
                        &prepared.url,
                        entry,
                        self.budget(),
                    );
                    // The next read filters the stored text again, so a held store costs nothing.
                    match saved {
                        Err(crate::CacheError::Busy) => self.cache_result(saved),
                        saved => saved?,
                    }
                }
            }
        }
        Ok(())
    }
}
