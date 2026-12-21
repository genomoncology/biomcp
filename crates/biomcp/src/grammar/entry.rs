//! Public help aliases and recovery paths use only command grammar identities.
use clap::Command;
use std::ffi::OsString;

#[derive(Clone, Copy)]
pub(crate) enum EntryAlias {
    Help,
    Version,
}
impl EntryAlias {
    pub(crate) fn flags(self) -> &'static [&'static str] {
        match self {
            Self::Help => &["-h", "--help"],
            Self::Version => &["-V", "--version"],
        }
    }
    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Help => "Print scoped command help without source requests.",
            Self::Version => "Print the installed version without source requests.",
        }
    }
    fn parse(word: &str) -> Option<Self> {
        entry_aliases()
            .iter()
            .copied()
            .find(|alias| alias.flags().contains(&word))
    }
}

pub(crate) fn entry_aliases() -> &'static [EntryAlias] {
    &[EntryAlias::Help, EntryAlias::Version]
}

pub(super) fn arguments(args: &[OsString], root: &Command) -> Vec<OsString> {
    help_word_order(root, normalize_aliases(args, root))
}

fn normalize_aliases(args: &[OsString], root: &Command) -> Vec<OsString> {
    if args.is_empty() {
        return vec!["help".into()];
    }
    let mut command = root;
    let mut path = Vec::new();
    let mut globals = Vec::new();
    let mut help = false;
    let mut words = args.iter().peekable();
    while let Some(word) = words.next() {
        let Some(text) = word.to_str() else { break };
        if text == "--" {
            break;
        }
        if !help {
            if matches!(EntryAlias::parse(text), Some(EntryAlias::Help)) {
                help = true;
                continue;
            }
            if matches!(EntryAlias::parse(text), Some(EntryAlias::Version)) && path.is_empty() {
                globals.push("version".into());
                globals.extend(words.cloned());
                return globals;
            }
            if let Some(child) = command.find_subcommand(text) {
                path.push(child.get_name());
                command = child;
                continue;
            }
            if !text.starts_with('-') && command.get_subcommands().next().is_some() {
                return args.to_vec();
            }
        }
        if let Some((argument, inline)) = argument(command, text) {
            // The flag ends the command path, but its output format can follow it.
            let is_global = argument.is_global_set() && (!help || argument.get_id() == "format");
            if is_global {
                globals.push(word.clone());
            }
            if takes_value(argument, &mut words)
                && !inline
                && let Some(value) = words.next()
                && is_global
            {
                globals.push(value.clone());
            }
        }
    }
    if help || (path.is_empty() && globals.len() == args.len()) {
        globals.push("help".into());
        globals.extend(
            path.into_iter()
                .filter(|name| *name != "help")
                .map(OsString::from),
        );
        return globals;
    }
    args.to_vec()
}

/// Accept `help` in either word order (`help gene get` as well as `help get gene`,
/// `help variant search` as well as `help search variant`, `help population variant`
/// as well as `help variant population`, and tool-name underscores such as `cell_line`).
fn help_word_order(root: &Command, mut args: Vec<OsString>) -> Vec<OsString> {
    let start = super::command_start(root, &args, false);
    if args.get(start).and_then(|word| word.to_str()) != Some("help") {
        return args;
    }
    let (mut first_index, mut second_index) = (None, None);
    let mut index = start + 1;
    while let Some(word) = args.get(index).and_then(|word| word.to_str()) {
        if word == "--" {
            break;
        }
        if let Some((arg, inline)) = argument(root, word) {
            index += 1;
            if !inline {
                let mut rest = args.get(index..).unwrap_or_default().iter().peekable();
                if takes_value(arg, &mut rest) {
                    index += 1;
                }
            }
            continue;
        }
        if word.starts_with('-') {
            return args;
        }
        if first_index.is_none() {
            first_index = Some(index);
        } else {
            second_index = Some(index);
            break;
        }
        index += 1;
    }
    let (Some(first_index), Some(second_index)) = (first_index, second_index) else {
        return args;
    };
    let (Some(first), Some(second)) = (
        args.get(first_index).and_then(|word| word.to_str()),
        args.get(second_index).and_then(|word| word.to_str()),
    ) else {
        return args;
    };
    if root
        .find_subcommand(first)
        .is_some_and(|cmd| cmd.find_subcommand(second).is_some())
    {
        return args;
    }
    let first_kebab = first.replace('_', "-");
    let second_kebab = second.replace('_', "-");
    let paths = super::command_paths();
    let matched = paths
        .iter()
        .find(|&&(verb, entity, _)| verb == first_kebab && entity == second_kebab)
        .or_else(|| {
            paths
                .iter()
                .find(|&&(verb, entity, _)| verb == second_kebab && entity == first_kebab)
        });
    if let Some(&(verb, entity, _)) = matched {
        if let Some(slot) = args.get_mut(first_index) {
            *slot = OsString::from(verb);
        }
        if let Some(slot) = args.get_mut(second_index) {
            *slot = OsString::from(entity);
        }
    }
    args
}

pub(super) fn argument<'a>(command: &'a Command, word: &str) -> Option<(&'a clap::Arg, bool)> {
    let (name, inline) = word
        .split_once('=')
        .map_or((word, false), |(name, _)| (name, true));
    command
        .get_arguments()
        .find(|arg| {
            name.strip_prefix("--").is_some_and(|name| {
                arg.get_long() == Some(name)
                    || arg
                        .get_all_aliases()
                        .is_some_and(|aliases| aliases.contains(&name))
            }) || name.strip_prefix('-').is_some_and(|name| {
                name.len() == 1 && arg.get_short().is_some_and(|short| name.starts_with(short))
            })
        })
        .map(|arg| (arg, inline))
}

// A usage error can occur before Clap reaches a later presentation option.
pub(super) fn process_value<'a>(root: &Command, args: &'a [OsString], id: &str) -> Option<&'a str> {
    let mut words = args.iter().peekable();
    while let Some(word) = words.next() {
        let Some(word) = word.to_str() else { continue };
        if word == "--" {
            break;
        }
        let Some((option, inline)) = argument(root, word) else {
            continue;
        };
        if option.get_id() == id {
            return if inline {
                word.split_once('=').map(|(_, value)| value)
            } else {
                words
                    .next()?
                    .to_str()
                    .filter(|value| !value.starts_with("--"))
            };
        }
        if !inline
            && takes_value(option, &mut words)
            && words
                .peek()
                .is_some_and(|value| value.to_str().is_none_or(|value| !value.starts_with('-')))
        {
            words.next();
        }
    }
    None
}

fn takes_value(
    argument: &clap::Arg,
    words: &mut std::iter::Peekable<std::slice::Iter<'_, OsString>>,
) -> bool {
    super::arguments::boolean_value(argument, words.peek().copied())
        || argument.get_action().takes_values()
            && !(argument
                .get_num_args()
                .is_some_and(|range| range.min_values() == 0)
                && words
                    .peek()
                    .is_some_and(|word| word.to_str().is_some_and(|word| word.starts_with('-'))))
}

pub(super) fn unknown_command(
    args: &[OsString],
    root: &Command,
) -> Option<(Option<String>, Vec<String>)> {
    let mut commands = super::command_words(root, args);
    match (commands.next(), commands.next()) {
        (Some("schema"), _) => return None,
        (Some("variant" | "study"), Some("gwas-get")) => {
            return Some((Some("gwas-get".into()), vec!["get".into(), "gwas".into()]));
        }
        _ => {}
    }
    let mut command = root;
    let mut path: Vec<String> = Vec::new();
    // Under help the words name help topics, and the suggestion already starts with help.
    let mut help = false;
    let mut words = args.iter().peekable();
    while let Some(word) = words.next().and_then(|word| word.to_str()) {
        if word == "--" || path.first().is_some_and(|word| word == "schema") {
            return None;
        }
        if let Some((argument, inline)) =
            argument(command, word).or_else(|| argument(root, word).filter(|_| help))
        {
            if takes_value(argument, &mut words) && !inline {
                words.next();
            }
            continue;
        }
        if let Some(child) = command.find_subcommand(word) {
            if path.is_empty() && !help && word == "help" {
                help = true;
                command = child;
                continue;
            }
            path.push(child.get_name().to_owned());
            command = child;
            continue;
        }
        if word.starts_with('-') && path.first().is_none_or(|name| name != "serve") {
            return None;
        }
        let named = command_word(word);
        if let Some(typed) = typed_order(root, &path, word, words.clone()) {
            return Some((named, typed));
        }
        if help
            && path.is_empty()
            && let Some(page) = help_reordered(command, word, words.clone())
        {
            return Some((named, page));
        }
        if command.get_subcommands().next().is_some() {
            let word = word.to_lowercase();
            let nearest = command
                .get_subcommands()
                .min_by_key(|child| distance(&word, child.get_name()))?;
            // Suggest a topic only for a close match; the parent's help lists the available commands.
            if 2 * distance(&word, nearest.get_name()) > nearest.get_name().len() {
                return Some((named, path));
            }
            // A help suggestion never names help twice; plain help lists every command.
            if nearest.get_name() != "help" {
                path.push(nearest.get_name().to_owned());
            }
            return Some((named, path));
        }
        // A word past a help leaf: the leaf's own help is the working next step.
        if help && !path.is_empty() {
            return Some((named, path));
        }
        return (path.first().is_some_and(|name| name == "serve") && word.starts_with('-'))
            .then_some((named, path));
    }
    None
}

// Only repeat a bounded command word. Values following a valid leaf never reach this.
fn command_word(word: &str) -> Option<String> {
    (!word.is_empty()
        && word.len() <= 64
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')))
    .then(|| word.to_owned())
}

// `help interactions drug`: a later word names an entity, so its page (or that get
// section's page, when the unknown word is one of its sections) is the nearest real one.
fn help_reordered<'a>(
    help: &Command,
    word: &str,
    rest: impl Iterator<Item = &'a OsString>,
) -> Option<Vec<String>> {
    let entity = rest
        .filter_map(|word| word.to_str())
        .filter_map(|word| help.find_subcommand(word))
        .map(Command::get_name)
        .find(|name| {
            super::command_paths()
                .iter()
                .any(|(_, entity, _)| entity == name)
        })?;
    Some(if has_section(entity, word) {
        vec!["get".into(), entity.into(), word.into()]
    } else {
        vec![entity.into()]
    })
}

fn has_section(entity: &str, section: &str) -> bool {
    super::validation::schema("get", entity)
        .and_then(|schema| {
            let property = schema.pointer("/properties/section")?;
            super::validation::accepted(&schema, property)
        })
        .is_some_and(|words| words.iter().any(|word| word.as_str() == section))
}

// A command typed in reverse has one exact path, so it needs no nearest-name guess.
fn typed_order<'a>(
    root: &Command,
    path: &[String],
    word: &'a str,
    mut rest: impl Iterator<Item = &'a OsString>,
) -> Option<Vec<String>> {
    let (verb, entity) = match path {
        [] => (
            rest.find_map(|word| word.to_str().filter(|word| !word.starts_with('-')))?,
            word,
        ),
        [entity] => (word, entity.as_str()),
        _ => return None,
    };
    let verb = root.find_subcommand(verb)?;
    let entity = verb.find_subcommand(entity)?;
    // `get help` asks for help on get; the refusal already starts its step with help.
    if verb.get_name() == "help" {
        return Some(vec![entity.get_name().to_owned()]);
    }
    Some(vec![
        verb.get_name().to_owned(),
        entity.get_name().to_owned(),
    ])
}

// Bound comparisons of untrusted text while keeping allocation proportional to known names.
pub(super) fn distance(input: &str, known: &str) -> usize {
    let mut row: Vec<_> = (1..=known.len()).collect();
    let mut result = known.len();
    for (index, left) in input.chars().take(128).enumerate() {
        let mut diagonal = index;
        let mut previous = index + 1;
        for (cell, right) in row.iter_mut().zip(known.bytes()) {
            let next = (previous + 1)
                .min(*cell + 1)
                .min(diagonal + usize::from(left != char::from(right)));
            diagonal = *cell;
            *cell = next;
            previous = next;
        }
        result = previous;
    }
    result
}

pub(super) fn help_path(
    verb: &str,
    matches: &clap::ArgMatches,
) -> Result<Option<Vec<String>>, super::ParseInvalid> {
    Ok(if verb == "help" {
        match matches.subcommand() {
            Some(("key", matches)) if matches.get_one::<String>("source").is_some() => None,
            Some((name @ ("version" | "mcp-config" | "sources" | "config"), _)) => {
                Some(vec![name.into()])
            }
            Some(("author", matches)) if matches.subcommand().is_none() => {
                Some(vec!["author".into()])
            }
            Some(("help", matches)) => Some(
                std::iter::once("help".into())
                    .chain(
                        matches
                            .get_many::<String>("command")
                            .into_iter()
                            .flatten()
                            .cloned(),
                    )
                    .collect(),
            ),
            Some(("network", matches)) => Some(
                std::iter::once("network".into())
                    .chain(matches.get_one::<String>("setting").cloned())
                    .collect(),
            ),
            Some((verb, matches)) => {
                // `help get drug approvals` and `help drug approvals` describe one section.
                let (entity, section) = match matches.subcommand() {
                    Some((entity, matches)) => (Some(entity), section(matches)),
                    None => {
                        let word = section(matches);
                        (word.map(|_| verb), word)
                    }
                };
                match (entity, section) {
                    (Some(entity), Some(section)) => {
                        checked_section(entity, section)?;
                        Some(vec!["get".into(), entity.into(), section.into()])
                    }
                    _ => Some(
                        std::iter::once(verb.into())
                            .chain(entity.map(String::from))
                            .collect(),
                    ),
                }
            }
            None => Some(Vec::new()),
        }
    } else {
        None
    })
}

fn section(matches: &clap::ArgMatches) -> Option<&str> {
    matches
        .try_get_one::<String>("section")
        .ok()
        .flatten()
        .map(String::as_str)
}

/// Refuse a section the get command does not have, naming its sections and its help.
fn checked_section(entity: &str, section: &str) -> Result<(), super::ParseInvalid> {
    let schema =
        super::validation::schema("get", entity).ok_or_else(super::ParseInvalid::default)?;
    let property = schema
        .pointer("/properties/section")
        .ok_or_else(super::ParseInvalid::default)?;
    let words = super::validation::accepted(&schema, property);
    if words.iter().flatten().any(|word| word.as_str() == section) {
        return Ok(());
    }
    Err(super::ParseInvalid {
        argument: None,
        usage: Some(biomcp_types::UsageError::Arguments(
            biomcp_types::UsageArguments {
                argument: Some("section".into()),
                message: Some(biomcp_types::ErrorMessage::ArgumentValue),
                valid_values: words,
                next: vec![super::validation::help(["get", entity])],
            },
        )),
        prefer_argument_error: true,
        dropped: false,
    })
}
