//! Built-in transport configuration values.
use crate::{FetchConfig, Mode, Network, RateShare, Secrets, SourcePacing, grpc};
use std::{collections::BTreeMap, num::NonZeroU32, time::Duration};

const DEFAULT_HOSTED_BUNDLE_RECHECK_SECONDS: NonZeroU32 = NonZeroU32::new(60).unwrap();
const DEFAULT_HOSTED_BUNDLE_START_DELAY_SECONDS: NonZeroU32 = NonZeroU32::new(300).unwrap();

impl Default for FetchConfig {
    fn default() -> Self {
        Self {
            rate_share: RateShare::default(),
            source_pacing: SourcePacing::default(),
            grpc_limits: grpc::Limits::default(),
            observations: None,
            cache_owners: Vec::new(),
            disabled_sources: Default::default(),
            disabled_uses: Default::default(),
            secrets: Secrets::default(),
            cache: None,
            cache_wait: crate::cache::OPEN_WAIT,
            cache_predecessors: Vec::new(),
            mode: Mode::default(),
            replay_cache: None,
            proxy: None,
            network: Network::default(),
            max_body: 8 * 1024 * 1024,
            source_deadlines: BTreeMap::new(),
            source_deadline_all: None,
            // Fits GTR, the largest sync (252 MB, 782,774 rows), on a 1 MB/s connection: about
            // 250 seconds to download plus 49 seconds for a release build or 181 for a debug
            // build to check and store it (1429, measured on the build machine).
            sync_budget: Duration::from_secs(600),
            auto_sync_retry_seconds: 60,
            hosted_bundle_refresh: false,
            hosted_bundle_recheck_seconds: DEFAULT_HOSTED_BUNDLE_RECHECK_SECONDS,
            hosted_bundle_start_delay_seconds: DEFAULT_HOSTED_BUNDLE_START_DELAY_SECONDS,
            auto_sync_max_bytes: 32 * 1024 * 1024,
            reply_cache_max_bytes: crate::cache::REPLY_CACHE_MAX_BYTES,
            source_data_max_age_days: 365,
            isolate: None,
        }
    }
}
