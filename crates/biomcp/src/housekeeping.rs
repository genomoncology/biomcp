//! Local build provenance and stdio client configuration.
use std::io;

#[derive(Debug)]
pub(crate) enum Command {
    Skill(crate::skill::Skill),
    Version { verbose: bool },
    McpConfig { client: Client },
    SourceList,
}
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(crate) enum Client {
    #[value(name = "mcp-servers", aliases = ["json", "claude-desktop", "claude-code", "cursor", "cline"])]
    McpServers,
    #[value(alias = "vscode")]
    Servers,
    Codex,
}
impl Command {
    pub(crate) fn failure(
        &self,
        error: io::Error,
        encoding: crate::command::Encoding,
    ) -> io::Result<crate::command::Outcome> {
        if matches!(self, Self::Skill(crate::skill::Skill::Show(_)))
            && error.kind() == io::ErrorKind::NotFound
        {
            return encoding.usage(biomcp_types::UsageError::Arguments(
                biomcp_types::UsageArguments {
                    argument: Some("skill name".into()),
                    message: Some(biomcp_types::ErrorMessage::ArgumentValue),
                    valid_values: Some(
                        [biodata::Text::new("a name from biomcp skill list")
                            .map_err(io::Error::other)?]
                        .into(),
                    ),
                    next: vec![biomcp_types::Step {
                        kind: biomcp_types::StepKind::Configure,
                        args: ["skill".into(), "list".into()].into(),
                        options: Default::default(),
                    }],
                },
            ));
        }
        if let Self::Skill(crate::skill::Skill::Install { directory, .. }) = self {
            let mut outcome = encoding.encode(
                biomcp_types::ErrorEnvelope::local(),
                crate::exit::Status::Local,
            )?;
            outcome.diagnostic = Some(format!(
                "Cannot install BioMCP guidance in {:?}: {}. Check the destination and choose a writable directory.",
                directory,
                error.to_string().escape_default(),
            ));
            return Ok(outcome);
        }
        Err(error)
    }

    pub(crate) fn render(&self, globals: &crate::grammar::Globals) -> io::Result<Vec<u8>> {
        let text = match self {
            Self::Skill(command) => command.render()?,
            Self::Version { verbose } => version(*verbose, globals)?,
            Self::McpConfig { client } => mcp_config(*client)?,
            Self::SourceList => source_list()?,
        };
        Ok(text.into_bytes())
    }
}
/// Names follow the source switch registry, so this list and the header cannot differ.
fn source_list() -> io::Result<String> {
    let entries = biomcp_query::sources::switchable()
        .into_iter()
        .map(|source| {
            Ok(biomcp_types::SwitchableSource {
                source,
                name: biodata::Text::new(biomcp_query::sources::display_name(source))
                    .map_err(io::Error::other)?,
                usage: biomcp_query::sources::terms(source)
                    .ok_or_else(|| io::Error::other("undeclared source terms"))?
                    .usage,
            })
        })
        .collect::<io::Result<_>>()?;
    let header = biodata::Text::new(crate::command::EXCLUDE_HEADER).map_err(io::Error::other)?;
    let reply = biomcp_types::Envelope::new(
        biomcp_types::Status::Complete,
        biomcp_types::EmptyQuery {},
        Some(biomcp_types::SwitchableSources { header, entries }),
    );
    Ok(format!("{}\n", serde_json::to_string(&reply)?))
}
fn mcp_config(client: Client) -> io::Result<String> {
    let command = crate::config::executable()?;
    let key = match client {
        Client::McpServers => "mcpServers",
        Client::Servers => "servers",
        Client::Codex => {
            let path = command
                .to_str()
                .ok_or_else(|| io::Error::other("executable path is not Unicode"))?;
            return shlex::try_join(["codex", "mcp", "add", "biomcp", "--", path, "serve"])
                .map(|text| format!("{text}\n"))
                .map_err(io::Error::other);
        }
    };
    let value = serde_json::json!({key: {"biomcp": {"command": command, "args": ["serve"]}}});
    Ok(format!("{}\n", serde_json::to_string_pretty(&value)?))
}
fn version(verbose: bool, globals: &crate::grammar::Globals) -> io::Result<String> {
    let mut text = format!("biomcp {}\n", env!("CARGO_PKG_VERSION"));
    if verbose {
        text.push_str(&format!(
            "Commit: {}\nTarget: {}\nConfig: {}\nCache: {}\n",
            env!("BIOMCP_BUILD_COMMIT"),
            env!("BIOMCP_BUILD_TARGET"),
            display_path(
                crate::config::config_path(globals.config.as_ref())
                    .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?
            ),
            display_path(
                crate::config::cache_path()
                    .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?
            ),
        ));
    }
    Ok(text)
}
fn display_path(path: Option<std::path::PathBuf>) -> String {
    path.map_or_else(|| "unavailable".into(), |path| path.display().to_string())
}

pub(crate) fn recognizes(name: &str) -> bool {
    matches!(name, "version" | "mcp-config" | "skill" | "source")
}

pub(crate) fn help(root: &clap::Command) -> Vec<biomcp_types::HelpCommand> {
    root.get_subcommands()
        .filter(|command| recognizes(command.get_name()))
        .flat_map(|command| {
            let name = command.get_name().to_owned();
            let mut entries = vec![(vec![name.clone()], command.clone())];
            entries.extend(
                command
                    .get_subcommands()
                    .map(|child| (vec![name.clone(), child.get_name().into()], child.clone())),
            );
            entries
        })
        .map(|(path, command)| biomcp_types::HelpCommand {
            reply_schemas: Vec::new(),
            command: path,
            description: command
                .get_about()
                .map(ToString::to_string)
                .unwrap_or_default(),
            arguments: command
                .get_arguments()
                .filter(|arg| !arg.is_global_set() && !arg.is_hide_set())
                .map(|arg| biomcp_types::HelpArgument {
                    name: arg
                        .get_long()
                        .map_or_else(|| arg.get_id().to_string(), |name| format!("--{name}")),
                    description: arg.get_help().map(ToString::to_string).unwrap_or_default(),
                    value_type: if arg.get_action().takes_values() {
                        "string"
                    } else {
                        "boolean"
                    }
                    .into(),
                    aliases: arg
                        .get_short()
                        .map(|c| format!("-{c}"))
                        .into_iter()
                        .collect(),
                    default: arg
                        .get_default_values()
                        .first()
                        .map(|v| v.to_string_lossy().into_owned()),
                    required: arg.is_required_set(),
                    position: arg.get_index().map(|index| (index - 1) as u64),
                    minimum: None,
                    maximum: None,
                    choices: arg
                        .get_value_parser()
                        .possible_values()
                        .into_iter()
                        .flatten()
                        .flat_map(|value| {
                            value
                                .get_name_and_aliases()
                                .map(str::to_owned)
                                .collect::<Vec<_>>()
                        })
                        .collect(),
                })
                .collect(),
            sections: Vec::new(),
            section_rule: None,
            examples: Vec::new(),
        })
        .collect()
}
