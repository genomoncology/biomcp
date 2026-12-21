//! Project only protocol-owned Steps; upstream text and query values remain data.
use serde::Deserialize;
use serde_json::{Value, json};

pub(in crate::mcp) fn project(
    root: &crate::grammar::Root,
    value: &mut Value,
    tools: &super::grouping::Catalog,
) -> std::io::Result<Vec<Value>> {
    let Some(id) = value.get("schema").and_then(Value::as_str) else {
        return Ok(Vec::new());
    };
    let text =
        crate::schema::find(id).ok_or_else(|| std::io::Error::other("missing reply schema"))?;
    let schema: Value = serde_json::from_str(text).map_err(std::io::Error::other)?;
    let retryable = value
        .get("sources")
        .and_then(Value::as_array)
        .is_some_and(|sources| {
            sources.iter().any(|source| {
                biomcp_types::SourceOutcome::deserialize(source)
                    .is_ok_and(|outcome| outcome.retryable())
            })
        });
    let stale = value
        .get("sources")
        .and_then(Value::as_array)
        .is_some_and(|sources| {
            sources
                .iter()
                .any(|source| source.get("state").and_then(Value::as_str) == Some("stale"))
        });
    let failed = value.get("status").and_then(Value::as_str) == Some("failed");
    let mut calls = Vec::new();
    for path in crate::schema::steps::paths(&schema, &schema, value)
        .into_iter()
        .rev()
    {
        let call = value.pointer(&path).and_then(|step| {
            let words = step.get("args")?.as_array()?;
            let Some(args) = without_globals(root, words, false) else {
                return match step.get("kind").and_then(Value::as_str) {
                    Some("fresh") => refresh(root, words, tools, (retryable, failed, stale)),
                    Some("page") => fresh_page(root, words, tools),
                    _ => None,
                };
            };
            let Some(mut call) = super::summary::translate(root, &args, tools) else {
                return sync(root, words, tools);
            };
            if let Some(chosen) = chosen_fields(words) {
                let arguments = call.get_mut("arguments")?.as_object_mut()?;
                arguments.insert("fields".into(), chosen);
            }
            if let Some(kind) = step.get("kind") {
                call.as_object_mut()?.insert("kind".into(), kind.clone());
            }
            if let Some(options) = step.get("options").and_then(Value::as_object)
                && let Some(options) = options_for(&call, &args, options, tools)
            {
                call.as_object_mut()?.insert("options".into(), options);
            }
            Some(call)
        });
        if let Some(call) = call {
            if let Some(step) = value.pointer_mut(&path) {
                *step = call.clone();
            }
            calls.push(call);
        } else {
            crate::schema::steps::remove(value, &path);
        }
    }
    calls.reverse();
    Ok(calls)
}

fn has_biomcp(tools: &super::grouping::Catalog) -> bool {
    tools
        .tools
        .iter()
        .any(|tool| tool.get("name").and_then(Value::as_str) == Some("biomcp"))
}

/// Keep a checked refresh on transports that permit the fresh flag.
fn refresh(
    root: &crate::grammar::Root,
    words: &[Value],
    tools: &super::grouping::Catalog,
    (retryable, failed, stale): (bool, bool, bool),
) -> Option<Value> {
    use biomcp_types::Request;
    let args = words
        .iter()
        .map(|word| word.as_str().map(std::ffi::OsString::from))
        .collect::<Option<Vec<_>>>()?;
    let mut parsed = crate::grammar::parse(root, &args).ok()?;
    let Some(biomcp_query::Action::Run {
        request,
        fresh: true,
    }) = &parsed.action
    else {
        return None;
    };
    let supported = retryable
        || match request {
            Request::GetDrug(_)
            | Request::GetDrugBatch(_)
            | Request::GetDrugMarkets(_)
            | Request::SearchDrug(_) => true,
            Request::SearchArticle(_)
            | Request::ArticleCitations(_)
            | Request::ArticleReferences(_) => failed,
            _ => false,
        };
    if !supported || !tools.permits(&mut parsed) {
        return None;
    }
    if !has_biomcp(tools) {
        // Without the `biomcp` escape-hatch tool, never emit its name; project a retryable
        // non-stale failure cleanly to its typed tool as a restart, or omit stale refreshes.
        if !retryable || stale {
            return None;
        }
        let stripped = without_globals(root, words, true)?;
        let mut call = super::summary::translate(root, &stripped, tools)?;
        if let Some(chosen) = chosen_fields(words) {
            let arguments = call.get_mut("arguments")?.as_object_mut()?;
            arguments.insert("fields".into(), chosen);
        }
        call.as_object_mut()?
            .insert("kind".into(), json!("restart"));
        return Some(call);
    }
    Some(json!({"kind":"fresh","name":"biomcp","arguments":{"args":words}}))
}

/// Keep a checked `--fresh` page continuation on transports that permit the fresh flag.
fn fresh_page(
    root: &crate::grammar::Root,
    words: &[Value],
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let args = words
        .iter()
        .map(|word| word.as_str().map(std::ffi::OsString::from))
        .collect::<Option<Vec<_>>>()?;
    let mut parsed = crate::grammar::parse(root, &args).ok()?;
    if !matches!(
        parsed.action,
        Some(biomcp_query::Action::Run { fresh: true, .. })
    ) || !tools.permits(&mut parsed)
        || !has_biomcp(tools)
    {
        return None;
    }
    Some(json!({"kind":"page","name":"biomcp","arguments":{"args":words}}))
}

/// No typed tool syncs a bundle, so a sync step becomes the general `biomcp` tool's call where
/// this transport permits sync; elsewhere the step is left out (1258).
pub(super) fn sync(
    root: &crate::grammar::Root,
    words: &[Value],
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let args = words
        .iter()
        .map(|word| word.as_str().map(std::ffi::OsString::from))
        .collect::<Option<Vec<_>>>()?;
    let mut parsed = crate::grammar::parse(root, &args).ok()?;
    if !matches!(parsed.action, Some(biomcp_query::Action::Sync { .. }))
        || parsed
            .action
            .as_ref()
            .is_some_and(crate::command::mcp_policy::cli_only_sync)
        || !tools.permits(&mut parsed)
        || !has_biomcp(tools)
    {
        return None;
    }
    Some(json!({"kind":"sync","name":"biomcp","arguments":{"args":words}}))
}

/// The typed call for command words, with any carried `--fields=a,b` as its `fields` list.
pub(super) fn call(
    root: &crate::grammar::Root,
    words: &[Value],
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let args = without_globals(root, words, false)?;
    let mut call = super::summary::translate(root, &args, tools)?;
    if let Some(chosen) = chosen_fields(words) {
        let arguments = call.get_mut("arguments")?.as_object_mut()?;
        arguments.insert("fields".into(), chosen);
    }
    Some(call)
}

/// A step's command-line options under the argument names the called tool advertises; an
/// option the tool does not advertise is left out.
fn options_for(
    call: &Value,
    args: &[Value],
    options: &serde_json::Map<String, Value>,
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let tool = tools
        .tools
        .iter()
        .find(|tool| tool.get("name") == call.get("name"))?;
    let mut schema = tool.get("inputSchema")?;
    if let Some(action) = call.pointer("/arguments/action").and_then(Value::as_str) {
        schema = schema.get("properties")?.get(action)?;
    }
    let properties = schema.get("properties")?;
    let command = super::name(args.first()?.as_str()?, args.get(1)?.as_str()?);
    let mut typed = serde_json::Map::new();
    let action = call.pointer("/arguments/action").and_then(Value::as_str);
    let sectioned = action
        .and_then(|action| call.pointer(&format!("/arguments/{action}/section")))
        .is_some_and(|section| !section.is_null() && section != &serde_json::json!([]));
    for (option, placeholder) in options {
        let field = paging_field(properties, sectioned, option.trim_start_matches('-'));
        let named = super::grouping::advertised(&command, &serde_json::json!({ field: null }));
        let Some(name) = named.as_object().and_then(|fields| fields.keys().next()) else {
            continue;
        };
        if property(schema, name).is_some() {
            typed.insert(name.clone(), placeholder.clone());
        }
    }
    (!typed.is_empty()).then_some(Value::Object(typed))
}

/// The typed field a taught paging option stands for (1061): `--limit` and `--offset` page a
/// section where only the section fields exist or a section is named, and the candidate names
/// are the list fields.
fn paging_field(properties: &Value, sectioned: bool, option: &str) -> String {
    let field = option.replace('-', "_");
    let section = format!("section_{field}");
    let both = properties.get(&field).is_some() && properties.get(&section).is_some();
    match field.strip_prefix("candidate_") {
        Some(list) => list.into(),
        None if matches!(field.as_str(), "limit" | "offset")
            && properties.get(&section).is_some()
            && (sectioned || !both) =>
        {
            section
        }
        None => field,
    }
}

/// A carried `--fields=a,b` global becomes the typed call's `fields` list.
fn chosen_fields(words: &[Value]) -> Option<Value> {
    let chosen = words
        .iter()
        .filter_map(Value::as_str)
        .find_map(|word| word.strip_prefix("--fields="))?;
    Some(Value::Array(
        chosen
            .split(',')
            .map(|name| Value::String(name.into()))
            .collect(),
    ))
}

fn without_globals(
    root: &crate::grammar::Root,
    args: &[Value],
    drop_fresh: bool,
) -> Option<Vec<Value>> {
    let mut result = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let text = word.as_str()?;
        if text == "--" {
            result.push(word.clone());
            result.extend(words.cloned());
            break;
        }
        let flag = text
            .strip_prefix("--")
            .unwrap_or_default()
            .split('=')
            .next()?;
        // Typed tools do not advertise the force-refresh global. Omitting it would
        // change a refresh into an ordinary cached call, so omit that suggestion unless
        // projecting a live retryable failure without the `biomcp` tool.
        if flag == "fresh" {
            if drop_fresh {
                continue;
            }
            return None;
        }
        if let Some(global) = root
            .get_arguments()
            .find(|arg| arg.get_long() == Some(flag))
        {
            if global.get_action().takes_values() && !text.contains('=') {
                words.next()?;
            }
        } else {
            result.push(word.clone());
        }
    }
    Some(result)
}

pub(super) fn allowed(call: &Value, tools: &[Value]) -> bool {
    tools
        .iter()
        .find(|tool| tool.get("name") == call.get("name"))
        .is_some_and(|tool| choices(&tool["inputSchema"], &call["arguments"]))
}

/// Candidate aliases use the corresponding list field's schema. A typed action
/// accepts these grammar aliases without repeating the paging fields in its schema.
fn property<'a>(schema: &'a Value, key: &str) -> Option<&'a Value> {
    let fields = schema.get("properties")?;
    fields.get(key).or_else(|| {
        if schema.get("additionalProperties") == Some(&Value::Bool(false))
            || !crate::grammar::paging::both(schema)
        {
            return None;
        }
        let (_, field) = crate::grammar::paging::CANDIDATES
            .into_iter()
            .find(|(candidate, _)| *candidate == key)?;
        fields.get(field)
    })
}

// The canonical parser already checks types, ranges and required fields. The
// advertised schema can additionally remove fields and narrow enum choices.
fn choices(schema: &Value, value: &Value) -> bool {
    if schema
        .get("enum")
        .and_then(Value::as_array)
        .is_some_and(|values| !values.contains(value))
    {
        return false;
    }
    if let Some(branches) = schema
        .get("anyOf")
        .or_else(|| schema.get("oneOf"))
        .and_then(Value::as_array)
    {
        return branches.iter().any(|branch| choices(branch, value));
    }
    if schema.get("type") == Some(&Value::String("null".into())) {
        return value.is_null();
    }
    match value {
        Value::Object(fields) => fields.iter().all(|(key, value)| {
            property(schema, key).map_or_else(
                // Keep suggestions on known fields even where the action admits extra names.
                || {
                    schema.get("properties").is_none()
                        && schema.get("additionalProperties") != Some(&Value::Bool(false))
                },
                |node| choices(node, value),
            )
        }),
        Value::Array(values) => schema
            .get("items")
            .is_none_or(|node| values.iter().all(|value| choices(node, value))),
        _ => true,
    }
}
