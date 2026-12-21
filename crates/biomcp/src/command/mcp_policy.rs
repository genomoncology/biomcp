//! Transport authority is checked on parsed commands before fetch or save work.
use biomcp_query::Action;
use biomcp_types::{ErrorMessage, Request, UsageError};

/// Stdio uses the local saved-work file. HTTP requires a configured account folder.
pub(crate) fn saved_tool_enabled(globals: &crate::grammar::Globals, http: bool) -> bool {
    !http || globals.saved_folder.is_some()
}

pub(crate) fn saved_refusal(
    context: super::Context<'_>,
    args: &[std::ffi::OsString],
    http: bool,
) -> Option<UsageError> {
    if crate::grammar::command_words(context.root, args).next() != Some("saved") {
        return None;
    }
    let typed = crate::config::mcp_tool_mode(context.globals, context.settings)
        == crate::config::ToolMode::Typed;
    // A hosted caller's command line keeps different saved work, so it is no route there.
    let message = if typed && saved_tool_enabled(context.globals, http) {
        ErrorMessage::McpSaved
    } else if context.globals.hosted {
        ErrorMessage::McpHosted
    } else {
        ErrorMessage::McpSavedCli
    };
    Some(UsageError::McpUnavailable(message))
}

pub(crate) fn refusal(parsed: &crate::grammar::Parsed, http: bool) -> Option<UsageError> {
    if let Some(command) = &parsed.housekeeping {
        use crate::housekeeping::Command;
        let message = match command {
            Command::Version { .. } => ErrorMessage::McpVersion,
            Command::Skill(_) => ErrorMessage::McpSkill,
            Command::McpConfig { .. } => ErrorMessage::McpConfig,
            Command::SourceList => ErrorMessage::McpSourceList,
        };
        return Some(UsageError::McpUnavailable(message));
    }
    let globals = &parsed.globals;
    let action = parsed.action.as_ref();
    if globals.hosted
        && (parsed.key.is_some() || globals.fresh || action.is_some_and(hosted_refused))
    {
        return Some(UsageError::McpUnavailable(ErrorMessage::McpHosted));
    }
    if parsed.key.is_some() {
        return Some(UsageError::McpUnavailable(ErrorMessage::McpKey));
    }
    let action = action?;
    if matches!(action, Action::SyncPurpleBookFile { .. }) {
        return Some(UsageError::McpUnavailable(ErrorMessage::McpSync));
    }
    if http {
        let command = match action {
            Action::Sync { .. } => Some(ErrorMessage::McpSync),
            Action::StoreClean => Some(ErrorMessage::McpStoreClean),
            _ => None,
        };
        if let Some(command) = command {
            return Some(UsageError::McpUnavailable(command));
        }
        if globals.fresh {
            return Some(UsageError::argument("--fresh".into()));
        }
        // Refuse original-byte saves before asking a source. Article text and supplement
        // save refusals still include their resolved source links.
        if let Action::Run { request, .. } = action
            && (must_save(request)
                || matches!(request, Request::TrialDocument(query) if query.save.is_some()))
        {
            return Some(UsageError::argument("--save".into()));
        }
    }
    match action {
        Action::Run { request, .. } if replaces(request) => {
            Some(UsageError::argument("--replace".into()))
        }
        Action::Run { request, .. } if hidden_save(request) => {
            Some(UsageError::argument("--save".into()))
        }
        _ => None,
    }
}
pub(crate) fn hosted_refused(action: &Action) -> bool {
    matches!(
        action,
        Action::Health | Action::Sync { .. } | Action::StoreClean
    ) || matches!(action, Action::Run { request, fresh } if *fresh || saves(request))
}
/// Sync actions that must run from the command line and should not appear in MCP `next`.
pub(crate) fn cli_only_sync(action: &Action) -> bool {
    matches!(
        action,
        Action::Sync { bundle } if bundle.source() == biomcp_types::Source::FdaSafetySignals
    ) || matches!(action, Action::SyncPurpleBookFile { .. })
}
fn replaces(request: &Request) -> bool {
    match request {
        Request::ArticlePdf(query) => query.replace,
        Request::TrialDocument(query) => query.replace,
        Request::ArticleText(query) => query.replace(),
        Request::ArticleSupplement(query) => query.replace(),
        _ => false,
    }
}

fn saves(request: &Request) -> bool {
    must_save(request)
        || match request {
            Request::ArticleText(query) => query.save().is_some(),
            Request::ArticleSupplement(query) => query.save().is_some(),
            Request::TrialDocument(query) => query.save.is_some(),
            _ => false,
        }
}

fn must_save(request: &Request) -> bool {
    crate::schema::find(request.schema())
        .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok())
        .is_some_and(|schema| always_refused(&schema, true))
}

/// The check covers the final file, including a name the request supplies inside a folder.
fn hidden_save(request: &Request) -> bool {
    crate::save::request_save(request).is_some_and(|(path, filename)| {
        let path = crate::save::destination(path, &filename);
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        path.as_os_str()
            .to_string_lossy()
            .split(['/', '\\'])
            .any(|part| part.starts_with('.'))
            || std::fs::canonicalize(&path)
                .or_else(|_| std::fs::canonicalize(parent))
                .is_ok_and(|resolved| dotted(&resolved))
    })
}
fn dotted(path: &std::path::Path) -> bool {
    path.iter()
        .any(|part| part.to_string_lossy().starts_with('.'))
}

/// File authority is declared by each command's save argument, including optional saves.
pub(crate) fn can_save(schema: &serde_json::Value) -> bool {
    schema.pointer("/properties/save").is_some()
}

/// Hosted calls refuse every save; a required save therefore has no hosted invocation.
pub(crate) fn always_refused(schema: &serde_json::Value, hosted: bool) -> bool {
    hosted
        && can_save(schema)
        && schema
            .get("required")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|required| required.iter().any(|key| key == "save"))
}
