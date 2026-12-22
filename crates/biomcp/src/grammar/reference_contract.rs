//! Checks that each generated command page describes itself and shows a runnable usage line.

use clap::Command;
use std::fs;

type Check = Result<(), Box<dyn std::error::Error>>;

fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A command page shows its own description, never the line of a group it shares a word with,
/// as `help search trial` once showed the trial group's "Read trial groups and public documents."
#[test]
fn docs_contract_each_command_describes_itself() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    let groups: Vec<_> = help
        .commands
        .iter()
        .filter(|entry| entry.command.len() == 1)
        .filter_map(|entry| Some((entry.command.first()?.as_str(), entry.description.trim())))
        .collect();
    let mut wrong = Vec::new();
    for entry in help.commands.iter().filter(|entry| entry.command.len() > 1) {
        let description = entry.description.trim();
        if description.is_empty() {
            wrong.push(format!("{}: no description", entry.command.join(" ")));
        } else if let Some((group, _)) = groups.iter().find(|(_, line)| *line == description) {
            wrong.push(format!(
                "{}: describes the {group} group instead of itself",
                entry.command.join(" ")
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// Every usage line on a command page runs through the parser as shown, once each
/// placeholder holds a value: required options and positionals cannot be left out.
#[test]
fn docs_contract_usage_lines_parse() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let saved = crate::saved::grammar();
    let pages = root().join("site/src/content/docs/reference/commands");
    let mut checked = 0;
    let mut wrong = Vec::new();
    for page in fs::read_dir(&pages)? {
        let text = fs::read_to_string(page?.path())?;
        let Some((_, rest)) = text.split_once("## Usage\n\n```text\n") else {
            continue;
        };
        let line = rest.lines().next().unwrap_or_default();
        checked += 1;
        if let Err(error) = usage_parses(&parser, &saved, line) {
            wrong.push(format!("{line}: {error}"));
        }
    }
    assert!(
        checked > 90,
        "only {checked} usage lines found under {pages:?}"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

fn usage_parses(root: &Command, saved: &Command, line: &str) -> Result<(), String> {
    let words: Vec<_> = line.split_whitespace().collect();
    if words.first() != Some(&"biomcp") {
        return Err("does not start with biomcp".into());
    }
    let (start, words) = if words.get(1) == Some(&"saved") {
        (saved, words.get(2..).unwrap_or_default())
    } else {
        (root, words.get(1..).unwrap_or_default())
    };
    let mut node = start;
    let mut args = Vec::new();
    let mut rest = words.iter().peekable();
    while let Some(word) = rest.peek() {
        let Some(child) = node.find_subcommand(word) else {
            break;
        };
        node = child;
        rest.next();
    }
    let value = |node: &Command, id: &str| {
        node.get_arguments()
            .find(|arg| {
                arg.get_id() == id
                    || arg
                        .get_value_names()
                        .is_some_and(|names| names.iter().any(|name| name == id))
            })
            .and_then(|arg| {
                arg.get_possible_values()
                    .first()
                    .map(|value| value.get_name().to_owned())
            })
            .unwrap_or_else(|| "1".into())
    };
    let mut option: Option<&str> = None;
    for word in rest {
        if word.starts_with('[') {
            continue;
        }
        if let Some(flag) = word.strip_prefix("--") {
            option = Some(flag);
            args.push((*word).to_owned());
            continue;
        }
        let Some(placeholder) = word.strip_prefix('<') else {
            // A literal word, such as the source in `help key nci`.
            args.push((*word).to_owned());
            continue;
        };
        let id = placeholder.trim_end_matches("...").trim_end_matches('>');
        if id == "COMMAND" {
            // A group needs one of its commands; each of those has its own page.
            return Ok(());
        }
        let supplied = match option.take() {
            Some(flag) => node
                .get_arguments()
                .find(|arg| arg.get_long() == Some(flag))
                .map(|arg| value(node, arg.get_id().as_str()))
                .unwrap_or_else(|| "1".into()),
            None => value(node, id),
        };
        args.push(supplied);
    }
    node.clone()
        .no_binary_name(true)
        .try_get_matches_from(&args)
        .map(|_| ())
        .map_err(|error| error.kind().to_string())
}

#[test]
fn skills_route_signs_to_diseases() -> Check {
    for path in [
        "skills/SKILL.md",
        "crates/biomcp/src/skill/biomcp-research/SKILL.md",
    ] {
        let skill = fs::read_to_string(root().join(path))?;
        assert!(
            skill.lines().any(|line| {
                line.contains("search phenotype TEXT")
                    && line
                        .contains("search disease --source hpo --phenotype HP:… --phenotype HP:…")
                    && line.contains("all")
                    && line.contains("genes")
            }),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn drug_search_explains_label_limits() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let help = crate::help::reference(&parser)?;
    let drug = help
        .commands
        .iter()
        .find(|entry| entry.command == ["search", "drug"])
        .ok_or("missing search drug")?;
    let arguments = drug
        .arguments
        .iter()
        .map(|arg| format!("{} {}", arg.name, arg.description))
        .collect::<Vec<_>>()
        .join(" ");
    for text in [
        arguments,
        fs::read_to_string(root().join("site/src/content/docs/drugs-and-safety/labels.mdx"))?,
    ] {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for phrase in [
            "whole label",
            "cannot be limited to the boxed warning",
            "--mechanism-of-action",
            "exact wording",
            "Janus kinase",
            "Jakafi",
            "Janus Associated Kinases",
        ] {
            assert!(text.contains(phrase), "missing {phrase}");
        }
    }
    Ok(())
}

/// Each help page for a person at a terminal fits 80 columns, and the program takes each command it says to copy.
#[test]
fn plain_help_pages_fit_and_their_examples_parse() -> Check {
    let parser = super::root().map_err(|_| "command grammar unavailable")?;
    let mut paths = std::collections::BTreeSet::from([vec![], vec!["examples".to_owned()]]);
    for (verb, entity, _) in super::command_paths() {
        paths.insert(vec![entity.into()]);
        let path = vec![verb.to_string(), entity.to_string()];
        for command in crate::help::dispatch(&parser, &path)?.commands {
            for section in command.sections.iter().filter(|_| verb == "get") {
                paths.insert(vec![verb.into(), entity.into(), section.word.clone()]);
            }
        }
        paths.insert(path);
    }
    for command in parser.get_subcommands().filter(|c| !c.is_hide_set()) {
        let name = command.get_name();
        paths.insert(vec![name.into()]);
        for child in command.get_subcommands().filter(|_| name != "help") {
            paths.insert(vec![name.into(), child.get_name().into()]);
        }
    }
    let mut wrong = Vec::new();
    for path in paths {
        let help = crate::help::dispatch(&parser, &path)?;
        let url = crate::help::documentation(&parser, &path);
        let page = crate::help::plain::page(&parser, &path, &help, &url, 80)?;
        let mut examples = 0;
        let mut copy = false;
        for line in page.lines() {
            copy |= matches!(line, "Examples:" | "Commands to copy:");
            match line.strip_prefix("  biomcp ").filter(|_| copy) {
                Some(example) => {
                    examples += 1;
                    let words = shlex::split(example).ok_or("unbalanced quotes")?;
                    let args: Vec<_> = words.iter().map(std::ffi::OsString::from).collect();
                    // The schema command is answered before the parser.
                    let schema = words.first().is_some_and(|word| word == "schema");
                    if !schema && !crate::command::accepts(&parser, &args) {
                        wrong.push(format!("{path:?}: {example} is refused"));
                    }
                }
                // A command to copy stays on one line at any width.
                None if line.chars().count() > 80 => wrong.push(format!("{path:?}: wide: {line}")),
                None => {}
            }
        }
        if examples == 0 || page.contains("Value form") {
            wrong.push(format!("{path:?}: no example or unread notes:\n{page}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}
