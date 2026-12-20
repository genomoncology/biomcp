//! Render only fixed protocol messages. Never interpret user input or source text as instructions.
use biomcp_types::ErrorMessage;

type Placement = fn(&str) -> Option<(&'static str, &'static str)>;

/// Use the same command placements as next calls. The parity runner supplies its independent map.
pub(crate) fn render(message: ErrorMessage, placement: Placement) -> String {
    use ErrorMessage as M;
    let text = match message {
        M::ArgumentSectionNotId => M::ArgumentSectionNotIdTyped.as_str(),
        M::PgxText => {
            "For CPIC gene and drug pairs, use search pgx with source cpic and either drug or gene. Read genesymbol and cpiclevel in result.items. Recommendations and guidelines require a gene."
        }
        M::FaersDrugNames => {
            "Give drug a list of literal names to search with OR. OR inside one name is not supported."
        }
        M::DiseaseJson => "MCP replies are already JSON.",
        M::DiseaseFresh => "A forced refresh is available through the biomcp tool over stdio.",
        M::McpSaved => "Use the saved tool to manage searches, lists and notes.",
        M::SchemaUsage => r#"Use biomcp with {"args":["schema"]} to list known artifact IDs."#,
        M::CacheMaintenance => {
            r#"For local maintenance use biomcp with {"args":["store","clean"]} over stdio."#
        }
        M::Drugs => {
            "The drug search has no target filter. Use get protein with section chembl for mechanisms."
        }
        _ => message.as_str(),
    };
    let text = text
        .replace("biomcp help ", "help ")
        .replace("biomcp sync ", "sync ")
        .replace("biomcp saved show", "saved (action show)")
        .replace(
            "biomcp saved delete NAME",
            "saved (action delete) with name NAME",
        );
    let rendered = routes(&text, placement);
    // Both NCI searches advertise their native name filter as the search text.
    if matches!(message, M::BiomarkerTooBroad | M::OrganizationTooBroad) {
        fields(&rendered.replace("--name", "--query"))
    } else {
        fields(&rendered)
    }
}

fn routes(text: &str, placement: Placement) -> String {
    let paths = biomcp_types::command_paths();
    let mut words = text.split_whitespace().peekable();
    let mut rendered = Vec::new();
    while let Some(word) = words.next() {
        let Some(&next) = words.peek() else {
            rendered.push(word.to_owned());
            break;
        };
        let verb = word.trim_start_matches('`');
        let entity = next.trim_end_matches(['.', ',', ';', '`']);
        if verb == "sync" && !matches!(entity, "is" | "are") {
            words.next();
            rendered.push(format!(
                r#"biomcp over stdio with {{"args":["sync","{entity}"]}}{}"#,
                next.trim_start_matches(entity)
            ));
        } else if verb == "help" && !matches!(entity, "to" | "for" | "command") {
            // The help tool takes a literal command path, including its original verb.
            words.next();
            let path = if matches!(entity, "search" | "get" | "skill") && next == entity {
                format!("{entity} {}", words.next().unwrap_or_default())
            } else {
                next.to_owned()
            };
            let name = path.trim_end_matches([';', '.']);
            rendered.push(format!(
                "help with command \"{name}\"{}",
                path.trim_start_matches(name)
            ));
        } else if paths.iter().any(|&(v, e, _)| (v, e) == (verb, entity))
            && let Some((tool, action)) = placement(&format!("{verb}_{entity}").replace('-', "_"))
        {
            words.next();
            let suffix = next.trim_start_matches(entity);
            rendered.push(format!(
                "{}{tool} (action {action}){suffix}",
                word.trim_end_matches(verb)
            ));
            if let Some(&value) = words.peek()
                && suffix.is_empty()
                && (value.starts_with('<') && value.contains('>')
                    || matches!(value, "ID" | "NAME" | "TEXT" | "MMR" | "influenza"))
            {
                rendered.push(if verb == "search" {
                    "with query".into()
                } else {
                    "with id".into()
                });
                words.next();
                rendered.push(value.to_owned());
                if words
                    .peek()
                    .is_some_and(|word| word.eq_ignore_ascii_case("<file>"))
                {
                    rendered.push("and file".into());
                } else if verb == "get"
                    && words.peek().is_some_and(|word| {
                        !word.starts_with('-') && !matches!(*word, "first" | "and")
                    })
                    && !value.ends_with([',', ';', '.'])
                {
                    rendered.push("and section".into());
                }
            }
        } else {
            rendered.push(word.to_owned());
        }
    }
    rendered.join(" ")
}

// A flag may be next to punctuation or another flag. Preserve hyphens in literal values.
fn fields(text: &str) -> String {
    let mut rendered = String::new();
    let mut parts = text.split("--");
    rendered.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let end = part
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(part.len());
        let (flag, rest) = part.split_at(end);
        rendered.push_str(&flag.replace('-', "_"));
        rendered.push_str(rest);
    }
    rendered
}
