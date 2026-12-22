//! Render help for the CLI and MCP with their own available commands.
use super::{Encoding, Outcome};
use biomcp_types::{Envelope, HelpQuery, Status};
use std::io;

pub(super) fn help_response(
    root: &crate::grammar::Root,
    path: Vec<String>,
    encoding: Encoding,
    args: &[std::ffi::OsString],
) -> io::Result<Outcome> {
    let mcp = matches!(encoding, Encoding::Mcp);
    let mut help = if mcp && path == ["skill", "render"] {
        crate::help::guide::mcp_skill_guide()?
    } else {
        crate::help::dispatch(root, &path)?
    };
    // MCP reaches saved work through the typed saved tool, so only the command line's root help names it.
    if !mcp && path.is_empty() {
        help.commands.push(crate::saved_help::root_help());
    }
    let docs_url = crate::help::documentation(root, &path);
    if let Some(width) = encoding.help_width() {
        let page = crate::help::plain::page(root, &path, &help, &docs_url, width)?;
        return Ok(encoding.text(page));
    }
    // --help describes the command even when a source was selected for the query.
    if !mcp
        && args
            .iter()
            .take_while(|arg| *arg != "--")
            .any(|arg| arg.to_str().and_then(|word| word.split('=').next()) == Some("--source"))
        && let [command] = help.commands.as_mut_slice()
    {
        command.description.insert_str(
            0,
            "Help covers all sources. --source filters the query only.\n",
        );
    }
    help.docs_url = Some(crate::help::documentation_reference(&docs_url));
    let reply = Envelope::new(Status::Complete, HelpQuery { command: path }, Some(help));
    encoding.encode_help(&reply, &docs_url)
}
