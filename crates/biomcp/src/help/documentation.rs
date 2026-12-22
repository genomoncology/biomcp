//! Match the site's command reference slugs and guide routes.
pub(super) const SITE: &str = "https://biomcp.org";
pub(crate) const COMMAND_REFERENCE: &str = "https://biomcp.org/reference/commands/";

pub(crate) fn documentation(root: &crate::grammar::Root, path: &[String]) -> String {
    match path {
        [] => command_reference(""),
        [topic] if topic == "questions" => format!("{SITE}/reference/entities/"),
        [topic] if topic == "examples" => format!("{SITE}/answers/"),
        [topic] if topic == "exit" => format!("{SITE}/reference/error-codes/"),
        [topic] if topic == "sources" => format!("{SITE}/sources/"),
        [topic] if matches!(topic.as_str(), "config" | "network" | "relations") => {
            command_reference(&format!("help-{topic}"))
        }
        [topic, setting]
            if topic == "network" && matches!(setting.as_str(), "proxy" | "ca_bundle") =>
        {
            command_reference(&format!("help-network-{setting}"))
        }
        [topic, ..] if topic == "saved" => command_reference("saved"),
        [verb, entity, ..] if verb == "get" && entity == "clingen" => command_reference("get-gene"),
        [verb, entity, _] if verb == "get" => command_reference(&format!("{verb}-{entity}")),
        [topic] if topic == "grant" => command_reference("search-grant"),
        [entity]
            if crate::grammar::command_paths()
                .iter()
                .any(|(verb, name, _)| matches!(*verb, "get" | "search") && entity == name) =>
        {
            format!("{SITE}/user-guide/{entity}/")
        }
        _ if known(root, path) => command_reference(&path.join("-")),
        _ if root
            .find_subcommand("help")
            .is_some_and(|help| known(help, path)) =>
        {
            command_reference(&format!("help-{}", path.join("-")))
        }
        _ => command_reference("help"),
    }
}

pub(crate) fn key_documentation(source: &str) -> String {
    command_reference(&format!("help-key-{source}"))
}

/// Spell a link relative to the absolute URL returned by plain `biomcp help`.
pub(crate) fn documentation_reference(url: &str) -> String {
    if url == COMMAND_REFERENCE {
        return url.into();
    }
    url.strip_prefix(COMMAND_REFERENCE)
        .or_else(|| url.strip_prefix(SITE))
        .unwrap_or(url)
        .trim_end_matches('/')
        .into()
}

pub(crate) fn credential_documentation_reference(url: &str, suffix: &str) -> String {
    if suffix.is_empty() {
        "key-set".into()
    } else {
        documentation_reference(url)
    }
}

fn known(root: &clap::Command, path: &[String]) -> bool {
    path.iter()
        .try_fold(root, |node, word| node.find_subcommand(word))
        .is_some()
}

fn command_reference(slug: &str) -> String {
    if slug.is_empty() {
        COMMAND_REFERENCE.into()
    } else {
        format!("{COMMAND_REFERENCE}{}/", slug.replace('.', ""))
    }
}

/// Give each command that has recorded examples the examples its published page shows.
pub(super) fn published_examples(
    commands: &mut [biomcp_types::HelpCommand],
    recorded: &std::collections::BTreeMap<String, Vec<Vec<String>>>,
) -> std::io::Result<()> {
    let published: std::collections::BTreeMap<String, Vec<Vec<String>>> = serde_json::from_str(
        include_str!(concat!(env!("OUT_DIR"), "/published-examples.json")),
    )?;
    for command in commands {
        let key = command.command.join(" ");
        if recorded.contains_key(&key) {
            command.examples = published.get(&key).cloned().unwrap_or_default();
        }
    }
    Ok(())
}
