//! Checked blocking source requests with explicit configuration and deadlines.
#[cfg(test)]
extern crate self as biomcp_fetch;

mod cancellation;
pub mod grpc;
mod observe;
pub use cancellation::Cancellation;
mod observe_context;
pub use observe::{MAX_OBSERVATIONS, Observation, Observations, Shape};
pub use observe_context::{Identities, Provenance};
mod batch;
mod bundle;
mod cache;
mod cache_access;
mod trial_cursor;
pub use trial_cursor::TrialCursorKey;
mod cleanup;
pub use cleanup::clean_incompatible_files;
mod config_default;
mod sqlite_diagnostic;
mod store_size;
pub use cache_access::CacheAccess;
#[doc(hidden)]
pub use observe::record_sqlite_error;
#[doc(hidden)]
pub use sqlite_diagnostic::SQLITE_DIAGNOSTICS;
mod cache_request;
mod containment;
mod deadline;
mod isolate;
mod key_check;
pub use isolate::{Contained, Isolate, IsolatedRead, Isolator};
mod declaration;
mod destination;
mod hosts;
pub use hosts::Destinations;
mod error;
mod network;
mod prepared;
mod privacy;
mod tls;
pub use network::{Certificates, Network};
pub use tls::TlsCause;
mod quota;
mod read;
mod record;
mod request;
pub use read::Read;
mod call;
pub use call::{Absent, Input, JsonBody, Received};
pub use xml::Bytes;
mod retry;
mod secret;
mod wire_request;
pub mod xml;

/// Original JSON row bytes carried through a typed transport document boundary.
pub use serde_json::value::RawValue;

pub use batch::MAX_BATCH_WORKERS;
pub use bundle::{
    Bundle, BundleInfo, BundlePart, BundleRejection, BundleSet, BundleSync, DocumentMedia, Find,
    KeyKind, Keys, MAX_BUNDLE_BYTES, Row, RowFormat, ScheduledBundle, ScheduledRefresh, SetRow,
    SetRows, bundle_sha256, decode_bundle_document, encode_bundle_row,
};
pub use cache::sql_deadline as configure_sqlite_deadline;
pub use cache::{CACHE_NAMESPACE_VERSION, STALE_GRACE_SECONDS, SchemaOwner, VERSION, check_owners};
pub use deadline::{CommandDeadline, Deadline, LocalDeadline};
pub use declaration::{
    Arg, Credential, Endpoint, Freshness, KeyPlace, KeyUse, PathSegment, SecretName, SourceSpec,
    Terms,
};
pub use error::{
    BadReply, CacheError, FetchError, InputError, RecordError, RequestError, SourceError, bad_reply,
};
pub use quota::{
    InvalidRateShare, PACED_CEILING, PacingOverride, PacingRate, Quota, Rate, RateShare, SourceKey,
    SourcePacing,
};
pub use record::{ReplayCache, addresses::caller_address_offset};
pub use secret::{KeyFingerprint, Secret, Secrets};
use std::{collections::BTreeMap, fmt, time::Duration};

/// A decoded response must verify that it contains a usable answer.
pub trait Reply: serde::de::DeserializeOwned {
    /// Refuse provider error envelopes and incomplete answers.
    fn check(&self) -> Result<(), BadReply>;
    /// Publisher dataset date, distinct from record events and local retrieval.
    fn data_date(&self) -> Option<String> {
        None
    }
    /// Source-given identities used to discover dependent requests, only for explicit reply types.
    fn discovery(&self) -> Option<Identities> {
        None
    }
    /// Complete checked provider sequences when discovery spans identifier namespaces.
    fn discoveries(&self) -> Option<Vec<Identities>> {
        None
    }
    /// Explicit namespace and ID parameter used by this dependent request.
    fn input_parameter() -> Option<(&'static str, &'static str)> {
        None
    }
    /// Refuse a successful-looking body on an error status. Explicit validation-reply types may accept only their checked rejection form.
    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        if (200..300).contains(&status) {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

/// Explicit transport configuration. Construction reads no environment settings.
#[derive(Debug)]
pub struct FetchConfig {
    /// This process's share of provider rates in hosted mode.
    pub rate_share: RateShare,
    /// Checked source-specific rates and simultaneous request counts.
    pub source_pacing: SourcePacing,
    /// Bounded streaming RPC resources, independent of blocking HTTP requests.
    pub grpc_limits: grpc::Limits,
    /// Explicit bounded wire summaries, disabled by default.
    pub observations: Option<std::sync::Arc<Observations>>,
    /// Other schema owners checked before any cache mutation.
    pub cache_owners: Vec<SchemaOwner>,
    /// Source identities switched off before keys, caches, replay or requests.
    pub disabled_sources: std::collections::BTreeSet<biomcp_types::Source>,
    /// Component terms categories switched off by the same source policy.
    pub disabled_uses: std::collections::BTreeSet<biomcp_types::Use>,
    /// Configured credentials.
    pub secrets: Secrets,
    /// Explicit SQLite cache path; absence disables storage.
    pub cache: Option<std::path::PathBuf>,
    /// Longest wait to open `cache` while another process holds it or sets it up: the command budget.
    pub cache_wait: Duration,
    /// Explicit older files checked only when an allowed bundle read misses.
    pub cache_predecessors: Vec<std::path::PathBuf>,
    /// Live request policy.
    pub mode: Mode,
    /// Owned case cache for replay writes or later offline reads.
    pub replay_cache: Option<ReplayCache>,
    /// Explicit HTTP proxy URL, redacted when formatted.
    pub proxy: Option<Secret>,
    /// Checked environment routes and additive trust certificates.
    pub network: Network,
    /// Maximum encoded request and decoded response bytes, each bounded independently.
    pub max_body: u64,
    /// Independent explicit bundle synchronization budget.
    pub sync_budget: Duration,
    /// Maximum automatically downloaded bundle bytes.
    pub auto_sync_max_bytes: u64,
    /// Seconds to wait after an unsuccessful automatic first fetch.
    pub auto_sync_retry_seconds: u32,
    /// State the dates of the snapshots selected by scheduled hosted readers.
    pub hosted_bundle_refresh: bool,
    /// Seconds between hosted schedule checks for a bundle without a stored copy.
    pub hosted_bundle_recheck_seconds: std::num::NonZeroU32,
    /// Seconds a server waits after it starts before its first scheduled bundle refresh.
    pub hosted_bundle_start_delay_seconds: std::num::NonZeroU32,
    /// Maximum stored reply body bytes, enforced when a reply is written.
    pub reply_cache_max_bytes: u64,
    /// Days after a publisher dataset date before replies flag old data.
    pub source_data_max_age_days: u32,
    /// Per-source budget overrides.
    pub source_deadlines: BTreeMap<biomcp_types::Source, Duration>,
    /// Budget for every source without its own override; each source's declared one when unset.
    pub source_deadline_all: Option<Duration>,
    /// Where hostile input is read outside this process; none reads it in this process.
    pub isolate: Option<std::sync::Arc<Isolator>>,
}

/// One blocking client shared across source legs.
#[expect(
    clippy::disallowed_types,
    reason = "Reserve each bundle replay import once per Fetch"
)]
#[derive(Clone)]
pub struct Fetch {
    secrets: std::sync::Arc<Secrets>,
    trial_cursor_key: Option<std::sync::Arc<TrialCursorKey>>,
    hosted: bool,
    agents: std::sync::Arc<network::Agents>,
    tls: std::sync::Arc<rustls::ClientConfig>,
    grpc_worker: std::sync::Arc<grpc::Worker>,
    cancelled: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    call_end: Option<cancellation::CallEnd>,
    mode: Mode,
    limiters: std::sync::Arc<quota::Limiters>,
    cache: Option<std::sync::Arc<cache::Cache>>,
    cache_waited: Duration,
    cache_charge: Duration,
    recordings: std::sync::Arc<record::Recordings>,
    clock: Option<std::sync::Arc<deadline::VirtualClock>>,
    config: std::sync::Arc<FetchConfig>,
    background_refresh: Option<std::sync::Arc<BundleRefresh>>,
    first_download_notice: Option<fn(&str)>,
    bundle_imports: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<&'static str>>>,
    disabled_sources: std::collections::BTreeSet<biomcp_types::Source>,
    disabled_uses: std::collections::BTreeSet<biomcp_types::Use>,
    commercial_studies_only: bool,
}

#[expect(
    clippy::disallowed_types,
    reason = "The server owns and joins at most one refresh worker per declared bundle"
)]
struct BundleRefresh {
    cancellation: Cancellation,
    running:
        std::sync::Mutex<std::collections::BTreeMap<&'static str, std::thread::JoinHandle<()>>>,
}
impl fmt::Debug for Fetch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fetch")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl Fetch {
    /// Bounded nonfatal settings notices for local health diagnostics.
    pub fn configuration_health(&self) -> Option<&biomcp_types::ConfigurationHealth> {
        self.config.network.configuration()
    }
    /// Open a client using platform TLS roots and only the supplied proxy.
    pub fn open(mut config: FetchConfig) -> Result<Self, FetchError> {
        if config.max_body == u64::MAX {
            return Err(FetchError::BodyLimit);
        }
        let tls = std::sync::Arc::new(config.network.tls_configuration()?);
        let grpc_worker = std::sync::Arc::new(grpc::Worker::new(tls.clone(), config.grpc_limits)?);
        let agents = network::Agents::new(&config.network, config.proxy.as_ref(), tls.clone())?;
        if matches!(config.mode, Mode::Replay { .. }) && config.replay_cache.is_none() {
            config.replay_cache = Some(
                ReplayCache::temporary_with_owners(&config.cache_owners)
                    .map_err(FetchError::Cache)?,
            );
        }
        let recordings = record::Recordings::open(&config.mode).map_err(FetchError::Recording)?;
        let mut cache_waited = Duration::ZERO;
        let cache = if matches!(config.mode, Mode::Replay { .. } | Mode::Offline)
            && config.replay_cache.is_some()
        {
            config.replay_cache.as_ref().map(|cache| cache.cache())
        } else if matches!(config.mode, Mode::Replay { .. }) {
            None
        } else if let Some(path) = config.cache.as_deref() {
            let (cache, waited) =
                cache::Cache::open_with_wait(path, &config.cache_owners, config.cache_wait)
                    .map_err(FetchError::Cache)?;
            cache_waited = waited;
            Some(std::sync::Arc::new(
                cache.with_ceiling(config.reply_cache_max_bytes),
            ))
        } else {
            None
        };
        let clock =
            matches!(config.mode, Mode::Replay { .. }).then(deadline::VirtualClock::default);
        Ok(Self {
            secrets: std::sync::Arc::new(std::mem::take(&mut config.secrets)),
            trial_cursor_key: None,
            hosted: false,
            agents: std::sync::Arc::new(agents),
            grpc_worker,
            tls,
            cancelled: None,
            call_end: None,
            mode: std::mem::take(&mut config.mode),
            cache,
            cache_waited,
            cache_charge: Duration::ZERO,
            recordings: std::sync::Arc::new(recordings),
            clock: clock.map(std::sync::Arc::new),
            disabled_sources: config.disabled_sources.clone(),
            disabled_uses: config.disabled_uses.clone(),
            commercial_studies_only: false,
            config: std::sync::Arc::new(config),
            limiters: std::sync::Arc::default(),
            background_refresh: None,
            first_download_notice: None,
            bundle_imports: std::sync::Arc::default(),
        })
    }

    /// Whether this command explicitly forbids upstream requests.
    pub fn is_offline(&self) -> bool {
        matches!(self.mode, Mode::Offline)
    }
    /// Whether this client serves hosted requests where callers cannot run local sync commands.
    pub fn is_hosted(&self) -> bool {
        self.hosted
    }
    /// Whether the explicit source policy prevents every read and request.
    pub fn disabled(&self, source: biomcp_types::Source) -> bool {
        self.disabled_sources.contains(&source)
    }
    /// Preserve every explicit source restriction in generated follow-up commands.
    pub fn disabled_sources(&self) -> impl Iterator<Item = biomcp_types::Source> + '_ {
        self.disabled_sources.iter().copied()
    }

    /// Restrict a command while retaining shared quotas, clocks, recordings and connections.
    /// Existing source restrictions cannot be removed.
    pub fn restrict_sources(
        &self,
        disabled: std::collections::BTreeSet<biomcp_types::Source>,
    ) -> Self {
        let mut restricted = self.clone();
        restricted.disabled_sources.extend(disabled);
        restricted
    }

    /// Whether a component category was explicitly switched off.
    pub fn disabled_use(&self, usage: biomcp_types::Use) -> bool {
        self.disabled_uses.contains(&usage)
    }
    /// Preserve component group restrictions in generated follow-up commands.
    pub fn disabled_uses(&self) -> impl Iterator<Item = biomcp_types::Use> + '_ {
        self.disabled_uses.iter().copied()
    }
    /// Add component restrictions without changing source policy or shared resources.
    pub fn restrict_uses(&self, disabled: std::collections::BTreeSet<biomcp_types::Use>) -> Self {
        let mut restricted = self.clone();
        restricted.disabled_uses.extend(disabled);
        restricted
    }

    /// Apply the restricted hosted mode's study-level commercial-use policy.
    pub fn restrict_studies(&self) -> Self {
        let mut restricted = self.clone();
        restricted.commercial_studies_only = true;
        restricted
    }
    /// Whether reviewed study restrictions must be enforced on this request.
    pub fn commercial_studies_only(&self) -> bool {
        self.commercial_studies_only
    }

    /// Replace this command's credentials while retaining every shared transport resource.
    /// Other concurrent calls keep their own immutable credential snapshot.
    pub fn with_secrets(&self, secrets: Secrets) -> Self {
        let mut fetch = self.clone();
        fetch.secrets = std::sync::Arc::new(secrets);
        fetch
    }

    /// Report whether a configured credential is nonempty without exposing it.
    pub fn has_key(&self, name: SecretName) -> bool {
        self.secrets.get(name).is_some()
    }

    /// Create a real deadline or an initial replay budget for independent legs.
    pub fn deadline(&self, budget: Duration) -> Deadline<'_> {
        Deadline::start(self.bounded_budget(budget), self.clock.as_deref())
            .with_cancellation(self.cancelled.as_ref())
    }

    /// Own a sequential command's replay origin without changing independent leg consumers.
    pub fn command_deadline(&self, budget: Duration) -> CommandDeadline<'_> {
        CommandDeadline::start(self.bounded_budget(budget), self.clock.as_deref())
            .with_cancellation(self.cancelled.as_ref())
    }
    /// Start a command that calls `spec`, with the larger of the caller's budget and the source's
    /// declared one. A hosted call's end lengthens to match; a fixed caller limit or a cancel still wins.
    pub fn source_command_deadline(
        &self,
        spec: &SourceSpec,
        caller: Duration,
    ) -> CommandDeadline<'_> {
        self.command_deadline(self.source_budget(spec, caller))
    }
    /// The budget for work that may call `spec`, as [`Self::source_command_deadline`] takes it;
    /// pass it to [`Self::deadline`] for independent legs.
    pub fn source_budget(&self, spec: &SourceSpec, caller: Duration) -> Duration {
        let budget = spec.budget_for(caller);
        if spec.command_budget.is_some()
            && let Some(end) = &self.call_end
        {
            end.lengthen(budget);
        }
        budget
    }
    fn bounded_budget(&self, budget: Duration) -> Duration {
        let budget = budget.saturating_sub(self.cache_charge);
        self.call_end
            .as_ref()
            .map_or(budget, |end| budget.min(end.remaining()))
    }

    /// Start a leg capped by this source's budget.
    /// Replay legs spend independent virtual budgets and share provider quota schedules.
    /// Requests reject deadlines from a different clock domain or replay client.
    pub fn leg<'a>(&'a self, spec: &'static SourceSpec, deadline: Deadline<'a>) -> Leg<'a> {
        self.leg_within(spec, deadline, Duration::ZERO)
    }
    #[expect(
        clippy::disallowed_types,
        reason = "Create the shared leg report lock without holding it during request work"
    )]
    pub(crate) fn leg_within<'a>(
        &'a self,
        spec: &'static SourceSpec,
        deadline: Deadline<'a>,
        extra: Duration,
    ) -> Leg<'a> {
        let cap = self.source_limit(spec).saturating_add(extra);
        let no_key = !self.disabled(spec.source)
            && match spec.key {
                KeyUse::Required(credential) => self.secrets.get(credential.secret).is_none(),
                _ => false,
            };
        Leg {
            fetch: self,
            spec,
            deadline: deadline.child(cap),
            opened_end: deadline.end(),
            clock: deadline.fork(),
            wrong_clock: !deadline.matches(self.clock.as_deref()),
            no_key,
            report: std::sync::Arc::new(std::sync::Mutex::new(LegReport::default())),
            nested_batch: false,
            single_attempt: false,
            refreshed_bundles: Default::default(),
            recorded_bundles: Default::default(),
            fresh: matches!(self.mode, Mode::Live { fresh: true }),
        }
    }
}

/// One source's requests under a shared absolute deadline.
#[expect(
    clippy::disallowed_types,
    reason = "Keep typed report state shared across concurrent requests; never hold its lock during request work"
)]
#[derive(Debug)]
pub struct Leg<'a> {
    fetch: &'a Fetch,
    spec: &'static SourceSpec,
    deadline: Deadline<'a>,
    /// The end of the deadline the leg was opened under, before the source's own cap.
    opened_end: std::time::Instant,
    clock: Option<deadline::VirtualClock>,
    wrong_clock: bool,
    no_key: bool,
    report: std::sync::Arc<std::sync::Mutex<LegReport>>,
    nested_batch: bool,
    single_attempt: bool,
    fresh: bool,
    refreshed_bundles: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<&'static str>>>,
    recorded_bundles: std::sync::Arc<
        std::sync::Mutex<
            std::collections::BTreeMap<&'static str, bundle::recorded::RecordedBundle>,
        >,
    >,
}

/// Request policy for live provider access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Capture each provider response in a new or empty directory.
    Record {
        /// Exclusive capture directory.
        dir: std::path::PathBuf,
    },
    /// Read only captured exchanges with virtual time.
    Replay {
        /// Existing recording directory.
        dir: std::path::PathBuf,
    },
    /// Serve only checked cache entries, including stale positive replies.
    Offline,
    /// Request a provider using the checked cache policy.
    Live {
        /// Skip cached reads and stale fallback.
        fresh: bool,
    },
}
impl Default for Mode {
    fn default() -> Self {
        Self::Live { fresh: false }
    }
}

/// The retained stale state of a completed source leg.
#[derive(Debug, Default)]
pub struct LegReport {
    /// Publisher dataset dates, age assessments and fixed cache-knowledge guidance.
    pub data_notices: Vec<biomcp_types::SourceNotice>,
    /// Body bytes read from HTTP in this leg, excluding cache and replay.
    pub(crate) downloaded_bytes: u64,
    /// Whether source pacing admitted any request; false means the source was never asked.
    pub(crate) asked: bool,
    /// Successful replies with their canonical identity and original fetch time.
    pub replies: Vec<ReplyMetadata>,
    /// Acquisition receipts selected for the caller's source outcome.
    pub copies: Vec<biomcp_types::CopyReceipt>,
    /// Registry version from a separate version-only request.
    pub registry_version: Option<biomcp_types::RegistryVersion>,
    /// Whether any request served a checked stale reply.
    pub stale: bool,
    /// Typed failures behind stale replies, and the reason a bundle read stopped on a busy store.
    pub failures: Vec<SourceError>,
    /// Cache failures that did not invalidate the checked provider answer.
    pub cache_problems: Vec<CacheError>,
    /// A license lookup did not settle every paper, so this leg stored no reply.
    pub license_unchecked: bool,
    /// The source's own time limit, when it ended this leg's wait before the command's did (1516).
    pub source_limit: Option<Duration>,
    /// The short wait after which a stored copy was served instead of a newer reply, zero when no
    /// short wait applied: offline, or after a fresh read failed.
    pub saved_after: Option<Duration>,
    /// When this leg stops waiting beside stored copies: after one wait, or once a copy was served.
    pub(crate) saved_until: Option<std::time::Instant>,
    /// The key a publisher refused during this leg.
    pub rejected_key: Option<RejectedKey>,
}
mod rejected_key;
pub use rejected_key::{KeyHolder, RejectedKey};
mod data_age;
pub use data_age::{
    BundleCopy, BundleNotice, BundleUpdate, CopyRowDate, ReplyMetadata, Unrefreshed, dataset_day,
};
impl Leg<'_> {
    /// Keep this leg's replies out of the cache: text filtered on an unfinished
    /// license lookup is not the source's answer and cannot recover once stored.
    pub fn note_license_unchecked(&self) {
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .license_unchecked = true;
    }
    pub(crate) fn license_unchecked(&self) -> bool {
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .license_unchecked
    }
    /// The source declaration this leg was opened for; its endpoints must come from it.
    pub fn spec(&self) -> &'static SourceSpec {
        self.spec
    }
    /// Whether this leg sent its source any request since its last report. A leg that ran out of
    /// time in its publisher's queue never did.
    pub fn asked(&self) -> bool {
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .asked
    }
    /// Run a metadata dependency within `cap` and its source's own limit (1038), from this leg's
    /// replay time, charged back here. Its `command_remaining` measures against this leg's capped end.
    pub fn dependency<T>(
        &self,
        spec: &'static SourceSpec,
        cap: Duration,
        operation: impl FnOnce(&Leg<'_>) -> T,
    ) -> T {
        let budget = self.budget();
        let mut leg = self.fetch.leg(spec, self.deadline);
        leg.clock = self.clock.as_ref().map(deadline::VirtualClock::detached);
        let cap = cap.min(self.fetch.source_limit(spec));
        leg.deadline = self.deadline.until(budget.child(cap).end());
        let started = leg.remaining();
        let result = operation(&leg);
        self.budget()
            .advance(started.saturating_sub(leg.remaining()));
        result
    }
    /// Run a step of this leg for at most `wait`, sharing its report and charging its time here.
    pub fn within<T>(&self, wait: Duration, operation: impl FnOnce(&Leg<'_>) -> T) -> T {
        let mut leg = self.branch();
        leg.nested_batch = self.nested_batch;
        leg.deadline = self.deadline.until(self.budget().child(wait).end());
        let started = leg.remaining();
        let result = operation(&leg);
        self.budget()
            .advance(started.saturating_sub(leg.remaining()));
        result
    }
    /// Inspect the same source policy without opening another transport leg.
    pub fn disabled_source(&self, source: biomcp_types::Source) -> bool {
        self.fetch.disabled(source)
    }
    /// Inspect the same component policy before choosing a source projection.
    pub fn disabled_use(&self, usage: biomcp_types::Use) -> bool {
        self.fetch.disabled_use(usage)
    }
    /// Bypass cached reads and stale fallback for this leg and its batch children. An endpoint with
    /// `saved_after` still falls back to its stored copy when the source fails.
    /// The process policy cannot be weakened by a call.
    pub fn fresh(mut self, fresh: bool) -> Self {
        self.fresh |= fresh;
        self
    }
    /// Try each request once. Stop a sequence of reads if an expired copy masks a failure.
    pub fn single_attempt(mut self) -> Self {
        self.single_attempt = true;
        self
    }
    /// Whether this leg was asked to refresh cached or stored data.
    pub fn is_fresh(&self) -> bool {
        self.fresh
    }
    /// Whether this leg forbids upstream network requests.
    pub fn is_offline(&self) -> bool {
        self.fetch.is_offline()
    }
    /// Whether this leg runs on the hosted service, where callers cannot run local sync commands.
    pub fn is_hosted(&self) -> bool {
        self.fetch.is_hosted()
    }
    pub(crate) fn budget(&self) -> Deadline<'_> {
        self.clock.iter().for_each(deadline::VirtualClock::follow);
        self.deadline.bind(self.clock.as_ref())
    }
    /// Return the budget left on the deadline this leg was opened under, on this leg's clock.
    /// A command joins its replay time through this: the source's cap is not time spent (1034).
    pub fn command_remaining(&self) -> Duration {
        self.budget().until(self.opened_end).remaining()
    }
    /// Open a leg for another declaration of the same source within this leg's deadline.
    /// It joins the command clock; `command_remaining` measures against this leg's capped end.
    pub fn sibling(&self, spec: &'static SourceSpec) -> Self {
        debug_assert_eq!(
            spec.source, self.spec.source,
            "sibling legs share one source"
        );
        self.fetch.leg(spec, self.deadline).fresh(self.fresh)
    }
    /// Finish the leg without clearing failures after later successful requests.
    pub fn finish(self) -> LegReport {
        self.take_report()
    }
    /// Drain one read's report while retaining the source deadline and refreshed bundles.
    /// Call only after all requests contributing to that read have joined.
    pub fn take_report(&self) -> LegReport {
        let mut report = std::mem::take(
            &mut *self
                .report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        report.source_limit = self.binding_source_limit();
        report
    }
}

mod pagination;
pub use pagination::Pagination;
mod counted;
pub use counted::ContentRange;

mod request_body;

#[cfg(test)]
#[path = "../tests/transport/tls_builds.rs"]
mod tls_build_tests;
