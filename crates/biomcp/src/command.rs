//! Shared command interpretation and typed outcomes for CLI and MCP.
mod context;
mod drug_batch;
mod encoding;
mod query;
mod recheck;
mod reply;
mod saved;
mod sections;
pub(crate) use context::Context;
pub(crate) use encoding::{Encoding, Outcome};
pub(crate) use recheck::recheck;
mod help_response;
mod hosted_keys;
use help_response::help_response;
pub(crate) mod hosted_use;
pub(crate) use hosted_use::{DeclaredUse, EXCLUDE_HEADER};
pub(crate) mod local;
mod maintenance;
pub(crate) mod mcp_policy;
mod steps;
mod sync;
mod transport;

use self::query::run_request;
use biomcp_query::{Action, Bundle};
use biomcp_types::{Envelope, ErrorEnvelope, Request, Status, UsageArguments, UsageError};
use std::{ffi::OsString, io};

pub(crate) fn dispatch(
    root: &crate::grammar::Root,
    settings: &crate::config::Settings,
    args: &[OsString],
) -> io::Result<Outcome> {
    dispatch_using(
        root,
        settings,
        args,
        true,
        None,
        Encoding::cli(root, settings, args),
    )
}
fn dispatch_using(
    root: &crate::grammar::Root,
    settings: &crate::config::Settings,
    args: &[OsString],
    allow_save: bool,
    context: Option<Context<'_>>,
    encoding: Encoding,
) -> io::Result<Outcome> {
    if let [command] = args
        && command == "schema"
    {
        return encoding.encode(
            Envelope::new(
                Status::Complete,
                biomcp_types::EmptyQuery {},
                Some(crate::schema::catalog()),
            ),
            crate::exit::Status::Success,
        );
    }
    if let [command, name] = args
        && command == "schema"
        && let Some(text) = name.to_str().and_then(crate::schema::find)
    {
        return encoding.schema(text);
    }
    let mut parsed = match parse_arguments(root, args, encoding)? {
        Ok(parsed) => parsed,
        Err(outcome) => return Ok(outcome),
    };
    if let Some(context) = context
        && parsed.globals.inherit(context.globals).is_err()
    {
        return usage(root, args, encoding);
    }
    if context.is_some()
        && let Some(error) = mcp_policy::refusal(&parsed, !allow_save)
    {
        return usage_envelope(error, encoding);
    }
    if let Some(command) = parsed.key {
        return crate::keys::run(command, &parsed.globals, settings, encoding);
    }
    let Some(action) = parsed.action else {
        return usage(root, args, encoding);
    };
    if let Some(path) = parsed.help {
        return help_response(root, path, encoding, args);
    }
    if let Action::KeyHelp(source) = action {
        return key_help(source, encoding);
    }
    let action = match prepare(action) {
        Ok(action) => action,
        Err(error) => return usage_envelope(error, encoding),
    };
    let transport = match transport::fetch(&parsed.globals, settings, context)? {
        Ok(fetch) => fetch,
        Err(error) => return local::startup_for_action(&action, error, encoding),
    };
    let settings = transport.settings.as_deref().unwrap_or(settings);
    if context.is_none() && matches!(action, Action::Health) {
        maintenance::announce_health(&transport.fetch, crate::config::budget(settings));
    }
    let outcome = execute(
        root,
        settings,
        &transport.fetch,
        action,
        &parsed.globals,
        allow_save,
        encoding,
    )?;
    hosted_keys::outcome(outcome, parsed.globals.hosted, encoding)
}

/// Check an action before any source is read; a refused request names its corrected call.
fn prepare(action: Action) -> Result<Action, UsageError> {
    let request = match &action {
        Action::Run { request, .. } => Some(request.clone()),
        _ => None,
    };
    action.prepare().map_err(|error| match &request {
        Some(request) => crate::grammar::prepared(request, error),
        None => error,
    })
}

/// Whether an MCP tool call with these words passes every check `tool` makes before a source is
/// read, in the same order.
pub(crate) fn admits(args: &[OsString], context: Context<'_>, http: bool) -> bool {
    if mcp_policy::saved_refusal(context, args, http).is_some() {
        return false;
    }
    let Ok(Ok(mut parsed)) = parse_arguments(context.root, args, Encoding::Mcp) else {
        return false;
    };
    parsed.globals.inherit(context.globals).is_ok()
        && mcp_policy::refusal(&parsed, http).is_none()
        && (parsed.help.is_some() || parsed.action.is_some_and(|action| prepare(action).is_ok()))
}

/// Whether the program takes `args`, as far as it can tell before any source is read.
pub(crate) fn accepts(root: &crate::grammar::Root, args: &[OsString]) -> bool {
    match parse_arguments(root, args, Encoding::Json) {
        Ok(Ok(parsed)) => parsed.action.is_none_or(|action| prepare(action).is_ok()),
        _ => false,
    }
}

fn parse_arguments(
    root: &crate::grammar::Root,
    args: &[OsString],
    encoding: Encoding,
) -> io::Result<Result<crate::grammar::Parsed, Outcome>> {
    let canonical = crate::grammar::canonical_command(root, args);
    let retired = crate::retired::message(root, canonical.as_deref().unwrap_or(args));
    let parsed = match crate::grammar::parse(root, args) {
        Ok(parsed) => parsed,
        Err(cause) => {
            let outcome = if let Some(message) = retired
                && (!cause.prefer_argument_error || message == biomcp_types::ErrorMessage::PgxText)
            {
                let next =
                    crate::retired::steps(root, canonical.as_deref().unwrap_or(args), message);
                usage_envelope(UsageError::Retired(message, next), encoding)
            } else {
                parse_refusal(root, args, cause, encoding)
            };
            return Ok(Err(outcome?));
        }
    };
    match retired {
        Some(message) => {
            let next = crate::retired::steps(root, canonical.as_deref().unwrap_or(args), message);
            Ok(Err(usage_envelope(
                UsageError::Retired(message, next),
                encoding,
            )?))
        }
        None => match crate::fields::check(&parsed) {
            Ok(()) => Ok(Ok(parsed)),
            Err(error) => Ok(Err(usage_envelope(error, encoding)?)),
        },
    }
}

pub(crate) fn execute(
    root: &crate::grammar::Root,
    settings: &crate::config::Settings,
    fetch: &biomcp_fetch::Fetch,
    action: Action,
    globals: &crate::grammar::Globals,
    allow_save: bool,
    encoding: Encoding,
) -> io::Result<Outcome> {
    match action {
        Action::PubmedSearch(q) => execute(
            root,
            settings,
            fetch,
            Action::Run {
                request: Request::SearchArticle(q),
                fresh: false,
            },
            globals,
            allow_save,
            encoding,
        ),
        Action::AuthorPapers(q) => execute(
            root,
            settings,
            fetch,
            Action::Run {
                request: Request::AuthorPapers(q),
                fresh: false,
            },
            globals,
            allow_save,
            encoding,
        ),
        Action::QueryHelp(request) => {
            help_response(root, crate::spell::command_words(&request), encoding, &[])
        }
        Action::NetworkHelp(setting) => help_response(
            root,
            vec!["network".into(), setting.to_string()],
            encoding,
            &[],
        ),
        Action::StoreClean => maintenance::clean(fetch, encoding),
        Action::Health => maintenance::health(fetch, crate::config::budget(settings), encoding),
        Action::KeyHelp(source) => key_help(source, encoding),
        Action::Sync { bundle } => sync::run(fetch, bundle, encoding),
        Action::SyncPurpleBookFile { path } => sync::run_file(fetch, &path, encoding),
        Action::Run {
            request: Request::GetDrugBatch(query),
            fresh,
        } => drug_batch::run(
            fetch, settings, &query, fresh, globals, encoding, allow_save,
        ),
        Action::Run {
            request: Request::GetDrug(query),
            fresh,
        } if !query.label_batch().is_empty()
            || query.parts().is_ok_and(|parts| parts.len() > 1) =>
        {
            sections::run(
                fetch, settings, &query, fresh, globals, encoding, allow_save,
            )
        }
        Action::Run { request, fresh } => {
            let result = run_request(
                fetch,
                &request,
                fresh,
                settings,
                allow_save,
                &globals.fields,
                encoding,
            )?;
            response(fetch, request, result, fresh, globals, encoding, allow_save)
        }
    }
}
struct ResponseMeta {
    encoding: Encoding,
    status: Status,
    body_visible: bool,
    local_error: Option<biomcp_types::CacheProblem>,
    sources: Vec<biomcp_types::SourceOutcome>,
    problems: Vec<biomcp_types::Problem>,
    incomplete: Vec<biomcp_types::Incomplete>,
    next: Vec<biomcp_types::Step>,
    page: Option<biomcp_types::PageInfo>,
    exit: crate::exit::Status,
    fields: Option<crate::fields::Chosen>,
}
impl ResponseMeta {
    fn encode<B: biomcp_types::ResponseBody>(
        mut self,
        query: B::Query,
        body: Option<B>,
    ) -> io::Result<Outcome> {
        let (encoding, exit) = (self.encoding, self.exit);
        let fields = self.fields.take();
        if fields
            .as_ref()
            .is_some_and(crate::fields::Chosen::excludes_trial_interventions)
        {
            for source in &mut self.sources {
                source.notices.retain(|notice| {
                    !matches!(
                        notice,
                        biomcp_types::SourceNotice::RequestGuidance { message, .. }
                            if message.starts_with("Trial ")
                                && message.contains(": interventions omitted: ")
                    )
                });
            }
        }
        let mut envelope = self.envelope(query, body);
        let Some(fields) = fields else {
            return encoding.encode(envelope, exit);
        };
        envelope.fields.clone_from(&fields.names);
        // Narrowing runs once on the finished reply, before Markdown and the MCP form.
        let mut value = serde_json::to_value(envelope)?;
        crate::fields::project(&mut value, &fields)?;
        encoding.encode(value, exit)
    }
    fn envelope<B: biomcp_types::ResponseBody>(
        self,
        query: B::Query,
        body: Option<B>,
    ) -> Envelope<B> {
        let mut envelope = Envelope::new(self.status, query, body.filter(|_| self.body_visible));
        envelope.sources = self
            .sources
            .into_iter()
            .map(biomcp_query::sources::restore_outcome)
            .collect();
        envelope.problems = self.problems;
        envelope.next = self.next;
        envelope.page = self.page;
        envelope.local_error = self.local_error;
        envelope.absent = reply::absent(&envelope);
        crate::incomplete::settle(&mut envelope, self.incomplete);
        envelope
    }
}
fn response(
    fetch: &biomcp_fetch::Fetch,
    request: Request,
    result: biomcp_query::Outcome,
    fresh: bool,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
) -> io::Result<Outcome> {
    let (meta, body) = finished(
        fetch,
        &request,
        result,
        fresh,
        globals,
        encoding,
        allow_fresh,
    )?;
    if matches!(body, biomcp_types::ReplyData::PoolError { mismatch: false })
        && let Some((argument, message)) = saved::fault(&request)
    {
        return usage_envelope(
            UsageError::Arguments(UsageArguments {
                argument: Some(argument),
                message: Some(message),
                valid_values: None,
                next: meta.next,
            }),
            encoding,
        );
    }
    body.visit(meta)
}
/// Complete paging and next calls, and split the body from what the envelope carries.
fn finished(
    fetch: &biomcp_fetch::Fetch,
    request: &Request,
    mut result: biomcp_query::Outcome,
    fresh: bool,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
) -> io::Result<(ResponseMeta, biomcp_types::ReplyData)> {
    result
        .finish(fetch, request, fresh)
        .map_err(io::Error::other)?;
    let mut steps = steps::next(request, &result, globals, allow_fresh && !globals.hosted)?;
    // Research hits and saved snapshots derive exact IDs from the full set of search steps.
    // Their in-memory envelopes are trimmed only after extracting those IDs.
    if !matches!(encoding, Encoding::Mcp) || request.path().0 != "search" {
        steps::bound_choices(&mut steps, |step| {
            step.kind == biomcp_types::StepKind::Disambiguate
        });
    }
    let meta = ResponseMeta {
        encoding,
        exit: response_status(&result),
        body_visible: result.body_visible(),
        local_error: local::kind(result.local),
        status: result.status(),
        next: steps,
        page: result.page,
        sources: result.sources,
        problems: result.problems,
        incomplete: result.incomplete,
        fields: crate::fields::Chosen::new(request, &globals.fields),
    };
    Ok((meta, result.body))
}
pub(crate) fn tool(args: &[OsString], context: Context<'_>) -> io::Result<Outcome> {
    tool_using(args, context, true)
}
pub(crate) fn tool_http(args: &[OsString], context: Context<'_>) -> io::Result<Outcome> {
    tool_using(args, context, false)
}
fn tool_using(args: &[OsString], context: Context<'_>, allow_save: bool) -> io::Result<Outcome> {
    let refused = args.iter().filter_map(|arg| arg.to_str()).find_map(|arg| {
        ["--record", "--replay", "--case-cache"]
            .into_iter()
            .find(|flag| arg == *flag || arg.starts_with(&format!("{flag}=")))
    });
    if let Some(flag) = refused {
        return usage_envelope(UsageError::argument(flag.into()), Encoding::Mcp);
    }
    if let Some(error) = mcp_policy::saved_refusal(context, args, !allow_save) {
        return usage_envelope(error, Encoding::Mcp);
    }
    dispatch_using(
        context.root,
        context.settings,
        args,
        allow_save,
        Some(context),
        Encoding::Mcp,
    )
}
fn usage(
    root: &crate::grammar::Root,
    args: &[OsString],
    encoding: Encoding,
) -> io::Result<Outcome> {
    parse_refusal(
        root,
        args,
        crate::grammar::ParseInvalid::default(),
        encoding,
    )
}
fn parse_refusal(
    root: &crate::grammar::Root,
    args: &[OsString],
    cause: crate::grammar::ParseInvalid,
    encoding: Encoding,
) -> io::Result<Outcome> {
    if let Some(UsageError::Arguments(arguments)) = &cause.usage
        && arguments.argument.is_some()
        && !arguments.next.is_empty()
    {
        return usage_envelope(UsageError::Arguments(arguments.clone()), encoding);
    }
    if let Some((word, path)) = crate::grammar::unknown_command(root, args) {
        return usage_envelope(
            UsageError::UnknownCommand {
                word,
                next: biomcp_types::Step {
                    kind: biomcp_types::StepKind::Configure,
                    args: std::iter::once("help".into())
                        .chain(path.into_iter().map(String::into_boxed_str))
                        .collect::<Vec<_>>()
                        .into(),
                    options: Default::default(),
                },
            },
            encoding,
        );
    }
    let mut words = crate::grammar::command_words(root, args);
    let root = words.next();
    let mut arguments = match cause.usage {
        Some(UsageError::Arguments(arguments)) => arguments,
        Some(error) => return usage_envelope(error, encoding),
        None => {
            if cause.argument.is_none()
                && !matches!(
                    root,
                    Some("sync" | "key" | "store" | "version" | "mcp-config" | "skill")
                )
                && !root.is_some_and(|root| {
                    crate::grammar::command_paths()
                        .iter()
                        .any(|(verb, _, _)| *verb == root)
                })
            {
                return usage_envelope(UsageError::Schema, encoding);
            }
            UsageArguments::default()
        }
    };
    if root == Some("get") && words.next() == Some("variant") {
        arguments.message = Some(biomcp_types::ErrorMessage::VariantIdentifier);
    }
    if root == Some("mcp-config") {
        arguments.next = vec![biomcp_types::Step {
            kind: biomcp_types::StepKind::Configure,
            args: vec!["mcp-config".into(), "--client".into(), "mcp-servers".into()].into(),
            options: Default::default(),
        }];
    }
    if root == Some("key") {
        arguments.next = biomcp_query::sources::keys()
            .iter()
            .map(|name| biomcp_types::Step {
                kind: biomcp_types::StepKind::Configure,
                args: vec![
                    "help".into(),
                    "key".into(),
                    biomcp_query::sources::key_name(*name).into(),
                ]
                .into(),
                options: Default::default(),
            })
            .collect();
    }
    if let Some(option) = cause.argument {
        arguments.argument = Some(option.into());
    }
    usage_envelope(UsageError::Arguments(arguments), encoding)
}

fn key_help(name: biomcp_fetch::SecretName, encoding: Encoding) -> io::Result<Outcome> {
    let source = biomcp_query::sources::key_source(name);
    let word = biomcp_query::sources::key_name(name);
    let suffix = biomcp_query::sources::key_suffix(name);
    let docs_url = crate::help::key_documentation(word);
    let data = biomcp_types::KeyHelp {
        docs_url: (!matches!(encoding, Encoding::Markdown))
            .then(|| crate::help::credential_documentation_reference(&docs_url, suffix)),
        guidance: Some(
            biodata::Text::new(&format!("biomcp key set {word}{suffix}"))
                .map_err(io::Error::other)?,
        ),
        source,
        config: biodata::Text::new(&format!("keys.{}", name.config())).map_err(io::Error::other)?,
        environment: biodata::Text::new(name.environment()).map_err(io::Error::other)?,
    };
    if let Some(width) = encoding.help_width() {
        return Ok(encoding.text(crate::help::plain::key(&data, &docs_url, width)));
    }
    encoding.encode_help(
        Envelope::new(Status::Complete, biomcp_types::EmptyQuery {}, Some(data)),
        &docs_url,
    )
}

fn query_context<'a>(
    fetch: &'a biomcp_fetch::Fetch,
    fresh: bool,
    settings: &crate::config::Settings,
    encoding: Encoding,
) -> io::Result<biomcp_query::Ctx<'a>> {
    Ok(biomcp_query::Ctx {
        ncbi_email: crate::config::ncbi_email(settings)
            .map_err(|_| io::Error::other("local configuration failed"))?,
        fetch,
        budget: crate::config::timeouts::command_budget(settings),
        fresh,
        drug_name_limit: crate::config::drug_name_limit(settings),
        drug_name_lookup: crate::config::drug_name_lookup(settings),
        label_bytes: crate::config::drug_label_bytes(settings),
        trial_batch_bytes: crate::config::trial_batch_bytes(settings, encoding),
        fit_deadline: crate::config::transcript_fit_deadline(settings),
    })
}

/// Run each part of a several-section drug get with the configured defaults.
fn run_parts(
    fetch: &biomcp_fetch::Fetch,
    parts: &[biomcp_types::DrugGet],
    fresh: bool,
    settings: &crate::config::Settings,
    encoding: Encoding,
) -> io::Result<Vec<(Request, biomcp_query::Outcome)>> {
    let requests = parts
        .iter()
        .map(|part| crate::config::request_defaults(settings, &Request::GetDrug(part.clone())))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::other("local configuration failed"))?;
    let parts = requests
        .iter()
        .map(|request| match request {
            Request::GetDrug(part) => Ok(part.clone()),
            _ => Err(io::Error::other("drug section part")),
        })
        .collect::<io::Result<Vec<_>>>()?;
    let cx = query_context(fetch, fresh, settings, encoding)?;
    Ok(requests
        .into_iter()
        .zip(biomcp_query::run_drug_parts(&cx, &parts))
        .collect())
}

fn pool_error(
    mismatch: bool,
    steps: Vec<biomcp_types::Step>,
    encoding: Encoding,
) -> io::Result<Outcome> {
    let restart = steps
        .into_iter()
        .next()
        .ok_or_else(|| io::Error::other("missing restart"))?;
    if mismatch {
        usage_envelope(UsageError::PoolMismatch { restart }, encoding)
    } else {
        encoding.encode(
            ErrorEnvelope::expired_pool(restart),
            crate::exit::Status::Expired,
        )
    }
}

pub(crate) fn usage_envelope(error: UsageError, encoding: Encoding) -> io::Result<Outcome> {
    encoding.usage(error)
}

fn response_status(result: &biomcp_query::Outcome) -> crate::exit::Status {
    if result.local.is_some() {
        crate::exit::Status::Local
    } else {
        crate::exit::Status::from(result.status())
    }
}

fn bundle_source(bundle: Bundle) -> biomcp_types::Source {
    bundle.source()
}
