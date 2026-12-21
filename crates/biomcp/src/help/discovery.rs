//! Build navigation from the same commands and sections used for execution.
use biomcp_types::HelpCommand;
use serde_json::Value;

pub(crate) fn relations(commands: &[HelpCommand]) -> String {
    let entities: std::collections::BTreeSet<_> = commands
        .iter()
        .filter(|c| c.command.first().is_some_and(|v| v == "get"))
        .filter_map(|c| c.command.get(1))
        .cloned()
        .collect();
    let mut links = std::collections::BTreeMap::<String, Vec<String>>::new();
    for command in commands.iter() {
        let Some(name) = command.command.get(1) else {
            continue;
        };
        if command.command.first().is_some_and(|v| v == "get") {
            for section in &command.sections {
                if let Some(entity) = entities
                    .iter()
                    .find(|entity| section.word == **entity || section.word == format!("{entity}s"))
                {
                    links
                        .entry(name.clone())
                        .or_default()
                        .push(format!("{entity} (get section {})", section.word));
                }
            }
        }
        if command.command.first().is_some_and(|v| v == "search") {
            for entity in &entities {
                for argument in command.arguments.iter().filter(|a| {
                    a.name == format!("--{entity}") || a.name == format!("--{entity}-id")
                }) {
                    links
                        .entry(entity.clone())
                        .or_default()
                        .push(format!("{} (search {})", name, argument.name));
                }
            }
        }
    }
    let relations = links
        .into_iter()
        .map(|(entity, mut targets)| {
            targets.sort();
            targets.dedup();
            format!("{entity} -> {}", targets.join(", "))
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Follow source relationships through a named get section or a search filter. \
        These links retrieve source records without deciding their clinical meaning.\n{relations}"
    )
}

pub(super) fn command_description(verb: &str, entity: &str, schema: &Value) -> String {
    let sources = super::coverage::command_sources(verb, entity, schema)
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ");
    if (verb, entity) == ("variant", "population") {
        return format!(
            "{}. Sources: {sources}.",
            biomcp_query::sources::gnomad_variant_scope_label()
        );
    }
    let summary = biomcp_types::COMMANDS
        .iter()
        .find(|row| row.verb == verb && row.entity == entity)
        .map_or("", |row| row.summary.trim());
    let note = if (verb, entity) == ("search", "diagnostic") {
        super::CDX_SHARED_FIELDS
    } else {
        ""
    };
    format!("{summary}{note} Sources: {sources}.")
}

pub(super) fn complete(commands: &mut Vec<HelpCommand>) {
    commands.push(super::topic("relations", relations(commands)));
    complete_examples(commands);
    if let Some(index) = commands.iter().position(|c| c.command.is_empty()) {
        let index = commands.remove(index);
        commands.insert(0, index);
    }
}

fn complete_examples(commands: &mut [HelpCommand]) {
    let examples: Vec<_> = commands
        .iter()
        .filter_map(|command| {
            command
                .examples
                .first()
                .map(|example| (command.command.clone(), example.clone()))
        })
        .collect();
    for command in commands.iter_mut() {
        command.description = plain(&command.description);
        for argument in &mut command.arguments {
            argument.description = plain(&argument.description);
        }
        if let Some(rule) = &mut command.section_rule {
            *rule = plain(rule);
        }
        for section in &mut command.sections {
            section.description = plain(&section.description);
        }
        if command.examples.is_empty() {
            let example = if command.command.is_empty() {
                vec!["help".into()]
            } else if let Some((_, example)) = examples
                .iter()
                .find(|(path, _)| path.starts_with(&command.command))
            {
                example.clone()
            } else if command.command.first().is_some_and(|word| word == "help") {
                command.command.clone()
            } else {
                std::iter::once("help".into())
                    .chain(command.command.iter().cloned())
                    .collect()
            };
            command.examples.push(example);
        }
    }
}

/// The plain words every help surface uses: "source" for native or provider, "exact" for literal.
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::new();
    for token in text.split_inclusive(|c: char| !c.is_alphanumeric() && c != '_') {
        let word = token.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_');
        out.push_str(match word {
            "native" | "provider" => "source",
            "Native" | "Provider" => "Source",
            "literal" => "exact",
            "Literal" => "Exact",
            _ => word,
        });
        out.push_str(&token[word.len()..]);
    }
    undouble(&out)
}

/// Fold a doubled "source source" or "source-source" into its first word, in any letter case.
fn undouble(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = doubled(rest) {
        out.push_str(&rest[..at + "source".len()]);
        rest = &rest[at + "source source".len()..];
    }
    out.push_str(rest);
    out
}

fn doubled(text: &str) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    [lower.find("source source"), lower.find("source-source")]
        .into_iter()
        .flatten()
        .min()
}
