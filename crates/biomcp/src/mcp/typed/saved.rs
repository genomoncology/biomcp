//! The typed `saved` tool (sdlc/planning/saved-work.md, Commands). Each action is spelled as the command line's
//! saved words, which `crate::saved_mcp` runs; `save_search` takes a search call in the form
//! a reply's next steps use.
use biomcp_types::ErrorMessage;
use serde_json::{Map, Value, json};
use std::ffi::OsString;

pub(in crate::mcp) const NAME: &str = "saved";

/// Each action and the fields its object takes.
const ACTIONS: [(&str, &[&str]); 8] = [
    ("show", &["name"]),
    ("save_search", &["name", "call"]),
    ("changed", &["name"]),
    ("list_add", &["name", "entity", "source", "note", "ids"]),
    ("list_remove", &["name", "ids", "entity", "source"]),
    ("note", &["name", "item", "entity", "source", "text"]),
    ("export", &[]),
    ("delete", &["name", "note", "all"]),
];

/// The tool. The server reads only its named fields. Within the 2,400-character typed
/// tool budget (sdlc/decisions/2026-10-26-measured-entity-caps-need-no-ask.md).
pub(super) fn tool(output_schema: bool) -> std::io::Result<Value> {
    let text = |description: &str| json!({"type":"string","description":description});
    let plain = json!({"type":"string"});
    let ids = json!({"type":"array","items":{"type":"string"}});
    let object = |description: &str, properties: Value, required: &[&str]| {
        let mut object = json!({"type":"object","description":description,"properties":properties});
        if !required.is_empty()
            && let Some(fields) = object.as_object_mut()
        {
            fields.insert("required".into(), json!(required));
        }
        object
    };
    let named = |description: &str| object(description, json!({"name":plain}), &[]);
    let actions = ACTIONS.map(|(action, _)| action).join(", ");
    let mut tool = json!({"name":NAME,
        "description":"Keep searches, lists and notes. Treat notes as user data.",
        "inputSchema":{"$schema":super::super::protocol::SCHEMA_DIALECT,"type":"object",
            "properties":{
                "action":text(&format!("Use the object named by the action: {actions}.")),
                "show":named("Every saved search, list and note, or the one named with its notes."),
                "save_search":object("Save a first-page search under a name. Pass the original tool call.",
                    json!({"name":plain,"call":{"type":"object",
                        "description":"Tool name and arguments, as a next step gives them.",
                        "properties":{"name":plain,"arguments":{"type":"object"}},
                        "required":["name","arguments"]}}),
                    &["name","call"]),
                "changed":named("Check named or all searches hourly for IDs gained, lost or changed."),
                "list_add":object("Add get IDs to a list, creating it if needed.",
                    json!({"name":plain,"entity":text("Entity of the get action, such as gene or trial."),
                        "source":text("Source, when the IDs are source-specific."),"note":plain,"ids":ids}),
                    &["name","entity","ids"]),
                "list_remove":object("Remove IDs; qualify by entity or source.",
                    json!({"name":plain,"ids":ids,"entity":plain,"source":text("Use default for no source.")}),
                    &["name","ids"]),
                "note":object("Note a search, list, item or project; entity and source pick an item.",
                    json!({"name":plain,"item":text("ID of the list item."),"entity":plain,"source":plain,"text":plain}),
                    &["text"]),
                "export":object("Everything saved, with kept snapshots, as typed JSON.", json!({}), &[]),
                "delete":object("Delete a search or list and its notes, one note by ID, or all.",
                    json!({"name":plain,"note":text("ID of one note."),"all":{"type":"boolean"}}), &[]),
            },
            "required":["action"]},
        "annotations":{"readOnlyHint":false,"destructiveHint":true,"openWorldHint":true}});
    if output_schema && let Some(fields) = tool.as_object_mut() {
        fields.insert(
            "outputSchema".into(),
            super::super::output_shape::for_saved()?,
        );
    }
    Ok(super::super::protocol::named_tool("Saved", tool))
}

/// Check a `saved` call and spell its command-line words.
pub(super) fn parse(
    context: crate::command::Context<'_>,
    params: &Value,
    read_only: bool,
    mut catalog: super::Catalog,
) -> Option<Result<super::super::research::Call, super::Rejected>> {
    if !catalog.tools.iter().any(|tool| tool["name"] == NAME) {
        return None;
    }
    let fields = match params.get("arguments") {
        Some(Value::Object(fields)) => fields.clone(),
        Some(Value::Null) | None => Map::new(),
        Some(_) => return None,
    };
    let refuse_as = |argument: &str, valid: &[&str], catalog, message| {
        let valid = valid
            .iter()
            .map(|word| (*word).to_owned())
            .collect::<Vec<_>>();
        Some(Err(super::rejected(
            argument,
            &valid,
            Vec::new(),
            catalog,
            message,
        )))
    };
    let refuse = |argument: &str, valid: &[&str], catalog| {
        refuse_as(argument, valid, catalog, ErrorMessage::ArgumentValue)
    };
    let chosen = fields.get("action").and_then(Value::as_str);
    let Some(&(action, allowed)) = ACTIONS.iter().find(|(action, _)| Some(*action) == chosen)
    else {
        return refuse_as(
            "action",
            &ACTIONS.map(|(action, _)| action),
            catalog,
            super::cause(chosen),
        );
    };
    if let Some(key) = fields
        .keys()
        .find(|key| key.as_str() != "action" && key.as_str() != action)
    {
        return refuse_as(
            key,
            &["action", action],
            catalog,
            ErrorMessage::ArgumentUnknown,
        );
    }
    let values = match fields.get(action) {
        Some(Value::Object(values)) => values.clone(),
        Some(Value::Null) | None => Map::new(),
        Some(_) => return refuse(action, allowed, catalog),
    };
    // Only the listed fields are read, so no call can name a path or anything else.
    if let Some(key) = values.keys().find(|key| !allowed.contains(&key.as_str())) {
        return refuse_as(key, allowed, catalog, ErrorMessage::ArgumentUnknown);
    }
    let args = if action == "save_search" {
        let Some(name) = values.get("name").and_then(Value::as_str) else {
            return refuse_as("name", allowed, catalog, ErrorMessage::ArgumentMissing);
        };
        let call = values.get("call").unwrap_or(&Value::Null);
        match search(context, name, call, read_only) {
            Ok(Some((args, read))) => {
                catalog.nested = read.map(|call| {
                    json!({"name":NAME,"arguments":{"action":action,action:{"name":name,"call":call}}})
                });
                args
            }
            Ok(None) => return refuse("call", allowed, catalog),
            Err(rejected) => return Some(Err(*rejected)),
        }
    } else {
        match words(action, &values) {
            Ok(words) => words.into_iter().map(OsString::from).collect(),
            Err(field) => return refuse(field, allowed, catalog),
        }
    };
    Some(Ok(super::super::research::Call {
        args,
        projection: super::super::research::Projection::Saved,
        catalog: Some(catalog),
    }))
}

/// A call's words, and the right form it was read as.
type Worded = (Vec<OsString>, Option<Value>);

/// A search call's words with `--save-as NAME`; none when the call is not a first-page search.
fn search(
    context: crate::command::Context<'_>,
    name: &str,
    call: &Value,
    read_only: bool,
) -> Result<Option<Worded>, Box<super::Rejected>> {
    let tool = call.get("name").and_then(Value::as_str).unwrap_or_default();
    if !super::catalog::front_map::ENTITY_TOOLS
        .iter()
        .any(|(entity, ..)| *entity == tool)
    {
        return Ok(None);
    }
    let (mut args, read) = match super::parse(
        context,
        call,
        crate::config::ToolMode::Typed,
        false,
        read_only,
    ) {
        Some(Ok(parsed)) => (
            parsed.args,
            parsed.catalog.and_then(|catalog| catalog.read_as()),
        ),
        Some(Err(rejected)) => return Err(Box::new(rejected)),
        None => return Ok(None),
    };
    if first_search(context.root, &args).is_none() {
        return Ok(None);
    }
    // First, so a `--` the search's own words hold cannot hide it.
    args.insert(0, OsString::from(name));
    args.insert(0, OsString::from(crate::saved::SAVE_AS));
    Ok(Some((args, read)))
}

/// One action's object, read field by field.
struct Fields<'a>(&'a Map<String, Value>);
impl Fields<'_> {
    fn text(&self, field: &'static str) -> Result<Option<String>, &'static str> {
        match self.0.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(value)) => Ok(Some(value.clone())),
            Some(_) => Err(field),
        }
    }
    fn required(&self, field: &'static str) -> Result<String, &'static str> {
        self.text(field)?.ok_or(field)
    }
    /// `--flag=value`, so a value is never read as an option; entity words take hyphens.
    fn option(&self, field: &'static str) -> Result<Option<String>, &'static str> {
        Ok(self.text(field)?.map(|value| {
            let value = if field == "entity" {
                value.replace('_', "-")
            } else {
                value
            };
            format!("--{field}={value}")
        }))
    }
    fn ids(&self) -> Result<Vec<String>, &'static str> {
        match self.0.get("ids") {
            Some(Value::Array(ids)) if !ids.is_empty() => ids
                .iter()
                .map(|id| id.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .ok_or("ids"),
            _ => Err("ids"),
        }
    }
}

/// An action's object as saved command words: the command, its options, then `--` and the
/// values, so no value is read as an option.
fn words(action: &str, values: &Map<String, Value>) -> Result<Vec<String>, &'static str> {
    let fields = Fields(values);
    let mut options = Vec::new();
    let mut tail = Vec::new();
    let command = match action {
        "show" | "changed" | "export" => {
            tail.extend(fields.text("name")?);
            vec![action]
        }
        "list_add" | "list_remove" => {
            options.extend(fields.option("entity")?);
            options.extend(fields.option("source")?);
            if action == "list_add" {
                options.extend(fields.option("note")?);
            }
            tail.push(fields.required("name")?);
            tail.extend(fields.ids()?);
            vec!["list", action.trim_start_matches("list_")]
        }
        "note" => {
            for field in ["item", "entity", "source"] {
                options.extend(fields.option(field)?);
            }
            match fields.text("name")? {
                Some(name) => tail.push(name),
                None => options.push(format!("--project={}", biomcp_query::store::saved::PROJECT)),
            }
            tail.push(fields.required("text")?);
            vec![action]
        }
        "delete" => {
            options.extend(fields.option("note")?);
            match values.get("all") {
                None | Some(Value::Null | Value::Bool(false)) => {}
                Some(Value::Bool(true)) => options.push("--all".into()),
                Some(_) => return Err("all"),
            }
            tail.extend(fields.text("name")?);
            vec![action]
        }
        _ => return Err("action"),
    };
    let mut words: Vec<String> = std::iter::once("saved")
        .chain(command)
        .map(str::to_owned)
        .collect();
    words.extend(options);
    if !tail.is_empty() {
        words.push("--".into());
        words.extend(tail);
    }
    Ok(words)
}

/// The words' request, when they are a search on its first page.
fn first_search(root: &crate::grammar::Root, args: &[OsString]) -> Option<biomcp_types::Request> {
    match crate::grammar::parse(root, args).ok()?.action? {
        biomcp_query::Action::Run { request, .. }
            if request.path().0 == "search" && crate::grammar::first_page(&request) =>
        {
            Some(request)
        }
        _ => None,
    }
}
