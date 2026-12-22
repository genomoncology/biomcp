//! Schema-fed command parsing shared by CLI and MCP.
mod arguments;
mod batch_ids;
pub(crate) use batch_ids::input_help as batch_id_help;
mod checked_request;
mod choices;
mod conflicts;
mod context;
pub(crate) use choices::{ENUM_CASE_GUIDANCE, SHORT_ENUM_CASE_GUIDANCE};
mod command_words;
pub(crate) use command_words::canonical as canonical_command;
pub(crate) use command_words::cli as command_arguments;
mod decode;
pub(crate) use decode::obo_curie;
mod disease;
mod entry;
mod process_arguments;
pub(crate) mod rewrite;
pub(crate) use entry::entry_aliases;
mod errors;
mod metadata;
mod positional;
pub(crate) use positional::candidate;
mod options;
pub(crate) mod paging;
pub(crate) use options::{first_page, options, section_page};
mod recovery;
mod renamed_process_options;
mod repeated;
mod route_scope;
pub(crate) use recovery::{cell_line_name, prepared};
mod sections;
pub(crate) mod source_refusal;
mod tree;
pub(crate) use tree::Root;
mod validation;
mod words;
pub(crate) use arguments::boolean_argument;
use arguments::command_for;
use checked_request::request;
#[cfg(test)]
mod compatibility;
mod local;
mod queries;
mod query_aliases;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod reference_contract;
pub(crate) use queries::command_paths;
pub(crate) use queries::query_schema;

pub(crate) fn bundle_names() -> Vec<&'static str> {
    biomcp_query::sources::bundles()
        .map(|bundle| bundle.name())
        .collect()
}

use biomcp_query::{Action, Bundle};
use biomcp_types::{Help, ResponseBody};
use clap::{Arg, Command};
use serde_json::{Map, Value};
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Debug, Default)]
pub(crate) struct Globals {
    pub(crate) config: Option<PathBuf>,
    pub(crate) replay: Option<PathBuf>,
    pub(crate) observe: Option<PathBuf>,
    pub(crate) record: Option<PathBuf>,
    pub(crate) case_cache: Option<PathBuf>,
    pub(crate) offline: bool,
    pub(crate) fresh: bool,
    pub(crate) hosted: bool,
    /// Hosted mode's saved-work folder; each account's file sits under the account header.
    pub(crate) saved_folder: Option<PathBuf>,
    /// Set when a server call inherits the process globals; its caller cannot name their paths.
    pub(crate) served: bool,
    pub(crate) mcp_tool_mode: Option<crate::config::ToolMode>,
    pub(crate) mcp_catalog: Option<crate::config::McpCatalog>,
    pub(crate) http_max_calls: Option<std::num::NonZeroUsize>,
    pub(crate) http_max_connections: Option<std::num::NonZeroUsize>,
    pub(crate) source_pacing: Option<String>,
    pub(crate) rate_share: biomcp_fetch::RateShare,
    pub(crate) format: Option<Format>,
    pub(crate) disable_sources: Vec<String>,
    /// Top-level search row fields to keep; empty keeps whole rows.
    pub(crate) fields: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Format {
    Json,
    Md,
}
#[derive(Debug)]
pub(crate) struct Parsed {
    pub(crate) key: Option<crate::keys::Command>,
    pub(crate) housekeeping: Option<crate::housekeeping::Command>,
    pub(crate) action: Option<Action>,
    pub(crate) globals: Globals,
    pub(crate) help: Option<Vec<String>>,
    pub(crate) http: Option<(String, Vec<String>)>,
}
const ENTITY_FIRST_HELP: &str =
    "Entity-first order also runs on the command line: gene get BRAF runs get gene BRAF.";
fn global_arguments() -> Command {
    process_arguments::command().after_help(
        entry_aliases()
            .iter()
            .map(|alias| format!("{}: {}", alias.flags().join(", "), alias.description()))
            .chain(std::iter::once(ENTITY_FIRST_HELP.to_owned()))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}
/// Saved-work commands share the process options but stay out of the shared command tree,
/// so MCP and hosted discovery never offer them.
pub(crate) fn saved_parser() -> Command {
    process_arguments::case_choices(global_arguments().subcommand(crate::saved::grammar()))
}
pub(crate) fn saved(args: &[OsString]) -> Result<(Globals, clap::ArgMatches), ParseInvalid> {
    let parser = saved_parser();
    let matches = parser
        .clone()
        .try_get_matches_from(std::iter::once(OsString::from("biomcp")).chain(args.iter().cloned()))
        .map_err(|error| {
            let argument = match error.get(clap::error::ContextKind::InvalidArg) {
                Some(clap::error::ContextValue::String(argument)) => Some(argument.clone()),
                _ => None,
            };
            let usage = argument
                .as_deref()
                .filter(|_| error.kind() == clap::error::ErrorKind::UnknownArgument)
                .and_then(|spelling| {
                    let (command, path) = context::command(&parser, &error, args);
                    renamed_process_options::usage(&parser, command, &path, spelling, args)
                })
                .map(biomcp_types::UsageError::Arguments);
            ParseInvalid {
                argument,
                usage,
                ..ParseInvalid::default()
            }
        })?;
    let globals = globals(&matches)?;
    let (_, matches) = matches.subcommand().ok_or_else(ParseInvalid::default)?;
    Ok((globals, matches.clone()))
}
pub(crate) fn is_housekeeping(root: &Command, args: &[OsString]) -> bool {
    scan_command_words(root, args, true)
        .next()
        .is_some_and(crate::housekeeping::recognizes)
}

// Plain housekeeping replies, including refusals, do not depend on configuration.
pub(crate) fn plain_housekeeping(root: &Command, args: &[OsString]) -> bool {
    is_housekeeping(root, args)
        && parse(root, args)
            .ok()
            .is_none_or(|parsed| parsed.help.is_none())
}

// Root recognition must also work when global values or repetitions are invalid.
pub(crate) fn command_words<'a>(
    root: &Command,
    args: &'a [OsString],
) -> impl Iterator<Item = &'a str> {
    scan_command_words(root, args, is_housekeeping(root, args))
}

fn scan_command_words<'a>(
    globals: &Command,
    args: &'a [OsString],
    tolerate_unknown: bool,
) -> impl Iterator<Item = &'a str> {
    args.get(command_start(globals, args, tolerate_unknown)..)
        .unwrap_or_default()
        .iter()
        .filter_map(|arg| arg.to_str())
}

// The index of the first command word after leading global options.
fn command_start(globals: &Command, args: &[OsString], tolerate_unknown: bool) -> usize {
    let mut index = 0;
    while let Some(word) = args.get(index).and_then(|word| word.to_str()) {
        if word == "--" {
            index += 1;
            break;
        }
        let Some(flag) = word.strip_prefix('-') else {
            break;
        };
        let flag = flag.strip_prefix('-').unwrap_or(flag);
        let (name, inline) = flag
            .split_once('=')
            .map_or((flag, false), |(name, _)| (name, true));
        let argument = globals
            .get_arguments()
            .find(|arg| arg.get_long() == Some(name));
        if argument.is_none() && !tolerate_unknown {
            break;
        }
        let takes_value = argument.is_some_and(|arg| arg.get_action().takes_values());
        index += 1;
        if !inline
            && (takes_value
                || argument
                    .is_some_and(|argument| arguments::boolean_value(argument, args.get(index))))
        {
            index += 1;
        }
    }
    index.min(args.len())
}

/// Accept the redundant CLI output flag without changing explicit format choices,
/// saved note text, literal operands or the arguments accepted over MCP.
pub(crate) fn cli_arguments(root: &Command, mut args: Vec<OsString>) -> Vec<OsString> {
    let mut literal = false;
    let mut note = false;
    args.retain(|word| {
        if literal || std::mem::take(&mut note) {
            return true;
        }
        literal = word == "--";
        note = word == "--note";
        word != "--json"
    });
    let args = entity_first(root, args);
    sections::reader_args(root, &args, "text").unwrap_or(args)
}

/// Entity-first words of a verb-first registry command run as that command.
/// A path the parser already knows keeps its meaning, and other words are left for today's errors.
fn entity_first(root: &Command, mut args: Vec<OsString>) -> Vec<OsString> {
    let start = command_start(root, &args, false);
    let words = args
        .get(start..)
        .and_then(|rest| Some((rest.first()?.to_str()?, rest.get(1)?.to_str()?)));
    let Some((entity, verb)) = words else {
        return args;
    };
    let paths = command_paths();
    let verb_first = paths.iter().any(|path| (path.0, path.1) == (verb, entity))
        && !paths.iter().any(|path| path.1 == verb);
    let known = root
        .find_subcommand(entity)
        .is_some_and(|command| command.find_subcommand(verb).is_some());
    if verb_first && !known {
        args.swap(start, start + 1);
    }
    args
}

pub(crate) fn root() -> Result<Root, ParseInvalid> {
    let mut root = global_arguments();
    let queries = command_paths();
    for (index, &(verb, _, _)) in queries.iter().enumerate() {
        if queries
            .iter()
            .take(index)
            .any(|(prior, _, _)| *prior == verb)
        {
            continue;
        }
        let mut command = Command::new(verb).subcommand_required(true);
        for &(_, entity, id) in queries.iter().filter(|(v, _, _)| *v == verb) {
            let schema: Value =
                serde_json::from_str(crate::schema::find(id).ok_or_else(ParseInvalid::default)?)
                    .map_err(|_| ParseInvalid::default())?;
            command = command.subcommand(command_for(verb, entity, &schema)?);
        }
        root = root.subcommand(command);
    }
    root = root.subcommand(
        Command::new("sync")
            .arg(
                Arg::new("bundle")
                    .help("Local source bundle to synchronize.")
                    .default_value(Bundle::HGNC.name())
                    .value_parser(clap::builder::PossibleValuesParser::new(bundle_names())),
            )
            .arg(local::sync_file_arg())
            .arg(local::sync_xrefs_arg()),
    );
    root = root.subcommands(local::housekeeping_commands());
    root = root.subcommand(Command::new("health").after_help("Example: biomcp health --offline"));
    root = root.subcommand(
        Command::new("store")
            .subcommand_required(true)
            .subcommand(Command::new("clean").after_help("Example: biomcp store clean")),
    );
    root = root.subcommand(crate::keys::grammar());
    root = root.subcommand(local::serve_command());
    root = root.subcommand(
        Command::new("schema")
            .about("List every schema identity and description with biomcp schema, or print one schema artifact with biomcp schema ID.")
            .after_help(format!(
                concat!(
                    "JSON reply readers ignore unknown fields and unknown growable enum values within a major. ",
                    "Query schemas remain closed.\n\nExample: biomcp schema\nExample: biomcp schema {}"
                ),
                Help::SCHEMA
            ))
            .arg(
                Arg::new("artifact-id")
                    .index(1)
                    .help("Artifact ID to print; omit it to list available schemas."),
            ),
    );
    let help = local::help_command(&root);
    root = root.subcommand(help);
    Ok(Root::new(metadata::describe(
        process_arguments::case_choices(root),
    )))
}

#[derive(Debug, Default)]
pub(crate) struct ParseInvalid {
    pub(crate) argument: Option<String>,
    pub(crate) usage: Option<biomcp_types::UsageError>,
    pub(crate) prefer_argument_error: bool,
    /// The correction drops an option or replaces an explicitly requested source.
    /// Callers that must keep the original request skip it.
    pub(crate) dropped: bool,
}
pub(crate) fn parse(root: &Command, args: &[OsString]) -> Result<Parsed, ParseInvalid> {
    let args = entry::arguments(args, root);
    let args = arguments::boolean_literals(&args, root);
    let args = positional::variant_shorthand(root, &args).unwrap_or(args);
    let matches = root
        .clone()
        .try_get_matches_from(std::iter::once(OsString::from("biomcp")).chain(args.iter().cloned()))
        .map_err(|error| errors::parse_invalid(root, &error, &args))?;
    let globals = globals(&matches)?;
    let (verb, matches) = matches.subcommand().ok_or_else(ParseInvalid::default)?;
    if verb == "serve" {
        return local::serve(matches, globals);
    }
    if verb == "key" {
        return Ok(Parsed {
            key: Some(crate::keys::parse(matches)?),
            housekeeping: None,
            http: None,
            action: None,
            globals,
            help: None,
        });
    }
    if let Some(command) = local::housekeeping(verb, matches) {
        return Ok(Parsed {
            key: None,
            housekeeping: Some(command),
            action: None,
            globals,
            help: None,
            http: None,
        });
    }
    let help = entry::help_path(verb, matches)?;
    let action = if verb == "store" {
        Action::StoreClean
    } else if verb == "health" {
        Action::Health
    } else if verb == "help" {
        Action::KeyHelp(local::help_source(matches)?)
    } else if verb == "sync" {
        local::sync(matches)?
    } else {
        let (entity, matches) = matches.subcommand().ok_or_else(ParseInvalid::default)?;
        let request = request(verb, entity, matches, &globals.fields)
            .map_err(|error| paging::supplied_spelling((verb, entity), error, &args))?;
        Action::Run {
            request,
            fresh: globals.fresh,
        }
    };
    Ok(Parsed {
        key: None,
        housekeeping: None,
        http: None,
        action: Some(action),
        globals,
        help,
    })
}

// Presentation uses the same grammar without requiring valid command operands.
// On a refusal, recover process options that come after the parser stopped.
pub(crate) fn presentation(
    root: &Command,
    args: &[OsString],
) -> Option<(Option<Format>, Option<PathBuf>)> {
    let parser = root.clone().ignore_errors(true);
    let args = entry::arguments(args, &parser);
    let args = arguments::boolean_literals(&args, &parser);
    let matches = parser
        .try_get_matches_from(std::iter::once(OsString::from("biomcp")).chain(args.iter().cloned()))
        .ok()?;
    Some((
        explicit_format(&matches).or_else(|| match entry::process_value(root, &args, "format")? {
            value if value.eq_ignore_ascii_case("md") => Some(Format::Md),
            value if value.eq_ignore_ascii_case("json") => Some(Format::Json),
            _ => None,
        }),
        matches
            .get_one::<PathBuf>("config")
            .cloned()
            .or_else(|| entry::process_value(root, &args, "config").map(PathBuf::from)),
    ))
}

fn explicit_format(matches: &clap::ArgMatches) -> Option<Format> {
    matches
        .get_one::<String>("format")
        .filter(|_| matches.value_source("format") == Some(clap::parser::ValueSource::CommandLine))
        .map(|value| {
            if value == "md" {
                Format::Md
            } else {
                Format::Json
            }
        })
}

fn globals(matches: &clap::ArgMatches) -> Result<Globals, ParseInvalid> {
    let globals = Globals {
        config: matches.get_one::<PathBuf>("config").cloned(),
        disable_sources: matches
            .get_many::<String>("disable-sources")
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        fields: matches
            .get_many::<String>("fields")
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        replay: matches.get_one::<PathBuf>("replay").cloned(),
        mcp_tool_mode: None,
        mcp_catalog: None,
        observe: matches.get_one::<PathBuf>("observe").cloned(),
        record: matches.get_one::<PathBuf>("record").cloned(),
        case_cache: matches.get_one::<PathBuf>("case-cache").cloned(),
        offline: matches.get_flag("offline"),
        fresh: matches.get_flag("fresh"),
        hosted: false,
        saved_folder: None,
        served: false,
        http_max_calls: None,
        http_max_connections: None,
        source_pacing: matches.get_one::<String>("source_pacing").cloned(),
        rate_share: biomcp_fetch::RateShare::default(),
        format: explicit_format(matches),
    };
    globals.check()?;
    Ok(globals)
}

fn properties(schema: &Value) -> Result<&Map<String, Value>, ParseInvalid> {
    schema
        .get("properties")
        .and_then(Value::as_object)
        .ok_or_else(ParseInvalid::default)
}
fn arguments(matches: &clap::ArgMatches, schema: &Value) -> Result<Value, ParseInvalid> {
    let mut result = Map::new();
    for (name, property) in properties(schema)? {
        if let Some(flags) = property.get("x-cli-flags").and_then(Value::as_object) {
            for (flag, value) in flags {
                if matches.get_flag(flag) {
                    result.insert(name.clone(), value.clone());
                }
            }
            continue;
        }
        if property_type(property) == Some("boolean") {
            if matches.value_source(name) == Some(clap::parser::ValueSource::CommandLine) {
                result.insert(name.clone(), Value::Bool(matches.get_flag(name)));
            }
            continue;
        }
        let Some(values) = matches.get_many::<String>(name) else {
            continue;
        };
        let values: Vec<_> = values.cloned().collect();
        let value = if property_type(property) == Some("array") {
            Value::Array(values.into_iter().map(Value::String).collect())
        } else {
            let value = values
                .into_iter()
                .next()
                .ok_or_else(ParseInvalid::default)?;
            if property_type(property) == Some("integer") {
                Value::Number(
                    value
                        .parse::<u64>()
                        .map_err(|_| ParseInvalid::default())?
                        .into(),
                )
            } else {
                Value::String(value)
            }
        };
        result.insert(name.clone(), value);
    }
    for alias in query_aliases::declarations("", schema)
        .iter()
        .filter(|alias| alias.argument != alias.field)
    {
        if let Some(text) = matches.get_one::<String>(alias.argument) {
            result.insert(alias.field.into(), Value::String(text.clone()));
        }
    }
    words::split_sections(&mut result, schema)?;
    paging::read(matches, schema, &mut result).ok_or_else(ParseInvalid::default)?;
    choices::canonicalize(&mut result, schema);
    Ok(Value::Object(result))
}

impl Globals {
    pub(crate) fn inherit(&mut self, process: &Self) -> Result<(), ParseInvalid> {
        if self.config.is_some() || self.source_pacing.is_some() {
            return Err(ParseInvalid::default());
        }
        self.config = process.config.clone();
        self.source_pacing = process.source_pacing.clone();
        self.disable_sources.extend(process.disable_sources.clone());
        self.disable_sources.sort();
        self.disable_sources.dedup();
        self.replay = process.replay.clone();
        self.observe = process.observe.clone();
        self.record = process.record.clone();
        self.case_cache = process.case_cache.clone();
        self.fresh |= process.fresh;
        self.hosted = process.hosted;
        self.saved_folder.clone_from(&process.saved_folder);
        self.served = true;
        self.http_max_calls = process.http_max_calls;
        self.http_max_connections = process.http_max_connections;
        self.rate_share = process.rate_share;
        self.format = self.format.or(process.format);
        self.offline |= process.offline;
        self.check()
    }
    fn check(&self) -> Result<(), ParseInvalid> {
        source_refusal::check_exclusions(&self.disable_sources)?;
        if usize::from(self.replay.is_some())
            + usize::from(self.record.is_some())
            + usize::from(self.offline)
            > 1
            || self.case_cache.is_some() && self.replay.is_none() && !self.offline
        {
            Err(ParseInvalid::default())
        } else {
            Ok(())
        }
    }
}

pub(crate) fn request_arguments(
    verb: &str,
    entity: &str,
    matches: &clap::ArgMatches,
) -> Result<Value, ParseInvalid> {
    let id = command_paths()
        .iter()
        .find(|(v, e, _)| *v == verb && *e == entity)
        .map(|(_, _, id)| *id)
        .ok_or_else(ParseInvalid::default)?;
    let schema: Value =
        serde_json::from_str(crate::schema::find(id).ok_or_else(ParseInvalid::default)?)
            .map_err(|_| ParseInvalid::default())?;
    let value = arguments(matches, &schema)?;
    Ok(value)
}

fn property_type(property: &Value) -> Option<&str> {
    let kind = property.get("type")?;
    if let Some(kind) = kind.as_str() {
        return Some(kind);
    }
    let kinds = kind.as_array()?;
    let kind = kinds
        .iter()
        .filter_map(Value::as_str)
        .find(|s| *s != "null")?;
    kinds
        .iter()
        .all(|s| s.as_str().is_some_and(|s| s == kind || s == "null"))
        .then_some(kind)
}

pub(crate) fn unknown_command(
    root: &Command,
    args: &[OsString],
) -> Option<(Option<String>, Vec<String>)> {
    entry::unknown_command(args, root)
}
