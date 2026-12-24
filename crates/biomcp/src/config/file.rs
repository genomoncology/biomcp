//! Configuration decoding retains field names without retaining rejected values.
use super::config_path;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, fs, path::PathBuf};

/// Where an MCP tool reply carries its JSON value.
/// `Once` sends structured content with an empty content list for every tool result.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ReplyForm {
    Once,
    Both,
    StructuredOnly,
    TextOnly,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ToolMode {
    Single,
    #[default]
    Typed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum McpCatalog {
    Full,
    #[default]
    Compact,
}

#[derive(Clone, Debug)]
pub(crate) struct ConfigError(pub(crate) String, ConfigScope, Option<FileFailure>);

#[derive(Clone, Debug)]
struct FileFailure {
    path: PathBuf,
    message: &'static str,
}
#[derive(Clone, Debug)]
enum ConfigScope {
    SourcePacing,
    Other,
}
impl ConfigError {
    pub(crate) fn diagnostic(&self) -> Option<String> {
        let file = self.2.as_ref()?;
        let setting = if self.0 == "config.json" {
            String::new()
        } else {
            format!(" Setting {:?}.", self.0)
        };
        Some(format!(
            "Configuration file {:?}.{setting} {}",
            file.path, file.message
        ))
    }

    fn in_file(mut self, path: PathBuf, message: &'static str) -> Self {
        self.2 = Some(FileFailure { path, message });
        self
    }

    pub(super) fn is_pacing(&self) -> bool {
        matches!(self.1, ConfigScope::SourcePacing)
    }
    pub(crate) fn field(name: &str) -> Self {
        // An unknown key is a name, but arbitrary JSON strings are not safe diagnostics.
        let safe = !name.is_empty()
            && name.len() <= 96
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-');
        let scope = if name == "source_pacing" || name.starts_with("source_pacing.") {
            ConfigScope::SourcePacing
        } else {
            ConfigScope::Other
        };
        Self(
            if safe {
                name.into()
            } else {
                "config.json".into()
            },
            scope,
            None,
        )
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigFile {
    pub(super) hosted_bundle_refresh: Option<bool>,
    pub(super) hosted_bundle_refresh_interval_seconds: Option<std::num::NonZeroU32>,
    pub(super) hosted_bundle_recheck_seconds: Option<std::num::NonZeroU32>,
    pub(super) hosted_bundle_start_delay_seconds: Option<std::num::NonZeroU32>,
    pub(super) hosted_max_use: Option<crate::command::DeclaredUse>,
    pub(super) mcp_tool_mode: Option<ToolMode>,
    pub(super) mcp_skills: Option<bool>,
    pub(super) mcp_catalog: Option<McpCatalog>,
    pub(super) mcp_compact_research_tools: Option<bool>,
    pub(super) mcp_reply_form: Option<ReplyForm>,
    pub(super) mcp_typed_output_schema: Option<bool>,
    pub(super) mcp_typed_enum_limit: Option<usize>,
    pub(super) mcp_typed_tool_limit: Option<std::num::NonZeroUsize>,
    pub(super) mcp_typed_definition_bytes: Option<std::num::NonZeroUsize>,
    pub(super) format: Option<crate::grammar::Format>,
    pub(super) proxy: Option<String>,
    pub(super) http: Option<Http>,
    pub(super) disable_sources: Option<Vec<String>>,
    pub(super) ca_bundle: Option<PathBuf>,
    pub(super) ncbi_email: Option<String>,
    pub(super) keys: Option<BTreeMap<String, String>>,
    pub(super) auto_sync_retry_seconds: Option<std::num::NonZeroU32>,
    pub(super) auto_sync_max_bytes: Option<u64>,
    pub(super) reply_cache_max_bytes: Option<u64>,
    pdf_memory_limit_mib: Option<std::num::NonZeroU64>,
    pdf_max_reads: Option<std::num::NonZeroU16>,
    pdf_slot_wait_seconds: Option<u32>,
    pub(super) source_data_max_age_days: Option<u32>,
    pub(super) sync_timeout_seconds: Option<std::num::NonZeroU32>,
    pub(super) command_timeout_seconds: Option<std::num::NonZeroU32>,
    pub(super) source_timeout_seconds: Option<BTreeMap<String, std::num::NonZeroU32>>,
    pub(super) drug_approvals_limit: Option<u32>,
    pub(super) article_access_lookup: Option<bool>,
    pub(super) drug_search_name_limit: Option<std::num::NonZeroUsize>,
    pub(super) drug_name_lookup_seconds: Option<std::num::NonZeroU32>,
    pub(super) drug_label_bytes: Option<usize>,
    pub(super) drug_batch_bytes: Option<usize>,
    pub(super) trial_batch_bytes: Option<usize>,
    pub(super) transcript_fit_seconds: Option<std::num::NonZeroU32>,
    pub(super) source_pacing: Option<BTreeMap<String, biomcp_fetch::PacingOverride>>,
    pub(super) mcp_max_calls: Option<std::num::NonZeroUsize>,
    pub(super) mcp_queue_wait_seconds: Option<u32>,
    pub(super) mcp_queue_max_calls: Option<usize>,
    pub(super) http_max_calls: Option<std::num::NonZeroUsize>,
    pub(super) http_max_connections: Option<std::num::NonZeroUsize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Http {
    pub(super) allowed_hosts: Vec<String>,
}
fn take<T: DeserializeOwned>(
    object: &mut Map<String, Value>,
    name: &str,
) -> Result<Option<T>, ConfigError> {
    object
        .remove(name)
        .filter(|value| !value.is_null())
        .map(|value| serde_json::from_value(value).map_err(|_| ConfigError::field(name)))
        .transpose()
}
fn object(value: Value, name: &str) -> Result<Map<String, Value>, ConfigError> {
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(ConfigError::field(name)),
    }
}
fn unknown(map: &Map<String, Value>, prefix: &str) -> Result<(), ConfigError> {
    if let Some(key) = map.keys().next() {
        return Err(ConfigError::field(&format!("{prefix}{key}")));
    }
    Ok(())
}
fn decode(bytes: &[u8]) -> Result<ConfigFile, ConfigError> {
    let file: ConfigFile = serde_json::from_slice(bytes).map_err(|error| {
        // Only a rejected document needs field diagnosis. Retain serde's duplicate-field
        // refusal while ensuring its value-bearing error message never escapes.
        diagnose(bytes).err().unwrap_or_else(|| {
            let message = error.to_string();
            let name = message
                .strip_prefix("duplicate field `")
                .and_then(|message| message.split_once('`').map(|(name, _)| name))
                .unwrap_or("config.json");
            ConfigError::field(if name == "allowed_hosts" {
                "http.allowed_hosts"
            } else {
                name
            })
        })
    })?;
    if file
        .drug_approvals_limit
        .is_some_and(|n| !(1..=50).contains(&n))
    {
        return Err(ConfigError::field("drug_approvals_limit"));
    }
    // One label fragment is 6,144 bytes, and the PM ruling of 2026-11-13 caps a reply at 32 KiB.
    if file
        .drug_label_bytes
        .is_some_and(|n| !(6144..=biomcp_query::MAX_LABEL_BYTES).contains(&n))
    {
        return Err(ConfigError::field("drug_label_bytes"));
    }
    if file.drug_batch_bytes.is_some_and(|n| {
        !(biomcp_query::MIN_DRUG_BATCH_BYTES..=biomcp_query::MAX_DRUG_BATCH_BYTES).contains(&n)
    }) {
        return Err(ConfigError::field("drug_batch_bytes"));
    }
    if file.trial_batch_bytes.is_some_and(|n| {
        !(biomcp_query::MIN_TRIAL_BATCH_BYTES..=biomcp_query::MAX_TRIAL_BATCH_BYTES).contains(&n)
    }) {
        return Err(ConfigError::field("trial_batch_bytes"));
    }
    if file
        .pdf_memory_limit_mib
        .is_some_and(|value| value.get() > crate::pdf_child::MAX_MEMORY_MIB)
    {
        return Err(ConfigError::field("pdf_memory_limit_mib"));
    }
    if let Some(keys) = &file.keys {
        for key in keys.keys() {
            if !biomcp_query::sources::keys()
                .iter()
                .any(|name| name.config() == key)
            {
                return Err(ConfigError::field(&format!("keys.{key}")));
            }
        }
    }
    Ok(file)
}
fn diagnose(bytes: &[u8]) -> Result<ConfigFile, ConfigError> {
    let value = serde_json::from_slice(bytes).map_err(|_| ConfigError::field("config.json"))?;
    let mut map = object(value, "config.json")?;
    let http = map
        .remove("http")
        .filter(|v| !v.is_null())
        .map(|value| {
            let mut map = object(value, "http")?;
            let allowed_hosts = take(&mut map, "allowed_hosts")
                .map_err(|_| ConfigError::field("http.allowed_hosts"))?
                .ok_or_else(|| ConfigError::field("http.allowed_hosts"))?;
            unknown(&map, "http.")?;
            Ok(Http { allowed_hosts })
        })
        .transpose()?;
    let keys = parse_keys(map.remove("keys"))?;
    let hosted_bundle_refresh_interval_seconds =
        take(&mut map, "hosted_bundle_refresh_interval_seconds")?;
    let file = ConfigFile {
        hosted_bundle_refresh: take(&mut map, "hosted_bundle_refresh")?,
        hosted_bundle_refresh_interval_seconds,
        hosted_bundle_recheck_seconds: take(&mut map, "hosted_bundle_recheck_seconds")?,
        hosted_bundle_start_delay_seconds: take(&mut map, "hosted_bundle_start_delay_seconds")?,
        hosted_max_use: take(&mut map, "hosted_max_use")?,
        mcp_tool_mode: take(&mut map, "mcp_tool_mode")?,
        mcp_skills: take(&mut map, "mcp_skills")?,
        mcp_catalog: take(&mut map, "mcp_catalog")?,
        mcp_compact_research_tools: take(&mut map, "mcp_compact_research_tools")?,
        mcp_reply_form: take(&mut map, "mcp_reply_form")?,
        mcp_typed_output_schema: take(&mut map, "mcp_typed_output_schema")?,
        mcp_typed_enum_limit: take(&mut map, "mcp_typed_enum_limit")?,
        mcp_typed_tool_limit: take(&mut map, "mcp_typed_tool_limit")?,
        mcp_typed_definition_bytes: take(&mut map, "mcp_typed_definition_bytes")?,
        format: take(&mut map, "format")?,
        proxy: take(&mut map, "proxy")?,
        http,
        disable_sources: take(&mut map, "disable_sources")?,
        ca_bundle: take(&mut map, "ca_bundle")?,
        ncbi_email: take(&mut map, "ncbi_email")?,
        keys,
        auto_sync_retry_seconds: take(&mut map, "auto_sync_retry_seconds")?,
        auto_sync_max_bytes: take(&mut map, "auto_sync_max_bytes")?,
        reply_cache_max_bytes: take(&mut map, "reply_cache_max_bytes")?,
        pdf_memory_limit_mib: take(&mut map, "pdf_memory_limit_mib")?,
        pdf_max_reads: take(&mut map, "pdf_max_reads")?,
        pdf_slot_wait_seconds: take(&mut map, "pdf_slot_wait_seconds")?,
        source_data_max_age_days: take(&mut map, "source_data_max_age_days")?,
        sync_timeout_seconds: take(&mut map, "sync_timeout_seconds")?,
        command_timeout_seconds: take(&mut map, "command_timeout_seconds")?,
        source_timeout_seconds: map
            .remove("source_timeout_seconds")
            .filter(|v| !v.is_null())
            .map(source_timeouts)
            .transpose()?,
        drug_approvals_limit: take(&mut map, "drug_approvals_limit")?,
        article_access_lookup: take(&mut map, "article_access_lookup")?,
        drug_search_name_limit: take(&mut map, "drug_search_name_limit")?,
        drug_name_lookup_seconds: take(&mut map, "drug_name_lookup_seconds")?,
        drug_label_bytes: take(&mut map, "drug_label_bytes")?,
        drug_batch_bytes: take(&mut map, "drug_batch_bytes")?,
        trial_batch_bytes: take(&mut map, "trial_batch_bytes")?,
        transcript_fit_seconds: take(&mut map, "transcript_fit_seconds")?,
        source_pacing: map
            .remove("source_pacing")
            .filter(|v| !v.is_null())
            .map(pacing)
            .transpose()?,
        mcp_max_calls: take(&mut map, "mcp_max_calls")?,
        mcp_queue_wait_seconds: take(&mut map, "mcp_queue_wait_seconds")?,
        mcp_queue_max_calls: take(&mut map, "mcp_queue_max_calls")?,
        http_max_calls: take(&mut map, "http_max_calls")?,
        http_max_connections: take(&mut map, "http_max_connections")?,
    };
    unknown(&map, "")?;
    Ok(file)
}
fn parse_keys(value: Option<Value>) -> Result<Option<BTreeMap<String, String>>, ConfigError> {
    value
        .filter(|v| !v.is_null())
        .map(|value| {
            let map = object(value, "keys")?;
            map.into_iter()
                .map(|(key, value)| {
                    let field = format!("keys.{key}");
                    if !biomcp_query::sources::keys()
                        .iter()
                        .any(|name| name.config() == key)
                    {
                        return Err(ConfigError::field(&field));
                    }
                    let value =
                        serde_json::from_value(value).map_err(|_| ConfigError::field(&field))?;
                    Ok((key, value))
                })
                .collect::<Result<BTreeMap<String, String>, ConfigError>>()
        })
        .transpose()
}

pub(super) fn pdf_reader(
    file: Option<&ConfigFile>,
    hosted: bool,
    executable: Option<PathBuf>,
) -> std::sync::Arc<biomcp_fetch::Isolator> {
    let max_reads = hosted.then(|| {
        file.and_then(|file| file.pdf_max_reads)
            .unwrap_or(crate::pdf_child::DEFAULT_HOSTED_READS)
    });
    let wait = file
        .and_then(|file| file.pdf_slot_wait_seconds)
        .unwrap_or(30);
    crate::pdf_child::isolate(
        executable,
        file.and_then(|file| file.pdf_memory_limit_mib),
        max_reads,
        std::time::Duration::from_secs(wait.into()),
    )
}

pub(crate) fn read_file(
    override_path: Option<&PathBuf>,
) -> Result<Option<ConfigFile>, ConfigError> {
    config_path(override_path)?
        .map(|path| match fs::read(&path) {
            Ok(bytes) => decode(&bytes).map(Some).map_err(|error| {
                error.in_file(path, "Correct the JSON or named setting, then retry.")
            }),
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound && override_path.is_none() =>
            {
                Ok(None)
            }
            Err(_) => Err(ConfigError::field("config.json")
                .in_file(path, "Check that the file exists and is readable.")),
        })
        .transpose()
        .map(Option::flatten)
}

/// Decode one map entry at a time so errors name a source without exposing values.
pub(crate) fn pacing(
    value: Value,
) -> Result<BTreeMap<String, biomcp_fetch::PacingOverride>, ConfigError> {
    object(value, "source_pacing")?
        .into_iter()
        .map(|(name, value)| {
            let field = format!("source_pacing.{name}");
            serde_json::from_value(value)
                .map(|value| (name, value))
                .map_err(|_| ConfigError::field(&field))
        })
        .collect()
}

/// Decode one source's time limit at a time so an error names that source (1516).
fn source_timeouts(value: Value) -> Result<BTreeMap<String, std::num::NonZeroU32>, ConfigError> {
    object(value, "source_timeout_seconds")?
        .into_iter()
        .map(|(name, value)| {
            let field = format!("source_timeout_seconds.{name}");
            serde_json::from_value(value)
                .map(|value| (name, value))
                .map_err(|_| ConfigError::field(&field))
        })
        .collect()
}

/// Apply the stored-source settings to the transport defaults.
pub(super) fn bundle_settings(file: Option<&ConfigFile>) -> biomcp_fetch::FetchConfig {
    let mut settings = biomcp_fetch::FetchConfig::default();
    if let Some(file) = file {
        settings.hosted_bundle_refresh = file.hosted_bundle_refresh.unwrap_or(false);
        if let Some(seconds) = file.hosted_bundle_recheck_seconds {
            settings.hosted_bundle_recheck_seconds = seconds;
        }
        if let Some(seconds) = file.hosted_bundle_start_delay_seconds {
            settings.hosted_bundle_start_delay_seconds = seconds;
        }
        if let Some(seconds) = file.auto_sync_retry_seconds {
            settings.auto_sync_retry_seconds = seconds.get();
        }
        if let Some(bytes) = file.auto_sync_max_bytes {
            settings.auto_sync_max_bytes = bytes;
        }
        if let Some(seconds) = file.sync_timeout_seconds {
            settings.sync_budget = std::time::Duration::from_secs(seconds.get().into());
        }
    }
    settings
}

pub(crate) fn drug_batch_bytes(
    settings: &super::Settings,
    encoding: crate::command::Encoding,
) -> usize {
    match settings {
        Ok(Some(file)) => file.drug_batch_bytes,
        _ => None,
    }
    .unwrap_or(if encoding.is_mcp() {
        biomcp_query::DRUG_BATCH_BYTES
    } else {
        biomcp_query::CLI_DRUG_BATCH_BYTES
    })
}

pub(crate) fn trial_batch_bytes(
    settings: &super::Settings,
    encoding: crate::command::Encoding,
) -> usize {
    match settings {
        Ok(Some(file)) => file.trial_batch_bytes,
        _ => None,
    }
    .unwrap_or(if encoding.is_mcp() {
        biomcp_query::TRIAL_BATCH_BYTES
    } else {
        biomcp_query::CLI_TRIAL_BATCH_BYTES
    })
}
