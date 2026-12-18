use super::bundle_names;
use clap::{Arg, ArgAction, Command};
pub(super) fn serve_command() -> Command {
    Command::new("serve")
        .arg(Arg::new("tool-mode").long("tool-mode")
            .help("Offer typed tools, or single for the biomcp CLI-argument tool with search and fetch; default typed.")
            .value_parser(clap::value_parser!(crate::config::ToolMode)))
        .arg(Arg::new("catalog").long("catalog")
            .help("Choose the typed MCP catalog. Compact lists search_tools and call_tool. Full lists every tool. Default compact.")
            .value_parser(clap::value_parser!(crate::config::McpCatalog)))
        .after_help("Example: biomcp help serve")
        .arg(
            super::boolean_argument(Arg::new("hosted")
                .long("hosted")
                .help("Serve behind a hosting front end; requires --http. Refuses host file saves, health details and store or key changes over MCP.")
                ),
        )
        .arg(
            Arg::new("rate-share")
                .long("rate-share")
                .help("Use this share of keyed source rates in hosted mode (greater than 0, at most 1).")
                .value_parser(clap::value_parser!(biomcp_fetch::RateShare))
                .default_value("1")
                .requires("hosted"),
        )
        .arg(
            Arg::new("saved-folder")
                .long("saved-folder")
                .value_name("DIR")
                .help("Keep each account's saved work in hosted mode under DIR, in the folder its account header names.")
                .value_parser(clap::value_parser!(std::path::PathBuf))
                .requires("hosted"),
        )
        .arg(
            Arg::new("http")
                .long("http")
                .help("Listen on an HTTP address; omit its value for the loopback default.")
                .num_args(0..=1)
                .default_missing_value("127.0.0.1:8080"),
        )
        .arg(
            Arg::new("http_max_calls")
                .long("http-max-calls")
                .help("Limit tool calls in flight. Example: --http-max-calls 8.")
                .value_parser(clap::value_parser!(std::num::NonZeroUsize))
                .requires("http"),
        )
        .arg(
            Arg::new("http_max_connections")
                .long("http-max-connections")
                .help("Limit open HTTP connections; must cover --http-max-calls. Example: --http-max-connections 64.")
                .value_parser(clap::value_parser!(std::num::NonZeroUsize))
                .requires("http"),
        )
        .arg(
            Arg::new("allow-host")
                .long("allow-host")
                .help("Allow an HTTP Host authority; required for non-loopback listeners. Example: --allow-host api.example.org.")
                .action(ArgAction::Append)
                .requires("http"),
        )
}

pub(super) fn help_command(root: &Command) -> Command {
    let mut help = Command::new("help");
    for command in root.get_subcommands() {
        let mut child = tool_alias(help_tree(command));
        if command.get_name() == "get" {
            child = child
                .mut_subcommands(|entity| {
                    if sections(entity.get_name()) {
                        entity.arg(section_word())
                    } else {
                        entity
                    }
                })
                .subcommand(Command::new("clingen"));
        }
        if command.get_name() == "key" {
            child = child.arg(
                Arg::new("source")
                    .help("Credential source to describe.")
                    .value_parser(crate::keys::names()),
            );
        }
        if command.get_name() == "sync" {
            child = child.subcommands(bundle_names().into_iter().map(Command::new));
        }
        help = help.subcommand(child);
    }
    for (_, entity, _) in super::command_paths() {
        if help.find_subcommand(entity).is_none() {
            let mut alias = tool_alias(Command::new(entity));
            if sections(entity) {
                alias = alias.arg(section_word());
            }
            help = help.subcommand(alias);
        }
    }
    let help = help
        .subcommand(
            Command::new("help").arg(
                Arg::new("command")
                    .num_args(0..)
                    .help("Command help path to describe."),
            ),
        )
        .subcommand(
            Command::new("network").arg(
                Arg::new("setting")
                    .help("Network setting to describe.")
                    .value_parser(["ca_bundle", "proxy"]),
            ),
        )
        .subcommand(Command::new("sources"))
        .subcommand(Command::new("config"))
        .subcommand(Command::new("exit").about("Explain process exit and error codes."))
        .subcommand(
            Command::new("questions").about("List every command by the question it answers."),
        )
        .subcommand(
            Command::new("examples")
                .about("Show each use case's first call in CLI and typed form."),
        )
        .subcommand(
            Command::new("relations").about("Map entities through sections and search filters."),
        );
    help_pages(help, root, &[])
}

/// Each help page describes itself: the page it shows, never the group it shares a word with.
fn help_pages(page: Command, root: &Command, path: &[String]) -> Command {
    let page = match (page.get_about().is_none() && !path.is_empty())
        .then(|| help_about(root, path))
        .flatten()
    {
        Some(about) => page.about(about),
        None => page,
    };
    let names: Vec<_> = page
        .get_subcommands()
        .map(|child| child.get_name().to_owned())
        .collect();
    names.into_iter().fold(page, |page, name| {
        let mut child_path = path.to_vec();
        child_path.push(name.clone());
        page.mut_subcommand(name, |child| help_pages(child, root, &child_path))
    })
}

fn help_about(root: &Command, path: &[String]) -> Option<String> {
    let words: Vec<_> = path.iter().map(String::as_str).collect();
    Some(match words.as_slice() {
        ["help"] => "Show the help for a help page, such as biomcp help help get gene.".into(),
        ["sources"] => "Show every source and carried field, the groups that turn sources off, and each publisher's terms.".into(),
        ["config"] => "Show how to turn sources and source groups off in config.json or with --disable-sources.".into(),
        ["network"] => "Show the network settings proxy and ca_bundle.".into(),
        ["key"] => "Show the help for biomcp key, or name a credential source to show its key settings.".into(),
        ["get", "clingen"] => "Show the help for reading ClinGen with biomcp get gene ID clingen.".into(),
        ["sync", bundle] => format!("Show the help for biomcp sync {bundle}."),
        _ if path
            .iter()
            .try_fold(root, |parent, name| parent.find_subcommand(name))
            .is_some() =>
        {
            format!("Show the help for biomcp {}.", words.join(" "))
        }
        [entity] => {
            let commands: Vec<_> = super::command_paths()
                .iter()
                .filter(|(_, name, _)| name == entity)
                .map(|(verb, name, _)| format!("biomcp {verb} {name}"))
                .collect();
            if commands.is_empty() {
                return None;
            }
            format!("Show the help for {}.", commands.join(" and "))
        }
        _ => return None,
    })
}

/// `help questions` lists entities by tool name, so `help adverse_event` answers as
/// `help adverse-event` does.
fn tool_alias(page: Command) -> Command {
    let name = page.get_name();
    if name.contains('-')
        && super::command_paths()
            .iter()
            .any(|(_, entity, _)| *entity == name)
    {
        let tool = name.replace('-', "_");
        page.alias(tool)
    } else {
        page
    }
}

/// A get command whose schema names sections takes one section word in its help.
fn sections(entity: &str) -> bool {
    super::validation::schema("get", entity)
        .is_some_and(|schema| schema.pointer("/properties/section").is_some())
}
fn section_word() -> Arg {
    Arg::new("section").help("One section of the get command to describe.")
}

fn help_tree(command: &Command) -> Command {
    Command::new(command.get_name().to_owned())
        .subcommands(command.get_subcommands().map(help_tree))
}

pub(super) fn help_source(
    matches: &clap::ArgMatches,
) -> Result<biomcp_fetch::SecretName, super::ParseInvalid> {
    let word = matches
        .subcommand()
        .filter(|(name, _)| *name == "key")
        .and_then(|(_, matches)| matches.get_one::<String>("source"));
    match word {
        Some(word) => biomcp_query::sources::keys()
            .into_iter()
            .find(|&name| biomcp_query::sources::key_name(name) == word)
            .ok_or_else(super::ParseInvalid::default),
        None => Ok(biomcp_fetch::SecretName::OncokbApiKey),
    }
}

pub(super) fn housekeeping_commands() -> [Command; 4] {
    [
        crate::skill::grammar(),
        Command::new("source")
            .about("List source names as JSON. No source requests or key reads.")
            .after_help("Example: biomcp source list")
            .subcommand(
                Command::new("list")
                    .about("List the source names a hosted request may leave out.")
                    .after_help("Example: biomcp source list"),
            ),
        Command::new("version").after_help("Example: biomcp version")
            .about("Print version; --verbose adds build and path provenance. No source requests or key reads.")
            .arg(
                super::boolean_argument(Arg::new("verbose")
                    .long("verbose")
                    .help("Include commit, target, config and cache paths.")
                    ),
            ),
        Command::new("mcp-config").after_help("Example: biomcp mcp-config")
            .about(
                "Print MCP configuration with this executable’s absolute path. JSON formats name their top-level \
                object and retain released client aliases. The codex client prints its shell registration command. \
                No source requests or key reads.",
            )
            .arg(
                Arg::new("client")
                    .help("Choose a JSON client or the codex shell registration command; default mcp-servers.")
                    .long("client")
                    .value_parser(clap::value_parser!(crate::housekeeping::Client))
                    .default_value("mcp-servers"),
            ),
    ]
}
pub(super) fn housekeeping(
    verb: &str,
    matches: &clap::ArgMatches,
) -> Option<crate::housekeeping::Command> {
    use crate::housekeeping::{Client, Command};
    match verb {
        "skill" => crate::skill::parse(matches).map(Command::Skill),
        "source" => Some(Command::SourceList),
        "version" => Some(Command::Version {
            verbose: matches.get_flag("verbose"),
        }),
        "mcp-config" => matches
            .get_one::<Client>("client")
            .map(|&client| Command::McpConfig { client }),
        _ => None,
    }
}

pub(super) fn serve(
    matches: &clap::ArgMatches,
    mut globals: super::Globals,
) -> Result<super::Parsed, super::ParseInvalid> {
    globals.mcp_tool_mode = matches
        .get_one::<crate::config::ToolMode>("tool-mode")
        .copied();
    globals.mcp_catalog = matches
        .get_one::<crate::config::McpCatalog>("catalog")
        .copied();
    globals.hosted = matches.get_flag("hosted");
    // Every per-caller control is an HTTP header, so hosted mode never serves stdio.
    if globals.hosted && matches.get_one::<String>("http").is_none() {
        return Err(super::ParseInvalid {
            usage: Some(biomcp_types::UsageError::Arguments(
                biomcp_types::UsageArguments {
                    argument: Some("--http".into()),
                    message: Some(biomcp_types::ErrorMessage::HostedHttp),
                    valid_values: None,
                    next: vec![super::validation::help(["serve"])],
                },
            )),
            ..Default::default()
        });
    }
    globals.saved_folder = matches
        .get_one::<std::path::PathBuf>("saved-folder")
        .cloned();
    globals.http_max_calls = matches
        .get_one::<std::num::NonZeroUsize>("http_max_calls")
        .copied();
    globals.http_max_connections = matches
        .get_one::<std::num::NonZeroUsize>("http_max_connections")
        .copied();
    globals.rate_share = matches
        .get_one::<biomcp_fetch::RateShare>("rate-share")
        .copied()
        .unwrap_or_default();
    Ok(super::Parsed {
        key: None,
        housekeeping: None,
        http: matches.get_one::<String>("http").map(|address| {
            (
                address.clone(),
                matches
                    .get_many::<String>("allow-host")
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect(),
            )
        }),
        action: None,
        globals,
        help: None,
    })
}

pub(super) fn sync_file_arg() -> Arg {
    Arg::new("file")
        .long("file")
        .value_name("PATH")
        .help("Import a manually downloaded FDA Purple Book monthly CSV. Purple Book only.")
        .value_parser(clap::value_parser!(std::path::PathBuf))
}

pub(super) fn sync_xrefs_arg() -> Arg {
    super::boolean_argument(
        Arg::new("xrefs")
            .long("xrefs")
            .help("Synchronize the OMIM mapping file. Orphadata only.")
            .conflicts_with("file"),
    )
}

pub(super) fn sync(matches: &clap::ArgMatches) -> Result<super::Action, super::ParseInvalid> {
    let bundle = match matches.get_one::<String>("bundle") {
        Some(name) => super::Bundle::named(name).ok_or_else(super::ParseInvalid::default)?,
        None => super::Bundle::HGNC,
    };
    if matches.get_flag("xrefs") {
        if bundle != super::Bundle::ORPHADATA {
            return Err(super::ParseInvalid {
                usage: Some(biomcp_types::UsageError::argument("--xrefs".into())),
                ..Default::default()
            });
        }
        return Ok(super::Action::Sync {
            bundle: super::Bundle::ORPHADATA_XREFS,
        });
    }
    let Some(path) = matches.get_one::<std::path::PathBuf>("file") else {
        return Ok(super::Action::Sync { bundle });
    };
    if bundle.source() != biomcp_types::Source::PurpleBook {
        return Err(super::ParseInvalid {
            usage: Some(biomcp_types::UsageError::argument("--file".into())),
            ..Default::default()
        });
    }
    Ok(super::Action::SyncPurpleBookFile { path: path.clone() })
}
