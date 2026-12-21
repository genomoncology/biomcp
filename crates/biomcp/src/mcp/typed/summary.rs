//! Translate checked CLI Steps, and a refused call's correction, to tool calls.
use serde_json::{Value, json};

// The parser names the rejected option; omit it and let the parser check the correction.
pub(super) fn correction(
    root: &crate::grammar::Root,
    value: &Value,
    args: &[std::ffi::OsString],
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let option = value.pointer("/error/option")?.as_str()?;
    let mut skip = false;
    let values = args
        .iter()
        .filter_map(|arg| {
            let arg = arg.to_str()?;
            if skip {
                skip = false;
                return None;
            }
            if option.starts_with("--") && arg == option {
                skip = true;
                return None;
            }
            if option.starts_with("--") && arg.starts_with(&format!("{option}=")) {
                return None;
            }
            Some(Value::from(arg))
        })
        .collect::<Vec<_>>();
    // A refusal that names no dropped option, such as the input beside a CIViC profile that is
    // not its own, has no correction: the same call would be refused again (1251).
    if values.len() == args.len() {
        return None;
    }
    translate(root, &values, tools)
}
pub(super) fn translate(
    root: &crate::grammar::Root,
    args: &[Value],
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    let args = args.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    if let Some(call) = super::help::next(root, &args) {
        return super::grouping::call(call, tools);
    }
    let mut argv = vec!["biomcp"];
    argv.extend(args);
    let matches = clap::Command::clone(root).try_get_matches_from(argv).ok()?;
    let (verb, matches) = matches.subcommand()?;
    let (entity, matches) = matches.subcommand()?;
    let (_, _, id) = crate::grammar::command_paths()
        .into_iter()
        .find(|(v, e, _)| *v == verb && *e == entity)?;
    let schema = super::schema(id).ok()?;
    let input = super::arguments::input(&schema);
    let normalized = crate::grammar::request_arguments(verb, entity, matches).ok()?;
    let mut arguments = serde_json::Map::new();
    for key in input.get("properties")?.as_object()?.keys() {
        // The grammar already selected explicit values and resolved aliases.
        // A normalized field like section_offset need not have a match under its own name.
        if let Some(value) = normalized.get(key) {
            let value = if (verb, entity) == ("get", "drug")
                && key == "input"
                && let Some([single]) = value.as_array().map(Vec::as_slice)
            {
                single.clone()
            } else {
                value.clone()
            };
            arguments.insert(key.clone(), value);
        } else if input.pointer(&format!("/properties/{key}/type")) == Some(&json!("boolean"))
            && matches.value_source(key) == Some(clap::parser::ValueSource::CommandLine)
        {
            arguments.insert(key.clone(), json!(matches.get_flag(key)));
        }
    }
    let arguments = Value::Object(arguments);
    checked_call(root, verb, entity, &schema, &arguments, tools)
}

fn checked_call(
    root: &crate::grammar::Root,
    verb: &str,
    entity: &str,
    schema: &Value,
    arguments: &Value,
    tools: &super::grouping::Catalog,
) -> Option<Value> {
    if !super::validation::valid(&super::arguments::input(schema), arguments) {
        return None;
    }
    let args = super::arguments::cli(root, verb, entity, schema, arguments)?;
    let mut parsed = crate::grammar::parse(root, &args).ok()?;
    if !tools.permits(&mut parsed) {
        return None;
    }
    let call = json!({"name":super::name(verb,entity),"arguments":arguments});
    if !matches!(parsed.action, Some(biomcp_query::Action::Run { .. })) {
        return None;
    }
    super::grouping::call(call, tools)
}
