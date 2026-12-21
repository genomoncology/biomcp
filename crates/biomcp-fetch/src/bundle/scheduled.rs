//! Due checks for server-owned refreshes of already admitted bundles.
use super::{Bundle, BundleInfo, BundleSet, Row};
use crate::{Fetch, Freshness, Mode, RequestError, SourceSpec};
use std::time::Duration;

/// A declared bundle or complete set that can be refreshed by a server.
pub trait ScheduledBundle: Sync {
    /// The underlying publisher, store name and declared refresh period.
    fn declaration(&self) -> (&'static SourceSpec, &'static str, Freshness);

    /// Run the ordinary explicit sync, with its existing budget and publication checks.
    fn synchronize(&self, fetch: &Fetch) -> Result<BundleInfo, RequestError>;

    /// Refresh a due stored copy and report when to check again.
    fn refresh_if_due(
        &self,
        fetch: &Fetch,
        interval: Option<Duration>,
    ) -> (Duration, Result<Option<BundleInfo>, RequestError>) {
        let (spec, name, fresh) = self.declaration();
        let period = fresh.seconds().unwrap_or_default();
        let interval = interval
            .filter(|duration| !duration.is_zero())
            .unwrap_or(Duration::from_secs(period));
        if !matches!(fetch.mode, Mode::Live { .. }) || fetch.disabled(spec.source) {
            return (interval, Ok(None));
        }
        let leg = fetch.sync_leg(spec);
        // A 304 advances the freshness deadline but preserves the acquisition date.
        // Measure the interval from that last check, including after a restart.
        let due = leg.bundle_cache().and_then(|cache| {
            Ok(cache.bundle_info(name, leg.budget())?.map(|meta| {
                let checked = meta.fresh_until.saturating_sub_unsigned(period);
                checked
                    .saturating_add_unsigned(interval.as_secs())
                    .saturating_sub(crate::cache::now())
            }))
        });
        match due {
            Ok(Some(wait @ 1..)) => (Duration::from_secs(wait as u64), Ok(None)),
            Ok(Some(_)) => (interval, self.synchronize(fetch).map(Some)),
            // First reads still own initial acquisition. Recheck soon in case a reader creates it.
            Ok(None) => {
                let recheck =
                    Duration::from_secs(fetch.config.hosted_bundle_recheck_seconds.get().into());
                (interval.min(recheck), Ok(None))
            }
            Err(error) => (interval, Err(error)),
        }
    }
}

impl<R: Row + Sync> ScheduledBundle for Bundle<R> {
    fn declaration(&self) -> (&'static SourceSpec, &'static str, Freshness) {
        (self.spec, self.name, self.fresh)
    }

    fn synchronize(&self, fetch: &Fetch) -> Result<BundleInfo, RequestError> {
        fetch.sync(self)
    }
}

impl<R: Row + Sync> ScheduledBundle for BundleSet<R> {
    fn declaration(&self) -> (&'static SourceSpec, &'static str, Freshness) {
        (self.spec, self.name, self.fresh)
    }

    fn synchronize(&self, fetch: &Fetch) -> Result<BundleInfo, RequestError> {
        fetch.sync_set(self)
    }
}
