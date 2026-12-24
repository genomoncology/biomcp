//! Typed tools derive their contracts and CLI spelling from the command registry.
mod arguments;
pub(crate) mod catalog;
pub(super) use catalog::instructions;
mod description;
mod examples;
pub(crate) use examples::calls as example_calls;
pub(in crate::mcp) mod followups;
mod forms;
mod grouping;
#[path = "../../typed_guidance.rs"]
mod guidance;
pub(super) mod recovery;
pub(super) use grouping::Catalog;
mod help;
mod refusal;
mod saved;
mod summary;
mod validation;

pub(super) fn prepare(
    outcome: &mut crate::command::Outcome,
    context: crate::command::Context<'_>,
    args: &[std::ffi::OsString],
    read_only: bool,
) -> io::Result<()> {
    if crate::config::mcp_tool_mode(context.globals, context.settings)
        != crate::config::ToolMode::Typed
    {
        return Ok(());
    }
    let advertised = catalog(context, read_only)?;
    prepare_with_catalog(outcome, context, args, &advertised)
}

/// Spell the reply's next steps as tool calls; a refused option with none gets its correction.
pub(super) fn prepare_with_catalog(
    outcome: &mut crate::command::Outcome,
    context: crate::command::Context<'_>,
    args: &[std::ffi::OsString],
    advertised: &Catalog,
) -> io::Result<()> {
    if crate::config::mcp_tool_mode(context.globals, context.settings)
        != crate::config::ToolMode::Typed
    {
        return Ok(());
    }
    let value = outcome.value_mut()?;
    followups::project(context.root, value, advertised)?;
    recovery::project(context.root, value, args, advertised);
    if value
        .get("next")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
        && value.get("status") == Some(&json!("usage"))
        && let Some(mut call) = summary::correction(context.root, value, args, advertised)
        && let Some(fields) = value.as_object_mut()
    {
        if let Some(call) = call.as_object_mut() {
            call.insert("kind".into(), json!("configure"));
        }
        fields.insert("next".into(), json!([call]));
    }
    if super::discovery::configured(context)
        && value.get("status") == Some(&json!("usage"))
        && matches!(
            value.pointer("/error/code").and_then(Value::as_str),
            Some(
                "usage.arguments"
                    | "usage.unsupported_filter"
                    | "usage.schema"
                    | "usage.unknown_command"
            )
        )
        && let Some(tool) = advertised.current.as_deref()
        && let Some(fields) = value.as_object_mut()
    {
        let lookup = json!({
            "kind": "configure",
            "name": "search_tools",
            "arguments": {"name": tool}
        });
        let mut steps = fields
            .remove("next")
            .and_then(|next| match next {
                Value::Array(steps) => Some(steps),
                _ => None,
            })
            .unwrap_or_default();
        steps.retain(|step| {
            step != &lookup
                && !(step.get("name") == Some(&json!("help"))
                    && step.pointer("/arguments/command") == Some(&json!("")))
        });
        steps.insert(0, lookup);
        fields.insert("next".into(), Value::Array(steps));
    }
    Ok(())
}

pub(super) fn tool_result(
    id: Value,
    completed: &super::research::Completed,
    version: super::protocol::ReplyVersion,
    context: crate::command::Context<'_>,
) -> Value {
    super::protocol::tool_result(id, &completed.outcome, version, context)
}

use biomcp_types::ErrorMessage;
use serde_json::{Value, json};
use std::io;

fn name(verb: &str, entity: &str) -> String {
    catalog::front_map::command_name(verb, entity)
}
/// Catalog tools that are not entity tools. A test walks the real catalog against this list.
const FIXED_TOOLS: [&str; 5] = ["biomcp", "help", "search", "fetch", saved::NAME];
/// Whether a caller-supplied tool name is one this build can serve, so it is safe to log.
pub(in crate::mcp) fn served(tool: &str) -> bool {
    FIXED_TOOLS.contains(&tool) || entity_tool(tool)
}

pub(super) fn entity_tool(tool: &str) -> bool {
    catalog::front_map::ENTITY_TOOLS
        .iter()
        .any(|(name, ..)| *name == tool)
}
pub(in crate::mcp) fn schema(id: &str) -> io::Result<Value> {
    serde_json::from_str(
        crate::schema::find(id).ok_or_else(|| io::Error::other("missing query schema"))?,
    )
    .map_err(Into::into)
}
pub(super) fn tools(
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<Vec<Value>> {
    let mut tools = discovery_tools(context, read_only, &[])?;
    for tool in &mut tools {
        if let Some(description) = tool["description"].as_str() {
            tool["description"] = json!(format!(
                "{description} Reply schema: biomcp schema <id>, id from the reply's schema field."
            ));
        }
    }
    grouping::check_budget(context.settings, &tools)?;
    Ok(tools)
}

pub(super) fn discovery_tools(
    context: crate::command::Context<'_>,
    read_only: bool,
    outputs: &[&str],
) -> io::Result<Vec<Value>> {
    Ok(build_catalog(context, read_only, outputs)?.tools)
}
pub(in crate::mcp) fn catalog(
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<grouping::Catalog> {
    build_catalog(context, read_only, &[])
}

fn build_catalog(
    context: crate::command::Context<'_>,
    read_only: bool,
    outputs: &[&str],
) -> io::Result<grouping::Catalog> {
    let enum_limit = crate::config::mcp_typed_schema_options(context.settings).1;
    let excluded = catalog::excluded(context)?;
    let commands = crate::grammar::command_paths()
        .into_iter()
        .map(|(verb, entity, id)| {
            let schema = schema(id)?;
            if !catalog::available(verb, entity, &schema, &excluded, context.globals.hosted) {
                return Ok(None);
            }
            let read_only = read_only || !crate::command::mcp_policy::can_save(&schema);
            let relevant = catalog::relevant(verb, entity, &schema, &excluded);
            let mut schema = catalog::schema(schema, &relevant);
            if context.globals.hosted {
                schema = catalog::hosted_schema(schema, verb, entity, &excluded);
            }
            let sources = crate::help::coverage::command_sources(verb, entity, &schema)
                .into_iter()
                .filter(|word| {
                    word.parse::<biomcp_types::Source>()
                        .is_ok_and(|source| !excluded.contains(&source))
                })
                .collect();
            let description = description::render(verb, entity, &schema, &sources, &excluded);
            let mut input = arguments::input_with_limit(&schema, enum_limit);
            forms::advertise(&mut input, &forms::forms(verb, &schema), false);
            forms::unadvertise(&mut input, &schema);
            let caller_schema = catalog::caller_schema(schema, verb, entity, &excluded);
            let canonical = json!({"name":name(verb, entity),
                "inputSchema":arguments::input_with_limit(&caller_schema, usize::MAX)});
            Ok(Some(grouping::Command {
                path: (verb, entity, id),
                description,
                input,
                read_only,
                sources,
                canonical,
            }))
        })
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    grouping::catalog(context, read_only, outputs, commands, excluded)
}
pub(super) fn parse(
    context: crate::command::Context<'_>,
    params: &Value,
    mode: crate::config::ToolMode,
    fresh: bool,
    read_only: bool,
) -> Option<Result<super::research::Call, Rejected>> {
    if mode == crate::config::ToolMode::Single {
        return super::research::parse(params).map(Ok);
    }
    let root = context.root;
    let mut catalog = catalog(context, read_only).ok()?;
    let called = params.get("name")?.as_str()?;
    catalog.current = Some(called.into());
    if called == saved::NAME {
        return saved::parse(context, params, read_only, catalog);
    }
    if matches!(called, "help" | "biomcp" | "search" | "fetch") {
        return parse_fixed_tool(context, called, params, catalog);
    }
    let (tool, _, placed, ..) = catalog::front_map::ENTITY_TOOLS
        .iter()
        .find(|(tool, ..)| *tool == called)?;
    let empty = serde_json::Map::new();
    let fields = match params.get("arguments") {
        Some(Value::Object(fields)) => fields,
        Some(Value::Null) | None => &empty,
        Some(_) => return None,
    };
    let action = fields.get("action").and_then(Value::as_str);
    let Some(&(action, command, _)) = placed.iter().find(|(placed, _, _)| Some(*placed) == action)
    else {
        let actions = catalog.actions(tool);
        let section = action.and_then(|word| refusal::section(root, placed, word, fields));
        return Some(Err(rejected(
            "action",
            &actions,
            section,
            catalog,
            cause(action),
        )));
    };
    // Schema-filling clients may populate every action. Only the chosen payload is read.
    if let Some(key) = fields.keys().find(|key| {
        !matches!(key.as_str(), "action" | "fields")
            && !placed.iter().any(|(name, ..)| *name == key.as_str())
    }) {
        return Some(Err(rejected(
            key,
            &["action".into(), action.into()],
            None,
            catalog,
            ErrorMessage::ArgumentUnknown,
        )));
    }
    let path = crate::grammar::command_paths()
        .into_iter()
        .find(|&(verb, entity, _)| name(verb, entity) == command)?;
    let mut values = fields.get(action).cloned().unwrap_or_else(|| json!({}));
    let chosen = match refusal::take_fields(fields.get("fields"), &mut values) {
        Ok(chosen) => chosen,
        Err(cause) => {
            let form = refusal::fields_form(&cause);
            return Some(Err(rejected("fields", &[form], None, catalog, cause)));
        }
    };
    command_call(
        root,
        path,
        action,
        &values,
        (fresh, chosen.as_deref()),
        catalog,
    )
}

/// Check one action's object against its command's schema and spell its CLI call.
fn command_call(
    root: &crate::grammar::Root,
    (verb, entity, id): (&'static str, &'static str, &'static str),
    action: &str,
    values: &Value,
    (fresh, chosen): (bool, Option<&str>),
    catalog: Catalog,
) -> Option<Result<super::research::Call, Rejected>> {
    let schema = schema(id).ok()?;
    let input = arguments::input(&schema);
    let forms = forms::forms(verb, &schema);
    let mut values = values.clone();
    forms::omit_unset(&mut values, &forms, &input, &schema);
    let normalized = forms::normalize(&mut values, &forms, &input);
    // Either paging name reaches the field the command reads it from (1061).
    if let Some(fields) = values.as_object_mut() {
        crate::grammar::paging::rename(&schema, fields);
    }
    let refused = normalized.err().or_else(|| {
        (!validation::valid(&input, &values)).then(|| {
            let unknown = refusal::unknown(&input, &values);
            forms::Refused {
                cause: match unknown.as_deref() {
                    Some("hgvs") if (verb, entity) == ("search", "variant") => {
                        ErrorMessage::ArgumentHgvsSearch
                    }
                    Some(_) => ErrorMessage::ArgumentUnknown,
                    None => ErrorMessage::ArgumentValue,
                },
                argument: unknown.unwrap_or_else(|| action.into()),
                valid: refusal::names(&input, &forms),
            }
        })
    });
    if let Some(refused) = refused {
        let known = refusal::known(&input, &values);
        let args = arguments::cli(root, verb, entity, &schema, &known)?;
        let specific = (refused.cause == ErrorMessage::ArgumentUnknown
            && refused.argument == "source"
            && values.as_object()?.len() == known.as_object()?.len() + 1)
            .then(|| refusal::source(root, &[verb, entity], &args, &values))
            .flatten();
        let mut error = refusal::arguments(&refused, &["help", verb, entity])?;
        if let Some(specific) = specific {
            error = specific;
        } else if let biomcp_types::UsageError::Arguments(usage) = &mut error {
            let steps = refusal::split(root, (verb, entity), &schema, &values, &refused, chosen);
            if !steps.is_empty() {
                usage.next = steps;
            } else if (verb, entity) == ("get", "cell-line")
                && refused.cause == ErrorMessage::ArgumentValue
                && let Some(step) = values
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(crate::grammar::cell_line_name)
            {
                usage.next = vec![step];
                usage.message = crate::grammar::needs((verb, entity), &usage.next);
            } else if refusal::unknown(&input, &values).as_ref() == Some(&refused.argument)
                && let Some(step) = refusal::fix(root, &args, &input, &values)
            {
                usage.next = vec![step];
            }
        }
        return Some(Err(Rejected {
            error,
            args,
            command: Some((verb, entity, id)),
            catalog: Some(catalog),
        }));
    }
    let mut args = arguments::cli(root, verb, entity, &schema, &values)?;
    if fresh {
        args.insert(2, "--fresh".into());
    }
    if let Some(chosen) = chosen {
        args.insert(0, format!("--fields={chosen}").into());
    }
    Some(Ok(super::research::Call {
        args,
        projection: super::research::Projection::Cli,
        catalog: Some(catalog),
    }))
}

fn parse_fixed_tool(
    context: crate::command::Context<'_>,
    called: &str,
    params: &Value,
    catalog: Catalog,
) -> Option<Result<super::research::Call, Rejected>> {
    if called != "help" && !catalog.tools.iter().any(|tool| tool["name"] == called) {
        return None;
    }
    let parsed = if called == "help" {
        help::parse(params)
    } else {
        super::research::parse(params)
    };
    match parsed {
        Some(mut call) => {
            call.catalog = Some(catalog);
            Some(Ok(call))
        }
        None if super::discovery::configured(context) => {
            let expected = match called {
                "help" => "command",
                "biomcp" => "args",
                "search" => "query",
                "fetch" => "id",
                _ => return None,
            };
            simple_rejection(params, expected, catalog)
        }
        None => None,
    }
}

/// Refuse a single-parameter tool call (`help`, `biomcp`, `search`, `fetch`) in compact mode
/// as a usage error so its first next step offers `search_tools {"name": TOOL}`.
fn simple_rejection(
    params: &Value,
    expected: &str,
    catalog: Catalog,
) -> Option<Result<super::research::Call, Rejected>> {
    let empty = serde_json::Map::new();
    let fields = match params.get("arguments") {
        Some(Value::Object(fields)) => fields,
        Some(Value::Null) | None => &empty,
        Some(_) => return None,
    };
    if let Some(unknown) = fields.keys().find(|key| key.as_str() != expected) {
        return Some(Err(rejected(
            unknown,
            &[expected.into()],
            None,
            catalog,
            ErrorMessage::ArgumentUnknown,
        )));
    }
    let message = if fields.contains_key(expected) {
        ErrorMessage::ArgumentValue
    } else {
        ErrorMessage::ArgumentMissing
    };
    Some(Err(rejected(expected, &[], None, catalog, message)))
}

/// Refuse an entity call's own shape: a missing or unknown action, or a field beside it.
/// A guessed action that is a section of get is answered with that get call.
fn rejected(
    argument: &str,
    valid: &[String],
    fix: Option<Vec<std::ffi::OsString>>,
    catalog: Catalog,
    message: ErrorMessage,
) -> Rejected {
    let args = fix.unwrap_or_else(|| vec!["help".into()]);
    let step = biomcp_types::Step {
        kind: if args.first().is_some_and(|word| word == "help") {
            biomcp_types::StepKind::Configure
        } else {
            biomcp_types::StepKind::Section
        },
        args: args
            .iter()
            .map(|word| word.to_string_lossy().into())
            .collect(),
        options: Default::default(),
    };
    let error = biomcp_types::UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some(argument.into()),
        valid_values: (!valid.is_empty())
            .then(|| {
                valid
                    .iter()
                    .map(|value| biodata::Text::new(value).ok())
                    .collect::<Option<Vec<_>>>()
                    .map(Into::into)
            })
            .flatten(),
        next: vec![step],
        message: Some(message),
    });
    Rejected {
        error,
        args: vec!["help".into()],
        command: None,
        catalog: Some(catalog),
    }
}

/// A required word left out is missing; one given but not accepted is a bad value.
fn cause(given: Option<&str>) -> ErrorMessage {
    given.map_or(ErrorMessage::ArgumentMissing, |_| {
        ErrorMessage::ArgumentValue
    })
}

pub(super) struct Rejected {
    error: biomcp_types::UsageError,
    args: Vec<std::ffi::OsString>,
    /// The command whose arguments were refused; none when the entity call's shape was.
    command: Option<(&'static str, &'static str, &'static str)>,
    catalog: Option<Catalog>,
}
pub(super) fn rejection(
    id: Value,
    mut rejected: Rejected,
    version: super::protocol::ReplyVersion,
    context: crate::command::Context<'_>,
    read_only: bool,
) -> io::Result<Value> {
    if context.globals.hosted
        && let Some((verb, entity, id)) = rejected.command
    {
        let excluded = catalog::excluded(context)?;
        let schema = catalog::hosted_schema(schema(id)?, verb, entity, &excluded);
        if let biomcp_types::UsageError::Arguments(arguments) = &mut rejected.error
            && let Some(values) = arguments.valid_values.take()
        {
            let forms = forms::forms(verb, &schema);
            let values = values
                .into_vec()
                .into_iter()
                .filter(|value| {
                    schema
                        .get("properties")
                        .and_then(|fields| fields.get(forms::field(&forms, value.as_str())))
                        .is_some()
                })
                .collect::<Vec<_>>();
            arguments.valid_values = (!values.is_empty()).then(|| values.into());
        }
    }
    let mut outcome =
        crate::command::usage_envelope(rejected.error, crate::command::Encoding::Mcp)?;
    super::hosted::project(
        &mut outcome,
        context,
        &rejected.args,
        rejected.catalog.as_ref(),
    )?;
    if let Some(catalog) = rejected.catalog.as_ref() {
        prepare_with_catalog(&mut outcome, context, &rejected.args, catalog)?;
    } else {
        prepare(&mut outcome, context, &rejected.args, read_only)?;
    }
    Ok(tool_result(
        id,
        &super::research::Completed { outcome },
        version,
        context,
    ))
}
