//! Combine schema argument facts, recorded examples and registry source coverage.
use crate::grammar::{SHORT_ENUM_CASE_GUIDANCE, paging::help_line};
use biomcp_types::{HelpArgument, HelpCommand};
use std::collections::BTreeSet;

pub(super) fn approval_document_hint(command: &mut HelpCommand, entity: &str, section: &str) {
    if entity == "drug"
        && section == "approvals"
        && let Some(argument) = command
            .arguments
            .iter_mut()
            .find(|arg| arg.name == "--document-id")
    {
        argument.description.push_str(
            " List IDs and types with --fields=application_docs.id,application_docs.type.",
        );
    }
}

pub(super) fn complete(commands: &mut [HelpCommand]) {
    for command in commands {
        let schema = command
            .command
            .get(..2)
            .and_then(|path| {
                crate::grammar::command_paths()
                    .iter()
                    .find(|(verb, entity, _)| path == [*verb, *entity])
                    .and_then(|(_, _, id)| crate::schema::find(id))
            })
            .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok());
        let sources = match (command.command.get(..2), &schema) {
            (Some([verb, entity]), Some(schema)) => {
                super::coverage::command_sources(verb, entity, schema)
            }
            _ => Default::default(),
        };
        let shape = usage_form(command);
        let selectable = command.arguments.iter().any(|a| a.name == "--source");
        let flags = command
            .arguments
            .iter()
            .filter(|a| a.name.starts_with("--"))
            .map(|a| a.name.clone())
            .collect::<Vec<_>>();
        let own = command.command.join(" ");
        let rule = command.section_rule.clone();
        let disease = command.command == ["get", "disease"];
        let concise = disease || command.command.get(1).is_some_and(|entity| entity == "pgx");
        let trial_document = command.command == ["trial", "document"];
        let mut example_values =
            (concise || trial_document || command.command == ["search", "drug"])
                .then(BTreeSet::new);
        let mut cased = false;
        for argument in &mut command.arguments {
            drop_pointer(&mut argument.description, &own, rule.as_deref());
            cased |= !argument.choices.is_empty() && argument.value_type != "boolean";
            if !argument.name.starts_with("--") {
                // Agents guess `--section`; say the word goes bare in its place.
                if argument.position.is_some() && !trial_document {
                    let flag = if argument.aliases.is_empty()
                        && !flags.contains(&format!("--{}", argument.name))
                    {
                        format!("; not --{}", argument.name)
                    } else {
                        String::new()
                    };
                    argument
                        .description
                        .push_str(&format!("\nForm: {shape}{flag}."));
                }
                continue;
            }
            let sample = example(argument, &command.examples);
            let only = schema
                .as_ref()
                .filter(|_| selectable)
                .map(|schema| only_sources(schema, &argument.name, &sources))
                .unwrap_or_default();
            let sample = example_values.as_mut().map_or(sample.as_str(), |seen| {
                short_example(&sample, &argument.name, &only, seen)
            });
            option_sentence(argument, sample, &only, disease || trial_document);
        }
        let scope = if sources.is_empty() {
            LOCAL_OPTIONS
        } else {
            SOURCE_OPTIONS
        };
        let scope = (!flags.is_empty() && !concise && !trial_document).then_some(scope);
        append_option_guidance(command, cased, concise, scope);
        if let Some(line) = schema
            .as_ref()
            .and_then(|schema| help_line(schema, trial_document))
        {
            command.description.push('\n');
            command.description.push_str(&line);
        }
    }
}
/// Say shared guidance once, on the command.
fn append_option_guidance(
    command: &mut HelpCommand,
    cased: bool,
    concise: bool,
    scope: Option<&str>,
) {
    if cased {
        command.description.push('\n');
        command.description.push_str(if concise {
            SHORT_ENUM_CASE_GUIDANCE
        } else {
            crate::grammar::ENUM_CASE_GUIDANCE
        });
    }
    if let Some(scope) = scope {
        command.description.push('\n');
        command.description.push_str(scope);
    }
}
/// The flag is already beside its example. Keep it when two options share a value and source.
fn short_example<'a>(
    sample: &'a str,
    name: &str,
    sources: &[String],
    seen: &mut BTreeSet<(String, Vec<String>)>,
) -> &'a str {
    sample
        .strip_prefix(name)
        .and_then(|suffix| suffix.strip_prefix([' ', '=']))
        .filter(|&value| seen.insert((value.to_owned(), sources.to_vec())))
        .unwrap_or(sample)
}
/// One sentence per option that names the option, so no option repeats another's.
fn option_sentence(argument: &mut HelpArgument, sample: &str, only: &[String], concise: bool) {
    let form = if argument.value_type == "array" {
        "repeatable values (repeat the flag)"
    } else {
        &argument.value_type
    };
    // The option's own text ends its sentence before the form sentence starts.
    if !argument.description.trim_end().ends_with('.') {
        argument.description.push('.');
    }
    if concise && argument.value_type == "boolean" && sample == argument.name && only.is_empty() {
        argument.description.push_str(" Value form: boolean.");
        return;
    }
    let example = if concise { "try" } else { "example:" };
    if argument.description.contains("Example: ") {
        // The field's own example leads; the form joins its sentence.
        argument.description = argument.description.replacen(
            "Example: ",
            &format!("Value form: {form}; {example} "),
            1,
        );
        if !only.is_empty() {
            argument
                .description
                .push_str(&format!(" Only with --source {}.", or_list(only)));
        }
    } else {
        // The schema's source fact, so a filter names the sources that serve it.
        let scope = if only.is_empty() {
            String::new()
        } else {
            format!("; only with --source {}", or_list(only))
        };
        argument
            .description
            .push_str(&format!(" Value form: {form}; {example} {sample}{scope}."));
    }
}
/// Said once per command page instead of after every option.
pub(super) const SOURCE_OPTIONS: &str = "Options apply to every listed source unless noted.";
pub(super) const LOCAL_OPTIONS: &str =
    "Options are local to the command and independent of source selection.";
pub(super) fn case_guidance(line: &str) -> Option<&'static str> {
    [crate::grammar::ENUM_CASE_GUIDANCE, SHORT_ENUM_CASE_GUIDANCE]
        .into_iter()
        .find(|&guidance| guidance == line)
}
/// A command description without the lines that speak for its options, for pages that omit them.
pub(super) fn without_option_lines(description: &str) -> String {
    description
        .lines()
        .filter(|line| {
            case_guidance(line).is_none()
                && ![SOURCE_OPTIONS, LOCAL_OPTIONS].contains(line)
                && !line.starts_with(crate::grammar::paging::HELP_PREFIX)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
/// A field's compact pointer to help says nothing when its full text follows on this page.
/// A section field's line has no full text after it; when the section rule goes on, it says so.
fn drop_pointer(description: &mut String, own: &str, rule: Option<&str>) {
    let mut lines = description.lines();
    let Some((short, target)) = lines.next().and_then(|first| first.rsplit_once("; help ")) else {
        return;
    };
    let rest = lines.collect::<Vec<_>>();
    let head = if rest
        .first()
        .is_some_and(|next| next.starts_with(short.trim_end_matches('.')))
    {
        None
    } else if target == own {
        let cut = rule
            .and_then(|rule| rule.strip_prefix(short))
            .is_some_and(|tail| !tail.is_empty());
        Some(if cut {
            format!("{short}… (full rule with the sections).")
        } else {
            format!("{}.", short.trim_end_matches('.'))
        })
    } else {
        return;
    };
    *description = head
        .into_iter()
        .chain(rest.into_iter().map(String::from))
        .collect::<Vec<_>>()
        .join("\n");
}
/// The command words, then each positional argument in order, as one call shape.
fn usage_form(command: &HelpCommand) -> String {
    let mut positional = command
        .arguments
        .iter()
        .filter_map(|argument| Some((argument.position?, argument)))
        .collect::<Vec<_>>();
    positional.sort_by_key(|(position, _)| *position);
    // The command field and examples already name the article and protein subcommands.
    let words = match command.command.first().map(String::as_str) {
        Some("article" | "protein") => &[],
        _ => command.command.as_slice(),
    };
    words
        .iter()
        .cloned()
        .chain(positional.into_iter().map(|(_, argument)| {
            let word = argument.name.to_uppercase();
            if argument.value_type == "array" {
                format!("{word}...")
            } else {
                word
            }
        }))
        .collect::<Vec<_>>()
        .join(" ")
}
/// Command sources an option's schema field requires, when it names only some of them.
fn only_sources(schema: &serde_json::Value, name: &str, sources: &BTreeSet<String>) -> Vec<String> {
    let required = crate::mcp::typed::catalog::argument_sources(schema, name)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    // A component that is no selectable source (a vocabulary) leaves the option general.
    if required.is_empty()
        || required.len() >= sources.len()
        || !required.iter().all(|source| sources.contains(source))
    {
        return Vec::new();
    }
    required
}
fn or_list(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}
fn example(argument: &HelpArgument, examples: &[Vec<String>]) -> String {
    if argument.name == "--civic-cursor" {
        return "--civic-cursor <cursor from next>".into();
    }
    for example in examples {
        for (index, word) in example.iter().enumerate() {
            if word == &argument.name {
                let value = example
                    .get(index + 1)
                    .filter(|value| !value.starts_with("--"));
                return value.map_or_else(
                    || word.clone(),
                    |value| {
                        format!(
                            "{word} {}",
                            shlex::try_quote(value)
                                .map_or_else(|_| "<value>".into(), |value| value.into_owned())
                        )
                    },
                );
            }
            if word.starts_with(&format!("{}=", argument.name)) {
                return word.clone();
            }
        }
    }
    if argument.value_type == "boolean" {
        return argument.name.clone();
    }
    let value = argument
        .choices
        .first()
        .cloned()
        .or_else(|| argument.default.clone())
        .or_else(|| {
            (argument.value_type == "integer" || argument.value_type == "number")
                .then(|| argument.minimum.unwrap_or(0).to_string())
        });
    let Some(value) = value else {
        return format!(
            "{} <{}> (syntax; replace the placeholder with your retained value)",
            argument.name,
            argument.name.trim_start_matches("--")
        );
    };
    format!(
        "{} {}",
        argument.name,
        shlex::try_quote(&value).map_or_else(|_| "<value>".into(), |value| value.into_owned())
    )
}
