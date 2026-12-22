//! The BioMCP command entry point.
mod command;
mod config;
mod exit;
mod fields;
mod grammar;
mod help;
mod housekeeping;
mod incomplete;
mod key_check;
mod key_order;
mod keys;
mod legacy;
mod mcp;
mod output;
mod paths;
mod pdf_child;
mod plain;
mod retired;
mod save;
mod saved;
mod saved_changed;
mod saved_help;
mod saved_mcp;
mod saved_note;
mod saved_words;
mod schema;
mod skill;
mod spell;
mod view;

use std::{io::IsTerminal, process::ExitCode};

fn main() -> ExitCode {
    let arguments = config::arguments();
    match pdf_child::requested(&arguments) {
        Some(limits) => pdf_child::serve(limits),
        None => run(arguments),
    }
}

fn run(mut arguments: Vec<std::ffi::OsString>) -> ExitCode {
    if let Err(status) = legacy::launch(&mut arguments) {
        return ExitCode::from(status.code());
    }
    if arguments.is_empty() {
        return exit::finish(
            output::bytes(
                b"Usage: biomcp <command> [arguments]\nRun biomcp --help for commands.\n",
            ),
            exit::Status::Success,
        );
    }
    let root = match grammar::root() {
        Ok(root) => std::sync::Arc::new(root),
        Err(_) => {
            return output::finish(
                Err(std::io::Error::other("command grammar unavailable")),
                command::Encoding::Json,
            );
        }
    };
    let args = grammar::cli_arguments(&root, arguments);
    let parsed = grammar::parse(&root, &args);
    let (format, path) = parsed.as_ref().map_or_else(
        |_| grammar::presentation(&root, &args).unwrap_or_default(),
        |parsed| (parsed.globals.format, parsed.globals.config.clone()),
    );
    if let Ok(parsed) = &parsed
        && let Some(command) = &parsed.housekeeping
    {
        let encoding = command::Encoding::from_format(format);
        return match command.render(&parsed.globals) {
            Ok(bytes) => exit::finish(output::bytes(&bytes), exit::Status::Success),
            Err(error) => output::finish(command.failure(error, encoding), encoding),
        };
    }
    let settings = std::sync::Arc::new(if grammar::plain_housekeeping(&root, &args) {
        Ok(None)
    } else {
        config::file::read_file(path.as_ref())
    });
    let encoding = command::Encoding::from_format(format.or_else(|| config::format(&settings)));
    if let Ok(parsed) = parsed
        && parsed.action.is_none()
        && parsed.key.is_none()
    {
        return start_server(parsed, &root, &settings, encoding);
    }
    if let Some(outcome) = saved::cli(&root, &settings, &args) {
        return output::finish(outcome, encoding);
    }
    output::finish(command::dispatch(&root, &settings, &args), encoding)
}

fn start_server(
    parsed: grammar::Parsed,
    root: &std::sync::Arc<grammar::Root>,
    settings: &std::sync::Arc<config::Settings>,
    encoding: command::Encoding,
) -> ExitCode {
    let globals = parsed.globals;
    if let Some((address, hosts)) = parsed.http {
        return match mcp::http::serve(&address, hosts, globals, root.clone(), settings.clone()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(mcp::http::StartError::Configuration(error)) => {
                output::finish(command::local::startup(error, encoding), encoding)
            }
            Err(mcp::http::StartError::Usage(error)) => {
                output::finish(encoding.usage(error), encoding)
            }
            Err(mcp::http::StartError::Bind) => {
                let reply = biomcp_types::ErrorEnvelope::configuration("--http".into());
                output::finish(encoding.encode(reply, exit::Status::Local), encoding)
            }
            Err(mcp::http::StartError::Local) => output::finish(
                encoding.encode(biomcp_types::ErrorEnvelope::local(), exit::Status::Local),
                encoding,
            ),
        };
    }
    let fetch = config::fetch(&globals, settings);
    if let Err(error) = &fetch
        && error.blocks_server_startup()
    {
        return output::finish(command::local::startup(error.clone(), encoding), encoding);
    }
    if std::io::stdin().is_terminal() {
        output::diagnostic(b"biomcp: waiting for MCP requests on stdin.\n");
    }
    exit::finish(
        mcp::serve(globals, fetch, root.clone(), settings.clone()),
        exit::Status::Success,
    )
}
