//! Help pages for a person at a terminal, laid out from the reply that JSON help prints.
use biomcp_types::{Help, HelpArgument, HelpCommand, HelpWord};
use std::{collections::BTreeMap, io};

mod layout;
use layout::{Page, brief, option, sentence, shell};

/// What a reader looks for, and the entities that answer it.
const GROUPS: [(&str, &[&str]); 4] = [
    (
        "Genes and variants",
        &["gene", "variant", "protein", "pathway", "gwas"],
    ),
    (
        "Treatment",
        &["drug", "trial", "pgx", "diagnostic", "adverse-event"],
    ),
    ("Disease", &["disease", "phenotype", "biomarker"]),
    (
        "Research",
        &[
            "article",
            "author",
            "study",
            "grant",
            "organization",
            "cell-line",
        ],
    ),
];
const EXAMPLES: [&[&str]; 4] = [
    &["get", "gene", "BRAF"],
    &[
        "search",
        "trial",
        "--condition",
        "melanoma",
        "--status",
        "recruiting",
    ],
    &[
        "get",
        "drug",
        "warfarin",
        "label",
        "--label-section",
        "boxed_warning",
    ],
    &["search", "article", "KRAS G12C resistance"],
];
/// For get author, which has no recorded example: the ORCID site's sample author and an invented ID.
const UNRECORDED: [&[&str]; 2] = [
    &["get", "author", "orcid:0000-0002-1825-0097"],
    &["get", "author", "semantic-scholar:123"],
];
/// How many of a command's options its page shows.
const COMMON: usize = 10;
/// The page for `path`, wrapped to `width` columns. `url` is the page that JSON help links.
pub(crate) fn page(
    root: &crate::grammar::Root,
    path: &[String],
    help: &Help,
    url: &str,
    width: usize,
) -> io::Result<String> {
    let mut page = Page::new(width);
    if path.is_empty() {
        page.first(&help.commands)?;
        return Ok(page.out);
    }
    if path == ["examples"] {
        page.worked(root)?;
        return Ok(page.out);
    }
    let topics = path.first().is_some_and(|word| word == "help");
    let listed: Vec<_> = help
        .commands
        .iter()
        .filter(|entry| match entry.command.as_slice() {
            // The first page and the entity pages lead to every command, so list only topics.
            [help, word] if topics && help == "help" => path.len() > 1 || !names(root, word),
            [help, ..] => topics || help != "help",
            [] => false,
        })
        .collect();
    let recorded = super::recorded_examples()?;
    match listed.as_slice() {
        [] => page.topic(&help.commands),
        [only] if topics => page.topic(std::slice::from_ref(*only)),
        // A word that names one command, such as grant, shows that command's page.
        [only] if path.len() == 1 && only.command != path => {
            let full = super::dispatch(root, &only.command)?;
            if let Some(command) = full.commands.first() {
                page.command(root, command, &only.command, &recorded, url)?;
            }
        }
        [only] => page.command(root, only, path, &recorded, url)?,
        several => page.overview(root, path, &help.commands, several, &recorded, url)?,
    }
    Ok(page.out)
}

/// The page for `help key SOURCE`: the ways to supply one key.
pub(crate) fn key(help: &biomcp_types::KeyHelp, url: &str, width: usize) -> String {
    let mut page = Page::new(width);
    page.wrap(&format!("Add your own key for {}.", help.source), "", "");
    page.blank();
    if let Some(command) = &help.guidance {
        page.line(&format!("Usage:  {}", command.as_str()));
        page.blank();
    }
    page.wrap(
        &format!(
            "Or set {} in the environment, or {} in config.json.",
            help.environment.as_str(),
            help.config.as_str()
        ),
        "",
        "",
    );
    page.blank();
    page.line(&format!("More:   {url}"));
    page.out
}

impl Page {
    fn first(&mut self, commands: &[HelpCommand]) -> io::Result<()> {
        self.wrap("BioMCP finds biomedical records in public sources.", "", "");
        self.blank();
        self.line("Usage:  biomcp search ENTITY [words] [options]");
        self.line("        biomcp get ENTITY ID [section] [options]");
        self.blank();
        for (label, entities) in GROUPS {
            self.row("", label, &entities.join(", "), 22);
        }
        self.blank();
        self.line("Examples:");
        for example in EXAMPLES {
            self.line(&format!("  {}", shell(example)?));
        }
        self.blank();
        self.row(
            "More:   ",
            "biomcp help ENTITY",
            "what you can ask about one entity",
            31,
        );
        self.row(
            "        ",
            "biomcp help examples",
            "more commands to copy",
            31,
        );
        self.line(&format!("        {}", super::documentation::SITE));
        self.blank();
        // Everything the groups leave out: setup, saved work, serving and the entity words' own verbs.
        let others = commands
            .iter()
            .filter_map(|entry| entry.command.first())
            .map(String::as_str)
            .filter(|word| !matches!(*word, "search" | "get" | "help"))
            .filter(|word| !GROUPS.iter().any(|(_, entities)| entities.contains(word)))
            .collect::<Vec<_>>()
            .join(", ");
        self.wrap(&format!("Other commands: {others}."), "", "  ");
        Ok(())
    }

    fn command(
        &mut self,
        root: &crate::grammar::Root,
        command: &HelpCommand,
        path: &[String],
        recorded: &BTreeMap<String, Vec<Vec<String>>>,
        url: &str,
    ) -> io::Result<()> {
        let name = command.command.join(" ");
        let section = path
            .get(command.command.len()..)
            .and_then(<[String]>::first)
            .and_then(|word| {
                command
                    .sections
                    .iter()
                    .find(|section| section.word == *word)
            });
        self.wrap(
            sentence(section.map_or(&command.description, |section| &section.description)),
            "",
            "",
        );
        self.blank();
        let mut places: Vec<_> = command
            .arguments
            .iter()
            .filter(|argument| !argument.name.starts_with("--") && argument.name != "section")
            .collect();
        places.sort_by_key(|argument| argument.position);
        let mut options: Vec<_> = command
            .arguments
            .iter()
            .filter(|argument| argument.name.starts_with("--") && argument.name != "--section")
            .collect();
        let usage = usage(command, &places, &options, section);
        self.wrap(&usage, "Usage:  ", "          ");
        let known = recorded.get(&name).map(Vec::as_slice).unwrap_or_default();
        options.sort_by_key(|argument| {
            let uses = uses(command, known, &argument.name);
            (!argument.required, std::cmp::Reverse(uses))
        });
        let total = options.len();
        options.truncate(COMMON);
        let rows: Vec<_> = places
            .iter()
            .map(|argument| (argument.name.to_uppercase(), *argument))
            .chain(options.iter().map(|argument| (option(argument), *argument)))
            .map(|(left, argument)| (left, argument.description.as_str()))
            .collect();
        if !rows.is_empty() {
            self.blank();
            self.line(if options.len() < total {
                "Common options:"
            } else {
                "Options:"
            });
            self.rows(&rows, brief);
        }
        if section.is_none() && !command.sections.is_empty() {
            self.blank();
            let words: Vec<_> = command.sections.iter().map(|s| s.word.as_str()).collect();
            self.wrap(&words.join(", "), "Sections:  ", "           ");
        }
        let examples = examples(root, command, known, section);
        self.examples(root, &examples, command, &options)?;
        self.blank();
        self.more(path, "every option and value", url);
        Ok(())
    }

    fn overview(
        &mut self,
        root: &crate::grammar::Root,
        path: &[String],
        all: &[HelpCommand],
        listed: &[&HelpCommand],
        recorded: &BTreeMap<String, Vec<Vec<String>>>,
        url: &str,
    ) -> io::Result<()> {
        let own = all.iter().find(|entry| entry.command == path);
        // An entity's guide opens with "gene (search gene, get gene): " before its sentence.
        let guide = all
            .first()
            .filter(|entry| entry.command.first().is_some_and(|word| word == "help"))
            .and_then(|entry| entry.description.split_once("): "))
            .map(|(_, text)| text);
        let children: Vec<_> = listed
            .iter()
            .filter(|entry| entry.command != path)
            .collect();
        let text = guide
            .or(own.map(|entry| entry.description.as_str()))
            .or(children.first().map(|entry| entry.description.as_str()))
            .unwrap_or_default();
        self.wrap(sentence(text), "", "");
        self.blank();
        self.line("Commands:");
        let rows: Vec<_> = children
            .iter()
            .map(|entry| {
                let name = format!("biomcp {}", entry.command.join(" "));
                (name, entry.description.as_str())
            })
            .collect();
        self.rows(&rows, |text| sentence(text).to_owned());
        if let Some(own) = own.filter(|entry| !entry.arguments.is_empty()) {
            let rows: Vec<_> = own
                .arguments
                .iter()
                .filter(|argument| argument.name.starts_with("--"))
                .map(|argument| (option(argument), argument.description.as_str()))
                .collect();
            self.blank();
            self.line("Options that every command takes:");
            self.rows(&rows, brief);
        }
        let examples: Vec<_> = own
            .into_iter()
            .flat_map(|entry| &entry.examples)
            .chain(
                children
                    .iter()
                    .filter_map(|entry| recorded.get(&entry.command.join(" "))?.first()),
            )
            .cloned()
            .collect();
        if let Some(first) = children.first() {
            self.examples(root, &examples, first, &[])?;
        }
        self.blank();
        // Help cannot look up a pattern such as search ENTITY --save-as NAME, and has no more on a topic.
        let child = children
            .iter()
            .map(|entry| entry.command.join(" "))
            .find(|name| !name.contains(char::is_uppercase) && !name.starts_with("help "));
        match child {
            Some(child) => {
                let what = format!("one command's options, such as {child}");
                self.row("More:   ", "biomcp help COMMAND", &what, 30);
                self.line(&format!("        {url}"));
            }
            None => self.line(&format!("More:   {url}")),
        }
        Ok(())
    }

    fn topic(&mut self, entries: &[HelpCommand]) {
        let mut shown: Vec<&str> = Vec::new();
        for entry in entries {
            if shown.contains(&entry.description.as_str()) {
                continue;
            }
            if !shown.is_empty() {
                self.blank();
            }
            shown.push(&entry.description);
            for line in entry.description.lines() {
                self.wrap(line, "", if line.starts_with("- ") { "  " } else { "" });
            }
        }
    }

    fn worked(&mut self, root: &crate::grammar::Root) -> io::Result<()> {
        self.line("Commands to copy:");
        for (title, command) in super::guide::worked(root)? {
            self.blank();
            self.wrap(&title, "", "");
            self.line(&format!("  biomcp {command}"));
        }
        Ok(())
    }

    /// Two examples that fit on one line: the first, then one that shows something new.
    fn examples(
        &mut self,
        root: &crate::grammar::Root,
        examples: &[Vec<String>],
        command: &HelpCommand,
        options: &[&HelpArgument],
    ) -> io::Result<()> {
        let mut lines = Vec::new();
        for example in examples {
            let line = shell(example)?;
            if line.chars().count() + 2 <= self.width {
                lines.push((line, example.clone()));
            }
        }
        if lines.is_empty()
            && let Some(example) = examples.first()
        {
            lines.push((shell(example)?, example.clone()));
        }
        let Some((first, words)) = lines.first().cloned() else {
            return Ok(());
        };
        lines.retain(|(line, _)| *line != first);
        lines.sort_by_key(|(_, example)| {
            !example.iter().any(|word| {
                (word.starts_with("--") || command.sections.iter().any(|s| s.word == *word))
                    && !words.contains(word)
            })
        });
        let mut second = lines.into_iter().next().map(|(line, _)| line);
        if second.is_none() {
            // One recorded example: show it again with one of the options above.
            for example in options.iter().filter_map(|option| extended(&words, option)) {
                let args: Vec<_> = example.iter().map(std::ffi::OsString::from).collect();
                let line = shell(&example)?;
                if line.chars().count() + 2 <= self.width && crate::command::accepts(root, &args) {
                    second = Some(line);
                    break;
                }
            }
        }
        self.blank();
        self.line("Examples:");
        self.line(&format!("  {first}"));
        if let Some(line) = second {
            self.line(&format!("  {line}"));
        }
        Ok(())
    }

    fn more(&mut self, path: &[String], what: &str, url: &str) {
        self.wrap(
            &format!("biomcp help {} --format md   {what}", path.join(" ")),
            "More:   ",
            "        ",
        );
        self.line(&format!("        {url}"));
    }
}

/// The shortest call of a command that has no recorded example.
fn simplest(command: &HelpCommand) -> Option<Vec<String>> {
    let mut words = command.command.clone();
    for argument in command
        .arguments
        .iter()
        .filter(|argument| argument.required)
    {
        words.push(argument.choices.first()?.clone());
    }
    Some(words)
}

/// `example` with one more option, spelled as the option's own description spells it.
fn extended(example: &[String], argument: &HelpArgument) -> Option<Vec<String>> {
    let words = shlex::split(&option(argument))?;
    let new = !example.contains(&argument.name) && words.iter().all(|word| word != "VALUE");
    new.then(|| example.iter().cloned().chain(words).collect())
}

fn usage(
    command: &HelpCommand,
    places: &[&HelpArgument],
    options: &[&HelpArgument],
    section: Option<&HelpWord>,
) -> String {
    let mut usage = format!("biomcp {}", command.command.join(" "));
    for argument in places {
        usage.push(' ');
        usage.push_str(&place(argument));
    }
    match section {
        Some(section) => usage.push_str(&format!(" {}", section.word)),
        None if !command.sections.is_empty() => usage.push_str(" [section]"),
        None => {}
    }
    for argument in options.iter().filter(|argument| argument.required) {
        usage.push_str(&format!(" {} VALUE", argument.name));
    }
    if options.iter().any(|argument| !argument.required) {
        usage.push_str(" [options]");
    }
    usage
}

/// How often the recorded examples and the first page use an option. The most used are the common ones.
fn uses(command: &HelpCommand, known: &[Vec<String>], option: &str) -> usize {
    let shown = EXAMPLES
        .iter()
        .filter(|example| command.command.iter().eq(example.iter().take(2)))
        .flat_map(|example| example.iter().copied());
    known
        .iter()
        .flatten()
        .map(String::as_str)
        .chain(shown)
        .filter(|word| word.split('=').next() == Some(option))
        .count()
}

/// The examples a command's page may show, best first.
fn examples(
    root: &crate::grammar::Root,
    command: &HelpCommand,
    known: &[Vec<String>],
    section: Option<&HelpWord>,
) -> Vec<Vec<String>> {
    let mut examples: Vec<_> = command
        .examples
        .iter()
        .chain(known)
        .filter(|example| example.first().is_none_or(|word| word != "help"))
        .cloned()
        .collect();
    if let Some(section) = section {
        let reads = |example: &Vec<String>| example.contains(&section.word);
        if examples.iter().any(reads) {
            examples.retain(reads);
        } else if let Some(example) = reading(root, command, known, section) {
            examples = vec![example];
        }
    }
    if examples.is_empty() {
        examples.extend(
            UNRECORDED
                .iter()
                .filter(|example| command.command.iter().eq(example.iter().take(2)))
                .map(|example| example.iter().map(|word| (*word).to_owned()).collect()),
        );
    }
    if examples.is_empty() {
        examples.extend(simplest(command));
    }
    examples
}

/// A call that reads `section`, for a section no recorded example reads: a recorded ID, then the
/// section. An ID recorded without a source comes first, because it isn't tied to that source.
fn reading(
    root: &crate::grammar::Root,
    command: &HelpCommand,
    known: &[Vec<String>],
    section: &HelpWord,
) -> Option<Vec<String>> {
    let at = command.command.len();
    let (mut free, mut tied) = (Vec::new(), Vec::new());
    for example in known.iter().filter(|e| e.starts_with(&command.command)) {
        let Some(id) = example.get(at).filter(|word| !word.starts_with("--")) else {
            continue;
        };
        let mut words = example.iter().skip_while(|word| *word != "--source");
        match words.nth(1) {
            Some(source) => tied.push((id, Some(source))),
            None => free.push((id, None)),
        }
    }
    // Some sections need a source named, and this page lists the ones that carry the section.
    let sources = command
        .arguments
        .iter()
        .filter(|argument| argument.name == "--source")
        .flat_map(|argument| &argument.choices);
    let named: Vec<_> = sources
        .flat_map(|source| free.iter().map(move |(id, _)| (*id, Some(source))))
        .collect();
    free.into_iter()
        .chain(tied)
        .chain(named)
        .map(|(id, source)| {
            let mut call = command.command.clone();
            call.extend([id.clone(), section.word.clone()]);
            if let Some(source) = source {
                call.extend(["--source".to_owned(), source.clone()]);
            }
            call
        })
        .find(|call| {
            let args: Vec<_> = call.iter().map(std::ffi::OsString::from).collect();
            crate::command::accepts(root, &args)
        })
}

/// Whether `word` names a command or an entity, rather than a help topic such as config.
fn names(root: &crate::grammar::Root, word: &str) -> bool {
    root.find_subcommand(word).is_some()
        || crate::grammar::command_paths()
            .iter()
            .any(|(_, entity, _)| *entity == word)
}

/// A positional argument in the usage line.
fn place(argument: &HelpArgument) -> String {
    let mut word = argument.name.to_uppercase();
    if argument.value_type == "array" {
        word.push_str("...");
    }
    if argument.required {
        word
    } else {
        format!("[{word}]")
    }
}
