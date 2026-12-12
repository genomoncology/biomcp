//! Bound local cache diagnostics once for every command surface.
use biomcp_fetch::RequestError;
use biomcp_types::{CacheProblem, ErrorEnvelope};

pub(super) fn kind(error: Option<RequestError>) -> Option<CacheProblem> {
    match error? {
        RequestError::Cache(error) => Some(error.into()),
        RequestError::Recording(error) => Some(error.into()),
        RequestError::Input(_) | RequestError::Source(_) => None,
    }
}

pub(super) fn startup_for_action(
    action: &biomcp_query::Action,
    error: crate::config::StartupError,
    encoding: super::Encoding,
) -> std::io::Result<super::Outcome> {
    match (action, error) {
        (biomcp_query::Action::StoreClean, crate::config::StartupError::DamagedCache(path)) => {
            super::maintenance::clean_without_active(&path, encoding)
        }
        (_, error) => startup(error, encoding),
    }
}

pub(crate) fn startup(
    error: crate::config::StartupError,
    encoding: super::Encoding,
) -> std::io::Result<super::Outcome> {
    let diagnostic = match &error {
        crate::config::StartupError::Configuration(error)
            if !matches!(encoding, super::Encoding::Mcp) =>
        {
            error.diagnostic()
        }
        _ => None,
    };
    let envelope = match error {
        // Busy at open means another BioMCP process held the cache past the wait (1504).
        crate::config::StartupError::Cache(error) => {
            let mut envelope = if error == biomcp_fetch::CacheError::Busy {
                ErrorEnvelope::local_message(biomcp_types::ErrorMessage::CacheBusy)
            } else {
                ErrorEnvelope::local()
            };
            envelope.local_error = Some(error.into());
            envelope
        }
        crate::config::StartupError::DamagedCache(path) => {
            let mut envelope = if matches!(encoding, super::Encoding::Mcp) {
                ErrorEnvelope::local()
            } else {
                let mut envelope =
                    ErrorEnvelope::local_message(biomcp_types::ErrorMessage::DamagedCache);
                envelope.cache_path = Some(path.to_string_lossy().into_owned());
                envelope
            };
            envelope.local_error = Some(CacheProblem::Database);
            envelope
        }
        // A --record folder that already holds a capture says so instead of a bare failure (0954).
        crate::config::StartupError::Recording(error) => {
            let mut envelope = ErrorEnvelope::local();
            envelope.local_error = Some(error.into());
            envelope
        }
        crate::config::StartupError::Configuration(error) => ErrorEnvelope::configuration(error.0),
        crate::config::StartupError::Local => ErrorEnvelope::local(),
    };
    let mut outcome = encoding.encode(envelope, crate::exit::Status::Local)?;
    outcome.diagnostic = diagnostic;
    Ok(outcome)
}
