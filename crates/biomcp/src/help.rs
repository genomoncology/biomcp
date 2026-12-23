//! Schema-fed command help shared with MCP discovery.

mod argument_details;
#[path = "../coverage.rs"]
pub(crate) mod coverage;
mod discovery;
mod documentation;
pub(crate) use documentation::{
    COMMAND_REFERENCE, credential_documentation_reference, documentation, documentation_reference,
    key_documentation,
};
pub(crate) mod guide;
pub(crate) use discovery::{plain, relations};
pub(crate) const FRONT_MAP: &str = include_str!(concat!(env!("OUT_DIR"), "/front-map.txt"));
mod schema_fields;
pub(crate) mod source_routes;
use schema_fields::{resolve, value_type};
pub(crate) mod plain;
mod public_grammar;
mod source_settings;

use biomcp_types::{Help, HelpArgument, HelpCommand, HelpWord};
use serde_json::Value;
use std::{collections::BTreeMap, io};

pub(crate) fn dispatch(root: &crate::grammar::Root, path: &[String]) -> io::Result<Help> {
    if path == ["get", "clingen"] {
        let mut help = dispatch(root, &["get".into(), "gene".into()])?;
        if let Some(command) = help.commands.first_mut() {
            command
                .description
                .insert_str(0, "ClinGen: get gene ID clingen. ");
            if let Some(example) = command.examples.first_mut() {
                example.push("clingen".into());
            }
        }
        return Ok(help);
    }
    if let [verb, entity, section] = path
        && verb == "get"
        && let Some(help) = section_help(root, entity, section)?
    {
        return Ok(help);
    }
    if path == ["questions"] {
        return Ok(guide::questions());
    }
    if path == ["examples"] {
        return guide::examples(root);
    }
    if let [topic] = path
        && matches!(topic.as_str(), "sources" | "config")
    {
        return Ok(source_settings::help(topic));
    }
    if path == ["network"] {
        let mut help = network("ca_bundle");
        help.commands.extend(network("proxy").commands);
        return Ok(help);
    }
    if let [category, setting] = path
        && category == "network"
    {
        return Ok(network(setting));
    }
    let mut commands: Vec<_> = commands(root)?
        .into_iter()
        .filter(|c| {
            path.is_empty()
                || (path == ["help"] && c.command.is_empty())
                || c.command.starts_with(path)
                || (path.len() == 1
                    && path.first().is_some_and(|word| word == "skill")
                    && c.command.first() == path.first())
                || (path.len() == 1 && c.command.get(1) == path.first())
                || (path.len() == 1
                    && path.first().is_some_and(|word| word == "author")
                    && c.command.first() == path.first())
        })
        .collect();
    let entity = path.len() == 1
        && crate::grammar::command_paths()
            .iter()
            .any(|(_, entity, _)| path.first().is_some_and(|word| word.as_str() == *entity));
    if entity {
        commands.iter_mut().for_each(without_options);
        compact(&mut commands);
        if let Some(entity) = path.first()
            && let Some(page) = guide::tool_page(root, entity)?
        {
            commands.insert(0, page);
        }
    } else if !public_grammar::overview(root, &mut commands, path)? {
        compact(&mut commands);
    }
    if path != ["get", "cell-line"] {
        fields_line(&mut commands, path);
    }
    if path.is_empty() {
        let mut map = topic("map", FRONT_MAP.into());
        map.command.clear();
        commands.insert(0, map);
    }
    Ok(Help::new(commands))
}
/// An entity page lists commands without their options, sections or option-wide lines.
fn without_options(command: &mut HelpCommand) {
    command.description = argument_details::without_option_lines(&command.description);
    command.arguments.clear();
    command.sections.clear();
    command.section_rule = None;
}
/// Help on one section: its get command with that section, the options its sources take,
/// and the examples that read it.
fn section_help(
    root: &crate::grammar::Root,
    entity: &str,
    section: &str,
) -> io::Result<Option<Help>> {
    let path = ["get".to_owned(), entity.to_owned()];
    let Some(mut command) = commands(root)?.into_iter().find(|c| c.command == path) else {
        return Ok(None);
    };
    if !command.sections.iter().any(|word| word.word == section) {
        return Ok(None);
    }
    command.sections.retain(|word| word.word == section);
    let schema: Value = match crate::grammar::command_paths()
        .iter()
        .find(|(verb, name, _)| *verb == "get" && *name == entity)
        .and_then(|(_, _, id)| crate::schema::find(id))
    {
        Some(text) => serde_json::from_str(text)?,
        None => return Ok(None),
    };
    let candidates = coverage::command_sources("get", entity, &schema)
        .iter()
        .filter_map(|name| name.parse::<biomcp_types::Source>().ok())
        .collect::<Vec<_>>();
    let sources = biomcp_types::command_section_sources("get", entity, section, &candidates)
        .unwrap_or_default();
    let names = sources.iter().map(ToString::to_string).collect::<Vec<_>>();
    // The markets section is its own request, which takes a name and at most a source.
    let alone = entity == "drug" && section == "markets";
    if alone {
        markets_arguments(&mut command.arguments);
    }
    if entity == "drug" && section == "label-history" {
        command
            .arguments
            .retain(|argument| argument.name != "--section-limit");
    }
    if !sources.is_empty() {
        command.arguments.retain(|argument| {
            let only = only_sources(&argument.description);
            let sections = only_sections(&argument.description);
            (only.is_empty() || only.iter().any(|source| sources.contains(source)))
                && (sections.is_empty() || sections.contains(&section))
        });
        for argument in &mut command.arguments {
            if matches!(argument.name.as_str(), "--source" | "--sources") {
                argument.choices.retain(|choice| names.contains(choice));
            }
        }
        // The section's own sources replace the command-wide source line; the case line stays.
        let cased = command
            .description
            .lines()
            .find_map(argument_details::case_guidance);
        command.description = format!("get {entity} {section}. Sources: {}.", names.join(", "));
        if let Some(guidance) = cased {
            command.description.push('\n');
            command.description.push_str(guidance);
        }
        // An example that names neither the section nor its sources reads something else.
        command.examples.retain(|example| {
            example
                .iter()
                .any(|word| word == section || (!alone && names.contains(word)))
        });
    }
    argument_details::approval_document_hint(&mut command, entity, section);
    // Stable: the first recorded example that reads this section leads.
    command
        .examples
        .sort_by_key(|example| !example.iter().any(|word| word == section));
    let mut commands = vec![command];
    compact(&mut commands);
    if entity == "cell-line" {
        fields_line(&mut commands, &path);
    }
    Ok(Some(Help::new(commands)))
}

/// The markets request's own arguments: a name and at most a source, which infers nothing and
/// without a value reads every market (1081).
fn markets_arguments(arguments: &mut Vec<HelpArgument>) {
    arguments.retain(|argument| {
        let field = argument.name.trim_start_matches("--").replace('-', "_");
        crate::grammar::rewrite::MARKETS_FIELDS.contains(&field.as_str())
    });
    if let Some(input) = arguments
        .iter_mut()
        .find(|argument| argument.name == "input")
    {
        input.description = "Complete brand or generic name. Use get drug INPUT markets.".into();
    }
    for argument in arguments.iter_mut().filter(|a| a.name == "--source") {
        let form = argument
            .description
            .find("Value form")
            .unwrap_or(argument.description.len());
        argument.description = format!(
            "One market's source, to read only that market; omit it to read every market. {}",
            &argument.description[form..]
        );
    }
}

/// Sources an option names after "Only with --source", from the schema or the source fact.
fn only_sources(description: &str) -> Vec<biomcp_types::Source> {
    description
        .replace("Only with --source ", "only with --source ")
        .split("only with --source ")
        .skip(1)
        .filter_map(|rest| rest.split(['.', ';']).next())
        .flat_map(|list| list.split([',', ' ']))
        .filter_map(|word| word.parse().ok())
        .collect()
}
/// Sections an option names after "Only with section", such as the variant CIViC options.
fn only_sections(description: &str) -> Vec<&str> {
    description
        .split("Only with section ")
        .skip(1)
        .filter_map(|rest| rest.split(['.', ';']).next())
        .flat_map(|list| list.split([',', ' ']))
        .filter(|word| !word.is_empty() && *word != "or")
        .collect()
}
/// Search help names the row fields a caller may choose; a get with section rows says how.
fn fields_line(commands: &mut [HelpCommand], path: &[String]) {
    if let [verb, entity] = path
        && let Some(command) = commands.iter_mut().find(|command| command.command == path)
        && let Some(line) = crate::fields::help_line(
            verb,
            entity,
            &command
                .sections
                .iter()
                .map(|section| section.word.clone())
                .collect::<Vec<_>>(),
        )
    {
        command.description.push('\n');
        command.description.push_str(&line);
    }
}
// Large catalogs remain available through the command's complete query schema.
const INLINE_CHOICE_LIMIT: usize = 24;
pub(crate) fn compact(commands: &mut [HelpCommand]) {
    for command in commands {
        command.reply_schemas.clear();
        command.examples.truncate(1);
        for argument in &mut command.arguments {
            if !matches!(
                argument.name.as_str(),
                "--source" | "--sources" | "section" | "--section"
            ) && argument.choices.len() > INLINE_CHOICE_LIMIT
                && let Some((_, _, schema)) = crate::grammar::command_paths()
                    .iter()
                    .find(|(verb, entity, _)| command.command == [*verb, *entity])
            {
                // Names the option, so two large lists on one page say different sentences.
                argument.description.push_str(&format!(
                    " {} allowed values for {}; full list: biomcp schema {schema}.",
                    argument.choices.len(),
                    argument.name
                ));
                argument.choices.clear();
            }
        }
    }
}

#[cfg(test)]
pub(crate) fn source_prose(text: &str) -> String {
    discovery::plain(text)
}

#[cfg(test)]
pub(crate) fn reference(root: &crate::grammar::Root) -> io::Result<Help> {
    let mut commands = commands(root)?;
    public_grammar::canonical(root, &mut commands)?;
    Ok(Help::new(commands))
}
/// Every example command the cases record, by command words.
fn recorded_examples() -> io::Result<BTreeMap<String, Vec<Vec<String>>>> {
    Ok(serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/examples.json"
    )))?)
}
pub(crate) fn commands(root: &crate::grammar::Root) -> io::Result<Vec<HelpCommand>> {
    let examples = recorded_examples()?;
    let mut commands = Vec::new();
    for &(verb, entity, id) in crate::grammar::command_paths().iter() {
        let schema: Value = serde_json::from_str(
            crate::schema::find(id).ok_or_else(|| io::Error::other("missing query schema"))?,
        )?;
        let properties = field(&schema, "properties")
            .as_object()
            .ok_or_else(|| io::Error::other("missing properties"))?;
        let mut arguments = properties
            .iter()
            .flat_map(|(name, node)| arguments(name, node, &schema))
            .collect::<Vec<_>>();
        if let Some(help) = crate::grammar::batch_id_help(verb, entity)
            && let Some(input) = arguments
                .iter_mut()
                .find(|argument| argument.name == "input")
        {
            input.description = help.into();
        }
        if (verb, entity) == ("get", "gene") {
            arguments.sort_by_key(|argument| argument.position.is_none());
        }
        let mut sections = section_words(&schema);
        if (verb, entity) == ("get", "variant")
            && let Some(population) = sections.iter_mut().find(|word| word.word == "population")
        {
            population.description = biomcp_query::sources::gnomad_variant_scope_help();
        }
        commands.push(HelpCommand {
            reply_schemas: crate::schema::replies(id, verb, entity),
            command: vec![verb.into(), entity.into()],
            description: discovery::command_description(verb, entity, &schema),
            arguments,
            section_rule: (!sections.is_empty()).then(|| {
                let section = field(field(&schema, "properties"), "section");
                text(
                    section,
                    if section.get("x-section-rule").is_some() {
                        "x-section-rule"
                    } else {
                        "description"
                    },
                )
            }),
            sections,
            examples: examples
                .get(&format!("{verb} {entity}"))
                .cloned()
                .unwrap_or_default(),
        });
    }
    commands.extend_from_slice(root.housekeeping());
    extra_commands(&mut commands, &examples);
    commands.extend(network("ca_bundle").commands);
    commands.extend(network("proxy").commands);
    commands.push(topic("exit", crate::exit::reference()));

    public_grammar::augment(root, &mut commands)?;
    argument_details::complete(&mut commands);
    documentation::published_examples(&mut commands, &examples)?;
    discovery::complete(&mut commands);
    for command in &mut commands {
        if command.reply_schemas.is_empty() {
            command.reply_schemas = crate::schema::local_replies(&command.command);
        }
    }
    Ok(commands)
}
/// FDA spells the two companion tables' headers differently, so readers need the shared names (0959).
/// The typed `diagnostic` tool ends its own description with the same sentence (0962, mcp/typed/description.rs).
pub(crate) const CDX_SHARED_FIELDS: &str = " FDA CDx rows of both tables start with row_date, diagnostic, indication, device and drug; \
    individual-table rows add biomarker and biomarker_details.";

fn extra_commands(commands: &mut Vec<HelpCommand>, examples: &BTreeMap<String, Vec<Vec<String>>>) {
    for (command, description) in [
        (
            vec!["store", "clean"],
            "Remove expired replies, pools and snapshots and older incompatible cache files. Return removal \
                counts in one bounded reply. Fresh state and bundles remain.",
        ),
        (
            vec!["health"],
            "Report publisher terms and bounded source reachability; at most one page for each implemented source.",
        ),
        (
            vec!["sync", "[hgnc|clingen|gencc]"],
            "Synchronize a local source bundle. Most finish in seconds; ddinter takes about a minute \
                and gtr (252 MB) one to five minutes, depending on the connection. Set \
                sync_timeout_seconds in config.json to change the time limit (default 600).",
        ),
        (
            vec!["help", "[COMMAND...]"],
            "Print generated command help.",
        ),
        (vec!["key", "list"], crate::keys::LIST_HELP),
        (vec!["key", "check", "<source>"], crate::key_check::HELP),
        (
            vec!["key", "set", "<source>", "[--replace]"],
            "Register one credential from a no-echo prompt or one standard-input line. Use --config PATH to choose the configuration file.",
        ),
        (
            vec!["key", "remove", "<source>"],
            "Remove a stored credential while preserving other settings.",
        ),
        (
            vec!["serve"],
            "Serve MCP over stdio or --http [ADDR]. Non-loopback binds require --allow-host HOST or \
                http.allowed_hosts; neither authenticates callers. HTTP refuses sync, store clean and --fresh. \
                Stdio saves refuse --replace. --hosted requires --http and refuses file saves, health details, sync, store clean, \
                --fresh and key commands with a usage.mcp_unavailable error. \
                MCP revisions: 2026-07-28, 2025-11-25, 2025-06-18, 2025-03-26, 2024-11-05 (stdio only). \
                --rate-share scales only keyed hosted source rates. Hosted HTTP calls have bounded work and one whole-call deadline. \
                Send MCP-Protocol-Version on HTTP requests. Without it, initialize uses its requested legacy revision; \
                other requests default to 2025-03-26. Unsupported headers return HTTP 400.",
        ),
    ] {
        commands.push(HelpCommand {
            reply_schemas: Vec::new(),
            command: command.into_iter().map(String::from).collect(),
            description: description.into(),
            arguments: Vec::new(),
            sections: Vec::new(),
            section_rule: None,
            examples: Vec::new(),
        });
    }
    bundle_commands(commands, examples);
    commands.extend(
        biomcp_query::sources::keys()
            .iter()
            .map(|name| HelpCommand {
                reply_schemas: Vec::new(),
                command: vec![
                    "help".into(),
                    "key".into(),
                    biomcp_query::sources::key_name(*name).into(),
                ],
                description: "Show credential registration and environment fallback names.".into(),
                arguments: Vec::new(),
                sections: Vec::new(),
                section_rule: None,
                examples: Vec::new(),
            }),
    );
}
fn bundle_commands(commands: &mut Vec<HelpCommand>, examples: &BTreeMap<String, Vec<Vec<String>>>) {
    for declaration in biomcp_query::sources::bundles() {
        let bundle = declaration.name();
        commands.push(HelpCommand {
            reply_schemas: Vec::new(),
            command: vec!["sync".into(), bundle.into()],
            description: declaration.help().into(),
            arguments: Vec::new(),
            sections: Vec::new(),
            section_rule: None,
            examples: examples
                .get(&format!("sync {bundle}"))
                .cloned()
                .unwrap_or_default(),
        });
    }
}
fn arguments(name: &str, node: &Value, root: &Value) -> Vec<HelpArgument> {
    if let Some(flags) = node.get("x-cli-flags").and_then(Value::as_object) {
        let first = flags.keys().next().cloned().unwrap_or_default();
        return flags
            .iter()
            .map(|(flag, setting)| {
                let mut value = argument(flag, node, root);
                value.value_type = "boolean".into();
                value.choices.clear();
                // Flags that set one field share its text; the first flag carries it.
                if *flag != first {
                    value.description = match setting.as_str() {
                        Some(setting) => format!("Same field as --{first}; sets it to {setting}."),
                        None => format!("Same field as --{first}."),
                    };
                }
                value
            })
            .collect();
    }
    vec![argument(name, node, root)]
}
fn argument(name: &str, node: &Value, root: &Value) -> HelpArgument {
    let position = field(node, "x-positional").as_u64();
    let resolved = resolve(node, root);
    let choices = if text(resolved, "type") == "array" {
        resolve(field(resolved, "items"), root)
    } else {
        resolved
    };
    HelpArgument {
        name: if position.is_some() {
            name.into()
        } else {
            format!("--{}", name.replace('_', "-"))
        },
        aliases: Vec::new(),
        default: node.get("default").map(|v| {
            v.as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| v.to_string())
        }),
        description: text(node, "description"),
        value_type: value_type(resolved),
        required: field(root, "required")
            .as_array()
            .is_some_and(|v| v.iter().any(|v| v == name)),
        position,
        minimum: field(node, "minimum")
            .as_u64()
            .or(field(node, "minItems").as_u64()),
        maximum: field(node, "maximum")
            .as_u64()
            .or(field(node, "maxItems").as_u64()),
        choices: field(choices, "enum")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
    }
}
fn text(node: &Value, key: &str) -> String {
    node[key].as_str().unwrap_or_default().into()
}
fn field<'a>(node: &'a Value, key: &str) -> &'a Value {
    node.get(key).unwrap_or(&Value::Null)
}

fn section_words(schema: &Value) -> Vec<HelpWord> {
    let property = field(field(schema, "properties"), "section");
    let section = property
        .get("anyOf")
        .and_then(Value::as_array)
        .and_then(|variants| variants.iter().find(|v| v.get("$ref").is_some()))
        .or_else(|| property.get("items"))
        .unwrap_or(property);
    let section = resolve(section, schema);
    field(section, "enum")
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, v)| {
            Some(HelpWord {
                word: v.as_str()?.into(),
                description: field(section, "x-enum-descriptions")
                    .get(i)
                    .unwrap_or(&Value::Null)
                    .as_str()?
                    .trim()
                    .into(),
            })
        })
        .collect::<Vec<_>>()
}

fn network(setting: &str) -> Help {
    let description = match setting {
        "ca_bundle" => {
            "Set ca_bundle in config.json to a PEM certificate file. These roots add to platform trust for every source. \
        Keep certificate verification enabled."
        }
        _ => {
            "Set proxy in config.json to an HTTP or HTTPS proxy URL. Otherwise https_proxy/HTTPS_PROXY and http_proxy/HTTP_PROXY \
                select routes for their schemes; lower case wins when both names are set. no_proxy/NO_PROXY bypasses \
                exact hosts/IPs, CIDR ranges, .domain, *.domain, optional \
                ports, or *. Bare IPv6 is accepted. Unsupported entries are skipped and health reports configuration notices. \
                Malformed ports and credentials refuse with the variable name. An explicit proxy overrides proxy environment settings. \
                Publisher PDF downloads are refused when a proxy applies."
        }
    };
    Help::new(vec![HelpCommand {
        reply_schemas: crate::schema::local_replies(&["help".into()]),
        command: vec!["help".into(), "network".into(), setting.into()],
        description: description.into(),
        arguments: Vec::new(),
        sections: Vec::new(),
        section_rule: None,
        examples: Vec::new(),
    }])
}

fn topic(name: &str, description: String) -> HelpCommand {
    HelpCommand {
        command: vec!["help".into(), name.into()],
        description,
        reply_schemas: crate::schema::local_replies(&["help".into()]),
        arguments: Vec::new(),
        sections: Vec::new(),
        section_rule: None,
        examples: Vec::new(),
    }
}
