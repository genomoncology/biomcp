//! Each source's configured time limit and the command budget it raises (1516).
use super::{ConfigError, Settings, budget, file::ConfigFile};
use std::time::Duration;

/// A command's budget: a configured source time limit above it raises it to match, as a
/// source's declared command budget does (1516). A hosted call keeps its own deadline, which
/// bounds every command it runs.
pub(crate) fn command_budget(settings: &Settings) -> Duration {
    let file = settings.as_ref().ok().and_then(Option::as_ref);
    let longest = file
        .and_then(|file| file.source_timeout_seconds.as_ref())
        .and_then(|limits| limits.values().max())
        .map(|seconds| Duration::from_secs(seconds.get().into()));
    budget(settings).max(longest.unwrap_or_default())
}
/// Each named source's time limit and the limit for every other source (`all`).
fn source_timeouts(
    file: Option<&ConfigFile>,
) -> Result<
    (
        std::collections::BTreeMap<biomcp_types::Source, Duration>,
        Option<Duration>,
    ),
    ConfigError,
> {
    let mut limits = std::collections::BTreeMap::new();
    let mut all = None;
    for (name, seconds) in file
        .and_then(|file| file.source_timeout_seconds.as_ref())
        .into_iter()
        .flatten()
    {
        let limit = Duration::from_secs(seconds.get().into());
        if name == "all" {
            all = Some(limit);
        } else {
            let source = biomcp_query::sources::switchable_source(name)
                .ok_or_else(|| ConfigError::field(&format!("source_timeout_seconds.{name}")))?;
            limits.insert(source, limit);
        }
    }
    Ok((limits, all))
}
/// The transport settings with each source's configured time limit.
pub(super) fn with_source_limits(
    file: Option<&ConfigFile>,
    settings: biomcp_fetch::FetchConfig,
) -> Result<biomcp_fetch::FetchConfig, ConfigError> {
    let (source_deadlines, source_deadline_all) = source_timeouts(file)?;
    Ok(biomcp_fetch::FetchConfig {
        source_deadlines,
        source_deadline_all,
        ..settings
    })
}
