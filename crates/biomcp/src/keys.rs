//! Human-only credential registration; no credential enters a command argument.
use biomcp_fetch::SecretName;
use clap::Arg;
use serde_json::{Value, json};
use std::io::{self, BufRead, IsTerminal};

pub(crate) const LIST_HELP: &str =
    "List source credentials and their origins without showing values.";

#[derive(Debug)]
pub(crate) enum Command {
    Set(SecretName, bool),
    List,
    Remove(SecretName),
    Check(crate::key_check::Source),
}
pub(crate) fn names() -> Vec<&'static str> {
    biomcp_query::sources::keys()
        .iter()
        .map(|&name| biomcp_query::sources::key_name(name))
        .collect()
}
pub(crate) fn grammar() -> clap::Command {
    let source = || {
        Arg::new("source")
            .help("Source credential name to register or remove.")
            .required(true)
            .value_parser(names())
    };
    clap::Command::new("key")
        .after_help("Example: biomcp key list")
        .subcommand_required(true)
        .subcommand(
            clap::Command::new("list")
                .about(LIST_HELP)
                .after_help("Example: biomcp key list"),
        )
        .subcommand(
            clap::Command::new("set")
                .after_help("Example: biomcp help key set")
                .arg(source())
                .arg(crate::grammar::boolean_argument(
                    Arg::new("replace")
                        .long("replace")
                        .help("Replace an existing stored credential."),
                )),
        )
        .subcommand(crate::key_check::grammar())
        .subcommand(
            clap::Command::new("remove")
                .after_help("Example: biomcp key remove oncokb")
                .arg(source()),
        )
}
pub(crate) fn parse(matches: &clap::ArgMatches) -> Result<Command, crate::grammar::ParseInvalid> {
    let (verb, matches) = matches
        .subcommand()
        .ok_or_else(crate::grammar::ParseInvalid::default)?;
    if verb == "list" {
        return Ok(Command::List);
    }
    let source = matches
        .get_one::<String>("source")
        .ok_or_else(crate::grammar::ParseInvalid::default)?;
    if verb == "check" {
        return crate::key_check::Source::parse(source)
            .map(Command::Check)
            .ok_or_else(crate::grammar::ParseInvalid::default);
    }
    let name = biomcp_query::sources::keys()
        .iter()
        .copied()
        .find(|n| biomcp_query::sources::key_name(*n) == source)
        .ok_or_else(crate::grammar::ParseInvalid::default)?;
    Ok(if verb == "set" {
        Command::Set(name, matches.get_flag("replace"))
    } else {
        Command::Remove(name)
    })
}
pub(crate) fn run(
    command: Command,
    globals: &crate::grammar::Globals,
    settings: &crate::config::Settings,
    encoding: crate::command::Encoding,
) -> io::Result<crate::command::Outcome> {
    if let Command::Check(source) = command {
        return crate::key_check::cli(source, globals, settings, encoding);
    }
    match run_inner(command, globals, settings) {
        Ok(value) => encoding.encode(
            biomcp_types::Envelope::new(
                biomcp_types::Status::Complete,
                biomcp_types::EmptyQuery {},
                Some(value),
            ),
            crate::exit::Status::Success,
        ),
        Err(Failure::Usage) => encoding.encode(
            biomcp_types::ErrorEnvelope::from(biomcp_types::UsageError::arguments()),
            crate::exit::Status::Usage,
        ),
        Err(Failure::Empty) => encoding.usage(biomcp_types::UsageError::Arguments(
            biomcp_types::UsageArguments {
                message: Some(biomcp_types::ErrorMessage::EmptyKey),
                ..Default::default()
            },
        )),
        Err(Failure::Configuration(error)) => {
            crate::command::local::startup(error.into(), encoding)
        }
        Err(Failure::Replace) => encoding.encode(
            biomcp_types::ErrorEnvelope::from(biomcp_types::UsageError::argument(
                "--replace".into(),
            )),
            crate::exit::Status::Usage,
        ),
        Err(Failure::Local) => encoding.encode(
            biomcp_types::ErrorEnvelope::local(),
            crate::exit::Status::Local,
        ),
    }
}
enum Failure {
    Configuration(crate::config::ConfigError),
    Usage,
    Empty,
    Replace,
    Local,
}
impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Local
    }
}
fn run_inner(
    command: Command,
    globals: &crate::grammar::Globals,
    settings: &crate::config::Settings,
) -> Result<biomcp_types::RegisteredKeys, Failure> {
    let path = crate::config::config_path(globals.config.as_ref())
        .map_err(Failure::Configuration)?
        .ok_or(Failure::Local)?;
    // Validate the same config contract used by ordinary commands before preserving it.
    if path.exists() {
        crate::config::secrets(settings).map_err(Failure::Configuration)?;
    }
    if matches!(command, Command::List) {
        return Ok(biomcp_types::RegisteredKeys {
            entries: biomcp_query::sources::keys()
                .iter()
                .map(|&name| entry(name, state(settings, name)?))
                .collect::<Result<_, _>>()?,
        });
    }
    let key = if matches!(command, Command::Set(..)) {
        Some(input()?)
    } else {
        None
    };
    let _lock = crate::config::key_file::lock(&path)?;
    let mut value = crate::config::key_file::read(&path)?;
    let (name, status) = match command {
        Command::Set(name, replace) => {
            if stored(&value, name).is_some() && !replace {
                return Err(Failure::Replace);
            }
            let key = key.ok_or(Failure::Local)?;
            let object = value.as_object_mut().ok_or(Failure::Local)?;
            let keys = object.entry("keys").or_insert_with(|| json!({}));
            if keys.is_null() {
                *keys = json!({});
            }
            keys.as_object_mut()
                .ok_or(Failure::Local)?
                .insert(name.config().into(), Value::String(key));
            (name, biomcp_types::KeyState::Stored)
        }
        Command::Remove(name) => {
            if let Some(keys) = value.get_mut("keys").and_then(Value::as_object_mut) {
                keys.remove(name.config());
            }
            (name, biomcp_types::KeyState::None)
        }
        Command::List | Command::Check(_) => return Err(Failure::Local),
    };
    crate::config::key_file::write(&path, &value)?;
    Ok(biomcp_types::RegisteredKeys {
        entries: vec![entry(name, status)?],
    })
}
fn stored(value: &Value, name: SecretName) -> Option<&str> {
    value
        .get("keys")?
        .get(name.config())?
        .as_str()
        .filter(|s| !s.is_empty())
}
fn state(
    settings: &crate::config::Settings,
    name: SecretName,
) -> Result<biomcp_types::KeyState, Failure> {
    Ok(
        if crate::config::has_stored_key(settings, name).map_err(Failure::Configuration)? {
            biomcp_types::KeyState::Stored
        } else if crate::config::has_environment_key(name).map_err(Failure::Configuration)? {
            biomcp_types::KeyState::Environment
        } else {
            biomcp_types::KeyState::None
        },
    )
}
fn entry(
    name: SecretName,
    state: biomcp_types::KeyState,
) -> Result<biomcp_types::RegisteredKey, Failure> {
    let text = |s: String| biodata::Text::new(&s).map_err(|_| Failure::Local);
    Ok(biomcp_types::RegisteredKey {
        source: text(biomcp_query::sources::key_name(name).into())?,
        config: text(format!("keys.{}", name.config()))?,
        environment: text(name.environment().into())?,
        header: text(name.header())?,
        tier: biomcp_query::sources::key_tier(name),
        usage: biomcp_query::sources::terms(biomcp_query::sources::key_source(name))
            .ok_or(Failure::Local)?
            .usage,
        state,
    })
}
fn input() -> Result<String, Failure> {
    let mut value = if io::stdin().is_terminal() {
        rpassword::prompt_password("API key: ")?
    } else {
        let mut bytes = Vec::new();
        use std::io::Read;
        io::stdin()
            .lock()
            .take(8194)
            .read_until(b'\n', &mut bytes)?;
        if bytes.len() > 8193 {
            return Err(Failure::Usage);
        }
        String::from_utf8(bytes).map_err(|_| Failure::Usage)?
    };
    value.truncate(value.trim_end_matches(['\n', '\r']).len());
    if value.is_empty() {
        return Err(Failure::Empty);
    }
    if value.len() > 8192 || value.chars().any(char::is_control) {
        return Err(Failure::Usage);
    }
    Ok(value)
}
