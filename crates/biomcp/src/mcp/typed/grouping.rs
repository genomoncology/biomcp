//! One clinical catalog policy shared by discovery and executable follow-ups.
use super::catalog::front_map::ENTITY_TOOLS;
use serde_json::{Value, json};
use std::{collections::BTreeSet, io};

/// The typed `fields` list, for search, subcommand and section rows alike (1071).
const FIELDS: &str = "Row columns or a.b.";

pub(in crate::mcp) struct Catalog {
    pub(in crate::mcp) tools: Vec<Value>,
    commands: Vec<Value>,
    globals: crate::grammar::Globals,
    read_only: bool,
    excluded: BTreeSet<biomcp_types::Source>,
    /// The entity tool being called; a next call names it when it carries the command.
    pub(super) current: Option<String>,
    /// How this call was read, when it was not sent in its right form.
    pub(super) reading: Option<super::reading::Reading>,
    /// The `saved` call as read, when the search it holds was not sent in its right form.
    pub(super) nested: Option<Value>,
}

impl Catalog {
    pub(in crate::mcp) fn excluded(&self) -> &BTreeSet<biomcp_types::Source> {
        &self.excluded
    }

    /// The call as it was read, for the reply to show.
    pub(in crate::mcp) fn read_as(&self) -> Option<Value> {
        self.nested
            .clone()
            .or_else(|| Some(self.reading.as_ref()?.call(self.current.as_deref()?)))
    }

    pub(super) fn permits(&self, parsed: &mut crate::grammar::Parsed) -> bool {
        parsed.globals.inherit(&self.globals).is_ok()
            && crate::command::mcp_policy::refusal(parsed, self.read_only).is_none()
            && parsed.action.as_ref().is_none_or(|action| match action {
                biomcp_query::Action::Run { request, .. } => matches!(
                    super::catalog::request_allowed(request, &self.excluded),
                    Ok(true)
                ),
                _ => true,
            })
    }

    /// The advertised actions of an entity tool, in the tool map's order.
    pub(super) fn actions(&self, tool: &str) -> Vec<String> {
        let offered = self
            .tools
            .iter()
            .find(|advertised| advertised["name"] == tool)
            .and_then(|advertised| advertised.pointer("/inputSchema/properties"))
            .and_then(Value::as_object);
        ENTITY_TOOLS
            .iter()
            .filter(|(name, ..)| *name == tool)
            .flat_map(|(_, _, placed, ..)| placed.iter())
            .filter(|(action, ..)| offered.is_some_and(|fields| fields.contains_key(*action)))
            .map(|(action, ..)| (*action).into())
            .collect()
    }
}

/// One advertised registry command, before it is placed on its entity tools.
pub(super) struct Command {
    pub(super) path: (&'static str, &'static str, &'static str),
    pub(super) description: String,
    pub(super) input: Value,
    pub(super) read_only: bool,
    pub(super) sources: BTreeSet<String>,
    /// The caller schema the follow-up check reads, keyed by the command name.
    pub(super) canonical: Value,
}

pub(super) fn catalog(
    context: crate::command::Context<'_>,
    read_only: bool,
    outputs: &[&str],
    commands: Vec<Command>,
    excluded: BTreeSet<biomcp_types::Source>,
) -> io::Result<Catalog> {
    let (output_schema, enum_limit) = crate::config::mcp_typed_schema_options(context.settings);
    let include_output = |name: &str| output_schema && outputs.contains(&name);
    let mut tools = ENTITY_TOOLS
        .iter()
        .filter_map(|tool| {
            entity(
                tool,
                &commands,
                include_output(tool.0),
                &excluded,
                enum_limit,
            )
            .transpose()
        })
        .collect::<io::Result<Vec<_>>>()?;
    if crate::command::mcp_policy::saved_tool_enabled(context.globals, read_only) {
        tools.push(super::saved::tool(include_output(super::saved::NAME))?);
    }
    tools.push(super::help::tool(include_output("help"))?);
    // MCP tool schemas default to 2020-12. Omit the repeated default in typed discovery.
    for tool in &mut tools {
        for key in ["inputSchema", "outputSchema"] {
            if let Some(schema) = tool.get_mut(key).and_then(Value::as_object_mut)
                && schema.get("$schema").and_then(Value::as_str)
                    == Some(super::super::protocol::SCHEMA_DIALECT)
            {
                schema.shift_remove("$schema");
            }
        }
    }
    tools.extend(super::super::protocol::tools(context.root, read_only)?);
    Ok(Catalog {
        tools,
        commands: commands
            .into_iter()
            .map(|command| command.canonical)
            .collect(),
        globals: context.globals.clone(),
        read_only,
        excluded,
        current: None,
        reading: None,
        nested: None,
    })
}

pub(super) fn check_budget(settings: &crate::config::Settings, tools: &[Value]) -> io::Result<()> {
    let (tool_limit, byte_limit) = crate::config::mcp_typed_budget(settings);
    let bytes = serde_json::to_vec(tools)?.len();
    if tools.len() > tool_limit || bytes > byte_limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "Typed catalog requires {} tools and {bytes} definition bytes; \
                mcp_typed_tool_limit={tool_limit}, mcp_typed_definition_bytes={byte_limit}. \
                Clinical tools and complete descriptions are retained; configure sufficient budgets.",
                tools.len(),
            ),
        ));
    }
    Ok(())
}

/// An entity tool: `action` picks one command, whose own schema is the object named after it.
fn entity(
    tool: &super::catalog::front_map::EntityTool,
    commands: &[Command],
    output_schema: bool,
    excluded: &BTreeSet<biomcp_types::Source>,
    enum_limit: usize,
) -> io::Result<Option<Value>> {
    let &(name, _, placed, _, _) = tool;
    let actions = placed
        .iter()
        .filter_map(|&(action, command, _)| {
            commands
                .iter()
                .find(|found| super::name(found.path.0, found.path.1) == command)
                .map(|found| (action, found))
        })
        .collect::<Vec<_>>();
    if actions.is_empty() {
        return Ok(None);
    }
    let mut properties = serde_json::Map::new();
    // Keep action names in the description so the server can explain an unknown action.
    let names = actions
        .iter()
        .map(|(action, _)| *action)
        .collect::<Vec<_>>();
    properties.insert(
        "action".into(),
        json!({"type":"string","description":super::description::selector(name, &names)}),
    );
    // Any list action keeps only the named row fields; help lists a search's names.
    let listed = actions
        .iter()
        .any(|(_, command)| command.path.0 == "search");
    for (action, command) in &actions {
        let mut input = command.input.clone();
        super::arguments::advertise_action(&mut input, command.path, enum_limit);
        super::arguments::advertise_candidate_paging(&mut input);
        let (verb, entity, _) = command.path;
        let primary = super::catalog::front_map::placement(&super::name(verb, entity));
        let secondary = primary != Some((name, *action));
        super::description::compact_arguments(&mut input, secondary);
        if let Some(fields) = input.as_object_mut() {
            fields.shift_remove("$schema");
            let description = action_description(action, command, secondary);
            fields.insert("description".into(), json!(description));
        }
        // Callers also put the list inside the action object, with every other option. The
        // empty schema lets a client that checks arguments send it; the documented, typed
        // list stays beside `action`, and the server checks the value either way (1435).
        if listed && let Some(options) = input.get_mut("properties").and_then(Value::as_object_mut)
        {
            options.insert("fields".into(), json!({}));
        }
        properties.insert((*action).into(), input);
    }
    if listed {
        properties.insert(
            "fields".into(),
            json!({"type":["array","null"],"items":{"type":"string"},"description":FIELDS}),
        );
    }
    let description = entity_description(tool, &actions, &names, excluded);
    let mut tool = json!({"name":name,
        "description":description,
        "inputSchema":{"$schema":super::super::protocol::SCHEMA_DIALECT,"type":"object",
            "properties":properties,"required":["action"],"additionalProperties":false},
        "annotations":{"readOnlyHint":actions.iter().all(|(_, command)| command.read_only),
            "destructiveHint":false,"openWorldHint":true}});
    if output_schema && let Some(fields) = tool.as_object_mut() {
        let paths = actions
            .iter()
            .map(|(_, command)| command.path)
            .collect::<Vec<_>>();
        fields.insert(
            "outputSchema".into(),
            super::super::output_shape::for_commands(&paths)?,
        );
    }
    let title = super::super::protocol::display_name(name);
    Ok(Some(super::super::protocol::named_tool(&title, tool)))
}

fn action_description(action: &str, command: &Command, secondary: bool) -> String {
    if !secondary {
        return super::description::action(action, &command.description);
    }
    let (verb, entity, _) = command.path;
    if action == "pgx_get" && command.sources.contains("cpic") {
        format!("{} {}", command.description, super::recovery::pair_hint())
    } else {
        format!("{} Help: {verb} {entity}.", command.description)
    }
}

fn entity_description(
    tool: &super::catalog::front_map::EntityTool,
    actions: &[(&str, &Command)],
    names: &[&str],
    excluded: &BTreeSet<biomcp_types::Source>,
) -> String {
    let sources = actions
        .iter()
        .flat_map(|(_, command)| command.sources.iter().cloned())
        .collect::<BTreeSet<_>>();
    let action_sources = |word| {
        actions
            .iter()
            .find(|(action, _)| *action == word)
            .map(|(_, command)| &command.sources)
    };
    let source_scope = if matches!(tool.0, "drug" | "disease" | "phenotype") {
        action_sources("search").zip(action_sources("get"))
    } else {
        None
    };
    super::description::tool(tool, &sources, source_scope, names, excluded)
}

/// Write a canonical `{name: command, arguments}` call in its advertised entity form.
pub(super) fn call(canonical: Value, catalog: &Catalog) -> Option<Value> {
    let tools = &catalog.tools;
    let name = canonical.get("name")?.as_str()?;
    let command = catalog.commands.iter().find(|tool| tool["name"] == name);
    if command
        .is_some_and(|tool| !super::followups::allowed(&canonical, std::slice::from_ref(tool)))
    {
        return None;
    }
    if tools.iter().any(|tool| tool["name"] == name) {
        return super::followups::allowed(&canonical, tools).then_some(canonical);
    }
    command?;
    let arguments = canonical.get("arguments")?;
    let arguments = &advertised(name, arguments);
    let mut placements = ENTITY_TOOLS
        .iter()
        .flat_map(|(tool, _, actions, _, _)| {
            actions
                .iter()
                .filter(|(_, placed, _)| *placed == name)
                .map(move |(action, _, _)| (*tool, *action))
        })
        .collect::<Vec<_>>();
    // Prefer the tool already in use, so a disease reply's GWAS step stays on disease.
    placements.sort_by_key(|(tool, _)| catalog.current.as_deref() != Some(*tool));
    placements.into_iter().find_map(|(tool, action)| {
        let call = json!({"name":tool,"arguments":{"action":action,action:arguments}});
        super::followups::allowed(&call, tools).then_some(call)
    })
}

/// A registry command's arguments under their advertised names.
pub(super) fn advertised(command: &str, arguments: &Value) -> Value {
    let Some((verb, schema)) = crate::grammar::command_paths()
        .into_iter()
        .find(|(verb, entity, _)| super::name(verb, entity) == command)
        .and_then(|(verb, _, id)| Some((verb, super::schema(id).ok()?)))
    else {
        return arguments.clone();
    };
    let mut arguments =
        super::forms::advertised_arguments(arguments, &super::forms::forms(verb, &schema));
    if crate::grammar::paging::both(&schema)
        && let Some(fields) = arguments.as_object_mut()
    {
        for (candidate, list) in crate::grammar::paging::CANDIDATES {
            if let Some(value) = fields.remove(list) {
                fields.insert(candidate.into(), value);
            }
        }
    }
    arguments
}
