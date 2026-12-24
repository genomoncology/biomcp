//! The process argument and settings boundary.
mod mcp;
pub(crate) use mcp::{
    hosted_bundle_refresh, mcp_catalog, mcp_compact_research_tools, mcp_skills, mcp_typed_budget,
};
pub(crate) mod credentials;
pub(crate) mod key_file;
mod pacing;
pub(crate) mod timeouts;
use crate::grammar::Globals;
use biomcp_fetch::{
    Fetch, FetchConfig, Mode, ReplayCache, Secret, SecretName, Secrets, TrialCursorKey,
};
use std::{ffi::OsString, fs, path::PathBuf, sync::Arc, time::Duration};
#[cfg(test)]
mod credential_reads_tests;

pub(crate) mod file;
use file::ConfigFile;
pub(crate) use file::{
    ConfigError, McpCatalog, ReplyForm, ToolMode, drug_batch_bytes, trial_batch_bytes,
};

pub(crate) const DEFAULT_HTTP_CAPACITY: usize = 8;
const TRIAL_CURSOR_KEY_ENV: &str = "BIOMCP_TRIAL_CONTINUATION_KEY";

/// A stdio server serves one agent, and agents fan out: the 2026-11-07 bench
/// agent sent at least 24 calls at once. Source pacing already bounds upstream
/// load, so this ceiling bounds only local worker threads.
pub(crate) const DEFAULT_MCP_CAPACITY: usize = 32;

pub(crate) fn mcp_capacity(settings: &Settings) -> usize {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.mcp_max_calls)
        .map_or(DEFAULT_MCP_CAPACITY, std::num::NonZeroUsize::get)
}

/// A call over the limit waits this long for a turn, and never past its own
/// deadline. Half the default command budget leaves a queued call time to run.
pub(crate) const DEFAULT_QUEUE_WAIT: Duration = Duration::from_secs(10);

pub(crate) fn queue_wait(settings: &Settings) -> Duration {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.mcp_queue_wait_seconds)
        .map_or(DEFAULT_QUEUE_WAIT, |seconds| {
            Duration::from_secs(u64::from(seconds))
        })
}

/// A stdio call over the limit waits in memory, so the queue holds at most this
/// many: four times the default call limit takes a burst of 160 calls at once.
pub(crate) const DEFAULT_QUEUE_LENGTH: usize = 128;

pub(crate) fn queue_length(settings: &Settings) -> usize {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.mcp_queue_max_calls)
        .unwrap_or(DEFAULT_QUEUE_LENGTH)
}

/// A waiting HTTP call keeps its connection, so the default leaves one
/// connection to wait behind each running call.
pub(crate) fn http_capacity(
    globals: &Globals,
    settings: &Settings,
) -> Result<(usize, usize), ConfigError> {
    let file = configured(settings)?;
    let calls = globals
        .http_max_calls
        .or_else(|| file.and_then(|f| f.http_max_calls))
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(DEFAULT_HTTP_CAPACITY);
    let connections = globals
        .http_max_connections
        .or_else(|| file.and_then(|f| f.http_max_connections))
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(calls.saturating_mul(2));
    if connections < calls || connections > (usize::MAX - 1) / 2 {
        return Err(ConfigError::field("http_max_connections"));
    }
    Ok((calls, connections))
}

pub(crate) fn hosted_max_use(
    settings: &Settings,
) -> Result<crate::command::DeclaredUse, ConfigError> {
    Ok(configured(settings)?
        .and_then(|file| file.hosted_max_use)
        .unwrap_or_default())
}

pub(crate) fn mcp_reply_form(settings: &Settings) -> ReplyForm {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.mcp_reply_form)
        .unwrap_or(ReplyForm::Both)
}

pub(crate) const DEFAULT_TYPED_ENUM_LIMIT: usize = 30;

pub(crate) fn mcp_typed_schema_options(settings: &Settings) -> (bool, usize) {
    let file = settings.as_ref().ok().and_then(Option::as_ref);
    (
        file.and_then(|f| f.mcp_typed_output_schema).unwrap_or(true),
        file.and_then(|f| f.mcp_typed_enum_limit)
            .unwrap_or(DEFAULT_TYPED_ENUM_LIMIT),
    )
}

pub(crate) fn mcp_tool_mode(globals: &Globals, settings: &Settings) -> ToolMode {
    globals
        .mcp_tool_mode
        .or_else(|| {
            settings
                .as_ref()
                .ok()
                .and_then(Option::as_ref)
                .and_then(|file| file.mcp_tool_mode)
        })
        .unwrap_or_default()
}

pub(crate) type Settings = Result<Option<ConfigFile>, ConfigError>;

fn configured(settings: &Settings) -> Result<Option<&ConfigFile>, ConfigError> {
    settings.as_ref().map(Option::as_ref).map_err(Clone::clone)
}
pub(crate) fn http_hosts(settings: &Settings) -> Result<Vec<String>, ConfigError> {
    Ok(configured(settings)?
        .and_then(|file| file.http.as_ref())
        .map(|http| http.allowed_hosts.clone())
        .unwrap_or_default())
}
#[expect(
    clippy::disallowed_methods,
    reason = "Arguments enter only at the command boundary"
)]
pub(crate) fn arguments() -> Vec<OsString> {
    std::env::args_os().skip(1).collect()
}
#[expect(
    clippy::disallowed_methods,
    reason = "Only the settings boundary reads the process environment"
)]
fn environment(name: &str) -> Result<Option<String>, ConfigError> {
    match std::env::var(name) {
        Ok(value) => Ok((!value.is_empty()).then_some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(ConfigError::field(name)),
    }
}

fn variable(name: &str) -> Result<Option<PathBuf>, ConfigError> {
    environment(name).map(|value| value.map(PathBuf::from))
}

pub(crate) fn retired_study_directory() -> bool {
    match variable("BIOMCP_STUDY_DIR") {
        Ok(value) => value.is_some(),
        Err(_) => true,
    }
}

pub(crate) const BUDGET: Duration = Duration::from_secs(20);
pub(crate) fn budget(settings: &Settings) -> Duration {
    let file = settings.as_ref().ok().and_then(Option::as_ref);
    seconds(file.and_then(|file| file.command_timeout_seconds), BUDGET)
}
fn seconds(value: Option<std::num::NonZeroU32>, default: Duration) -> Duration {
    value.map_or(default, |seconds| Duration::from_secs(seconds.get().into()))
}
pub(crate) fn drug_name_limit(settings: &Settings) -> usize {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.drug_search_name_limit)
        .map_or(biomcp_query::DRUG_NAME_LIMIT, std::num::NonZeroUsize::get)
}
pub(crate) fn drug_name_lookup(settings: &Settings) -> Duration {
    let file = settings.as_ref().ok().and_then(Option::as_ref);
    let value = file.and_then(|file| file.drug_name_lookup_seconds);
    seconds(value, biomcp_query::DRUG_NAME_LOOKUP)
}
pub(crate) fn drug_label_bytes(settings: &Settings) -> usize {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.drug_label_bytes)
        .unwrap_or(biomcp_query::LABEL_BYTES)
}
pub(crate) fn transcript_fit_deadline(settings: &Settings) -> std::time::Duration {
    settings
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .and_then(|file| file.transcript_fit_seconds)
        .map_or(biomcp_query::FIT_DEADLINE, |seconds| {
            std::time::Duration::from_secs(seconds.get().into())
        })
}
pub(crate) fn request_defaults(
    settings: &Settings,
    request: &biomcp_types::Request,
) -> Result<biomcp_types::Request, ConfigError> {
    let file = configured(settings)?;
    // `article_access_lookup: false` makes every article search skip the NCBI open-access lookup.
    if let biomcp_types::Request::SearchArticle(query) = request
        && file.and_then(|file| file.article_access_lookup) == Some(false)
    {
        return Ok(biomcp_types::Request::SearchArticle(
            query.without_access_lookup(),
        ));
    }
    let limit = file.and_then(|file| file.drug_approvals_limit);
    if let biomcp_types::Request::GetDrug(query) = request
        && query.source() == biomcp_types::DrugSource::Drugsfda
        && query.sections() == [biomcp_types::DrugSection::Approvals]
        && query.section_limit().is_none()
        && let Some(limit) = limit
    {
        return query
            .with_section_limit(limit)
            .map(biomcp_types::Request::GetDrug)
            .map_err(|_| ConfigError::field("drug_approvals_limit"));
    }
    Ok(request.clone())
}
#[derive(Clone, Debug)]
pub(crate) enum StartupError {
    Cache(biomcp_fetch::CacheError),
    DamagedCache(PathBuf),
    Recording(biomcp_fetch::RecordError),
    Configuration(ConfigError),
    Local,
}
impl StartupError {
    pub(crate) fn blocks_server_startup(&self) -> bool {
        matches!(self, Self::Configuration(error) if error.is_pacing() || error.0 == TRIAL_CURSOR_KEY_ENV)
    }
}
impl From<ConfigError> for StartupError {
    fn from(error: ConfigError) -> Self {
        Self::Configuration(error)
    }
}
impl From<biomcp_fetch::CacheError> for StartupError {
    fn from(error: biomcp_fetch::CacheError) -> Self {
        Self::Cache(error)
    }
}
pub(crate) fn fetch(globals: &Globals, settings: &Settings) -> Result<Fetch, StartupError> {
    fetch_within(globals, settings, None)
}
/// Open as [`fetch`] does, waiting no longer than `wait` for another process's cache: an MCP
/// call that opens it waits only for what is left of the call (1504).
pub(crate) fn fetch_within(
    globals: &Globals,
    settings: &Settings,
    wait: Option<Duration>,
) -> Result<Fetch, StartupError> {
    let cursor_key = if globals.hosted {
        trial_cursor_key()?
    } else {
        None
    };
    let home = variable("HOME")?;
    let file = configured(settings)?;
    fetch_using(globals, home, file, wait).map(|fetch| fetch.with_trial_cursor_key(cursor_key))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Read the hosted process key only at the settings boundary"
)]
fn trial_cursor_key() -> Result<Option<TrialCursorKey>, ConfigError> {
    match std::env::var(TRIAL_CURSOR_KEY_ENV) {
        Ok(encoded) => TrialCursorKey::from_encoded(&encoded)
            .map(Some)
            .ok_or_else(|| ConfigError::field(TRIAL_CURSOR_KEY_ENV)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(ConfigError::field(TRIAL_CURSOR_KEY_ENV)),
    }
}
pub(crate) fn ncbi_email(settings: &Settings) -> Result<Option<Secret>, ConfigError> {
    Ok(configured(settings)?
        .and_then(|file| file.ncbi_email.clone())
        .filter(|s| !s.is_empty())
        .map(Secret::new))
}
fn fetch_using(
    globals: &Globals,
    home: Option<PathBuf>,
    file: Option<&ConfigFile>,
    wait: Option<Duration>,
) -> Result<Fetch, StartupError> {
    let cache = cache_path_using(home)?;
    let mode = if let Some(dir) = &globals.replay {
        Mode::Replay { dir: dir.clone() }
    } else if let Some(dir) = &globals.record {
        Mode::Record { dir: dir.clone() }
    } else if globals.offline {
        Mode::Offline
    } else {
        Mode::Live {
            fresh: globals.fresh,
        }
    };
    let replay_cache = globals
        .case_cache
        .as_ref()
        .map(|path| {
            let result = if globals.replay.is_some() && !path.exists() {
                ReplayCache::create_case_with_owners(path, &[biomcp_query::store::OWNER])
            } else {
                ReplayCache::open_case_with_owners(path, &[biomcp_query::store::OWNER])
            };
            result.map_err(|error| match error {
                biomcp_fetch::CacheError::Corrupt => {
                    StartupError::DamagedCache(path.join(ReplayCache::DATABASE_FILE))
                }
                _ => error.into(),
            })
        })
        .transpose()?;
    let local_cache = cache
        .clone()
        .filter(|_| !matches!(mode, Mode::Replay { .. }));
    if replay_cache.is_none()
        && let Some(parent) = local_cache.as_ref().and_then(|path| path.parent())
    {
        crate::paths::create_private_directory(parent).map_err(|_| StartupError::Local)?;
    }
    let secrets = secrets_from(file);
    let network = network(file)?;
    Fetch::open(FetchConfig {
        rate_share: globals.rate_share,
        source_pacing: pacing::resolve(globals, file)?,
        disabled_sources: disabled_sources(globals, file)?,
        disabled_uses: biomcp_query::sources::disabled_uses(&disabled_names(globals, file)),
        observations: globals
            .observe
            .as_ref()
            .map(|path| biomcp_fetch::Observations::create(path).map(std::sync::Arc::new))
            .transpose()
            .map_err(|_| StartupError::Local)?,
        cache_owners: vec![biomcp_query::store::OWNER],
        secrets,
        network,
        cache_predecessors: crate::paths::cache_predecessors(cache.as_deref()),
        cache,
        cache_wait: seconds(file.and_then(|file| file.command_timeout_seconds), BUDGET)
            .min(wait.unwrap_or(Duration::MAX)),
        mode,
        replay_cache,
        reply_cache_max_bytes: file
            .and_then(|file| file.reply_cache_max_bytes)
            .unwrap_or_else(|| FetchConfig::default().reply_cache_max_bytes),
        source_data_max_age_days: file
            .and_then(|file| file.source_data_max_age_days)
            .unwrap_or_else(|| FetchConfig::default().source_data_max_age_days),
        proxy: file.and_then(|file| file.proxy.clone()).map(Secret::new),
        isolate: Some(file::pdf_reader(file, globals.hosted, executable().ok())),
        ..timeouts::with_source_limits(file, file::bundle_settings(file))?
    })
    .map_err(|error| match error {
        biomcp_fetch::FetchError::Cache(biomcp_fetch::CacheError::Corrupt) => local_cache
            .map(StartupError::DamagedCache)
            .unwrap_or(StartupError::Cache(biomcp_fetch::CacheError::Corrupt)),
        biomcp_fetch::FetchError::Cache(error) => error.into(),
        biomcp_fetch::FetchError::Recording(error) => StartupError::Recording(error),
        biomcp_fetch::FetchError::Proxy => ConfigError::field("proxy").into(),
        _ => StartupError::Local,
    })
}

fn disabled_sources(
    globals: &Globals,
    file: Option<&ConfigFile>,
) -> Result<std::collections::BTreeSet<biomcp_types::Source>, ConfigError> {
    biomcp_query::sources::disabled(&disabled_names(globals, file))
        .map_err(|_| ConfigError::field("disable_sources"))
}
fn disabled_names(globals: &Globals, file: Option<&ConfigFile>) -> Vec<String> {
    let mut names = globals.disable_sources.clone();
    names.extend(
        file.and_then(|f| f.disable_sources.clone())
            .unwrap_or_default(),
    );
    names
}

fn network(file: Option<&ConfigFile>) -> Result<biomcp_fetch::Network, ConfigError> {
    use std::io::Read;
    const MAX_PEM_BYTES: u64 = 4 * 1024 * 1024;
    let roots = file
        .and_then(|file| file.ca_bundle.as_ref())
        .map(|path| {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .map_err(|_| ConfigError::field("ca_bundle"))?
                .take(MAX_PEM_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| ConfigError::field("ca_bundle"))?;
            if bytes.len() as u64 > MAX_PEM_BYTES {
                return Err(ConfigError::field("ca_bundle"));
            }
            biomcp_fetch::Certificates::from_pem(&bytes)
                .map_err(|_| ConfigError::field("ca_bundle"))
        })
        .transpose()?
        .unwrap_or_default();
    let explicit = file.is_some_and(|file| file.proxy.is_some());
    let setting = |lower, upper| {
        if explicit {
            Ok((upper, None))
        } else {
            network_variable(lower, upper)
        }
    };
    let (http_name, http) = setting("http_proxy", "HTTP_PROXY")?;
    let (https_name, https) = setting("https_proxy", "HTTPS_PROXY")?;
    let (bypass_name, bypass) = setting("no_proxy", "NO_PROXY")?;
    let proxy = |value: Option<String>| value.filter(|value| !value.is_empty()).map(Secret::new);
    biomcp_fetch::Network::new(
        proxy(http),
        proxy(https),
        &bypass.unwrap_or_default(),
        roots,
    )
    .map_err(|error| {
        ConfigError::field(match error {
            biomcp_fetch::FetchError::HttpProxy => http_name,
            biomcp_fetch::FetchError::HttpsProxy => https_name,
            _ => bypass_name,
        })
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "Only the settings boundary reads the process environment"
)]
fn network_variable(
    lower: &'static str,
    upper: &'static str,
) -> Result<(&'static str, Option<String>), ConfigError> {
    // Presence, including an empty lower-case value, takes precedence on Unix.
    if !cfg!(windows) {
        match std::env::var(lower) {
            Ok(value) => return Ok((lower, Some(value))),
            Err(std::env::VarError::NotPresent) => {}
            Err(std::env::VarError::NotUnicode(_)) => return Err(ConfigError::field(lower)),
        }
    }
    match std::env::var(upper) {
        Ok(value) => Ok((upper, Some(value))),
        Err(std::env::VarError::NotPresent) => Ok((upper, None)),
        Err(std::env::VarError::NotUnicode(_)) => Err(ConfigError::field(upper)),
    }
}

pub(crate) fn format(settings: &Settings) -> Option<crate::grammar::Format> {
    configured(settings)
        .ok()
        .flatten()
        .and_then(|file| file.format)
}

pub(crate) fn config_path(override_path: Option<&PathBuf>) -> Result<Option<PathBuf>, ConfigError> {
    if let Some(path) = override_path {
        return Ok(Some(path.clone()));
    }
    Ok(crate::paths::config(
        variable("XDG_CONFIG_HOME")?,
        variable("HOME")?,
        variable("APPDATA")?,
    ))
}
pub(crate) fn secrets(settings: &Settings) -> Result<Secrets, ConfigError> {
    Ok(secrets_from(configured(settings)?))
}
pub(crate) fn has_stored_key(settings: &Settings, name: SecretName) -> Result<bool, ConfigError> {
    Ok(configured(settings)?
        .and_then(|file| file.keys.as_ref())
        .and_then(|keys| keys.get(name.config()))
        .is_some_and(|key| !key.is_empty()))
}
fn secrets_from(file: Option<&ConfigFile>) -> Secrets {
    secrets_using(file.and_then(|file| file.keys.clone()), variable)
}
fn secrets_using(
    keys: Option<std::collections::BTreeMap<String, String>>,
    environment: impl Fn(&str) -> Result<Option<PathBuf>, ConfigError> + Send + Sync + 'static,
) -> Secrets {
    let mut secrets = Secrets::default();
    let keys = Arc::new(keys);
    let environment = Arc::new(environment);
    for name in biomcp_query::sources::keys() {
        let keys = keys.clone();
        let environment = environment.clone();
        secrets.defer(name, move || {
            configured_secret(keys.as_ref().as_ref(), name, environment.as_ref())
        });
    }
    secrets
}
fn configured_secret(
    keys: Option<&std::collections::BTreeMap<String, String>>,
    name: SecretName,
    environment: &impl Fn(&str) -> Result<Option<PathBuf>, ConfigError>,
) -> Result<Option<Secret>, biomcp_fetch::InputError> {
    if let Some(value) = keys
        .and_then(|keys| keys.get(name.config()))
        .filter(|v| !v.is_empty())
    {
        return Ok(Some(Secret::new(value.clone())));
    }
    environment(name.environment())
        .map_err(|_| biomcp_fetch::InputError::CredentialEncoding)?
        .map(|value| {
            value
                .into_os_string()
                .into_string()
                .map(Secret::from_environment)
                .map_err(|_| biomcp_fetch::InputError::CredentialEncoding)
        })
        .transpose()
}

pub(crate) fn has_environment_key(name: SecretName) -> Result<bool, ConfigError> {
    Ok(variable(name.environment())?.is_some())
}

/// Apply per-call policy as a union with the already configured transport policy.
pub(crate) fn restrict(fetch: Fetch, globals: &Globals) -> std::io::Result<Fetch> {
    let disabled = biomcp_query::sources::disabled(&globals.disable_sources)
        .map_err(|_| std::io::Error::other("unchecked source policy"))?;
    Ok(fetch
        .restrict_sources(disabled)
        .restrict_uses(biomcp_query::sources::disabled_uses(
            &globals.disable_sources,
        )))
}

pub(crate) fn saved_path() -> Result<Option<PathBuf>, ConfigError> {
    Ok(crate::paths::saved(
        variable("XDG_DATA_HOME")?,
        variable("HOME")?,
        variable("APPDATA")?,
    ))
}
pub(crate) fn cache_path() -> Result<Option<PathBuf>, ConfigError> {
    cache_path_using(variable("HOME")?)
}
fn cache_path_using(home: Option<PathBuf>) -> Result<Option<PathBuf>, ConfigError> {
    Ok(crate::paths::cache(
        variable("XDG_CACHE_HOME")?,
        home,
        variable("LOCALAPPDATA")?,
    ))
}
#[expect(
    clippy::disallowed_methods,
    reason = "The settings boundary resolves the running executable"
)]
pub(crate) fn executable() -> std::io::Result<PathBuf> {
    let executable = std::env::current_exe()?;
    let Some(path) =
        variable("PATH").map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?
    else {
        return Ok(executable);
    };
    let identity = executable.canonicalize()?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(format!("biomcp{}", std::env::consts::EXE_SUFFIX));
        if candidate.canonicalize().is_ok_and(|path| path == identity) {
            return std::path::absolute(candidate);
        }
    }
    Ok(executable)
}

/// Explicit exclusions shared by execution and typed discovery.
pub(crate) fn excluded_sources(
    globals: &Globals,
    settings: &Settings,
) -> Result<std::collections::BTreeSet<biomcp_types::Source>, ConfigError> {
    disabled_sources(globals, configured(settings)?)
}
