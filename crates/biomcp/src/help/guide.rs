//! On-request guide kept out of the first read: commands by question and worked examples.
use biomcp_types::{Help, HelpCommand};
use serde_json::Value;
use std::io;

const QUESTIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/question-map.txt"));

/// `help questions`: every command under the tool that serves it, with what it answers.
pub(super) fn questions() -> Help {
    Help::new(vec![super::topic("questions", QUESTIONS.into())])
}

/// `help examples`: each use case's first call as a CLI command and the derived typed call.
pub(super) fn examples(root: &crate::grammar::Root) -> io::Result<Help> {
    Ok(Help::new(vec![super::topic(
        "examples",
        lines(root, None)?,
    )]))
}

/// The page that opens `help ENTITY` for an entity tool: its question line and its examples.
pub(super) fn tool_page(
    root: &crate::grammar::Root,
    entity: &str,
) -> io::Result<Option<HelpCommand>> {
    let tool = entity.replace('-', "_");
    let Some(question) = QUESTIONS
        .lines()
        .find(|line| line.starts_with(&format!("- {tool} (")))
    else {
        return Ok(None);
    };
    let examples = lines(root, Some(&tool))?;
    let mut text = question.trim_start_matches("- ").to_owned();
    if !examples.is_empty() {
        text.push_str("\nWorked examples:\n");
        text.push_str(&examples);
    }
    if tool == "variant" {
        text.push_str(
            "\nGene and protein get queries default to GRCh38. COSMIC and CADD predictions use the resolved allele's GRCh37 representation.",
        );
    }
    if tool == "study" {
        text.push('\n');
        text.push_str(biomcp_query::route_scope::GWAS);
    }
    for route in super::source_routes::ROUTES
        .iter()
        .filter(|route| route.entity == tool)
    {
        text.push_str(&format!("\n- `biomcp {}`. {}", route.cli, route.note));
    }
    Ok(Some(super::topic(entity, text)))
}

/// Each use case's title and first command, for a reader who types commands.
pub(super) fn worked(root: &crate::grammar::Root) -> io::Result<Vec<(String, String)>> {
    let mut rows = Vec::new();
    for (example, _) in crate::mcp::example_calls(root)? {
        let field = |key: &str| example.get(key).and_then(Value::as_str).unwrap_or_default();
        rows.push((field("title").to_owned(), field("command").to_owned()));
    }
    Ok(rows)
}

fn lines(root: &crate::grammar::Root, tool: Option<&str>) -> io::Result<String> {
    let mut lines = Vec::new();
    for (example, call) in crate::mcp::example_calls(root)? {
        let field = |key: &str| example.get(key).and_then(Value::as_str).unwrap_or_default();
        let typed = call
            .as_ref()
            .and_then(|call| Some((call.get("name")?.as_str()?, call.get("arguments")?)));
        if tool.is_some_and(|tool| typed.is_none_or(|(name, _)| name != tool)) {
            continue;
        }
        let typed = typed.map_or_else(
            || "no typed call".to_owned(),
            |(name, arguments)| format!("{name} {arguments}"),
        );
        lines.push(format!(
            "- {} ({}): biomcp {} | {typed}",
            field("title"),
            field("name"),
            field("command")
        ));
    }
    Ok(lines.join("\n"))
}

pub(crate) fn mcp_skill_guide() -> io::Result<Help> {
    let guide = crate::skill::Skill::Overview.render()?;
    let mut command = super::topic("skill", guide.trim_end().into());
    command.command.push("render".into());
    Ok(Help::new(vec![command]))
}
