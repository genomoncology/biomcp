//! Error wording for a person: the terminal line and the Markdown view fill in the option and
//! the accepted values that the JSON reply keeps in fields of their own (1634).
use biomcp_types::ErrorMessage;
use serde_json::Value;

/// How many accepted values one line lists; the JSON reply holds the rest.
const LISTED: usize = 20;

/// What a command takes as its first word, and a command to copy.
pub(crate) const NEEDS: &[(&str, &str, &str)] = &[
    ("get gene", "a gene symbol or ID", "BRAF"),
    ("search gene", "a gene symbol, alias or name", "BRAF"),
    ("get variant", "a variant ID", "rs113488022"),
    ("get disease", "a disease ID", "MONDO:0005105"),
    ("get drug", "a drug name or ID", "imatinib"),
    ("get trial", "an NCT ID", "NCT02576665"),
    ("get article", "a PubMed ID, PMC ID or DOI", "22663011"),
    ("search article", "words to search for", "melanoma"),
    ("get protein", "a gene symbol or UniProt accession", "BRAF"),
    ("search protein", "words to search for", "kinase"),
    (
        "get pathway",
        "a Reactome or WikiPathways ID",
        "R-HSA-5673001",
    ),
    ("search pathway", "words to search for", "apoptosis"),
    (
        "get phenotype",
        "a Human Phenotype Ontology ID",
        "HP:0001250",
    ),
    ("search phenotype", "words to search for", "seizure"),
    ("get adverse-event", "a report ID", "10003300"),
    (
        "search adverse-event",
        "a drug, device or vaccine",
        "imatinib",
    ),
    ("get cell-line", "a cell line ID", "CVCL_2119"),
    ("search cell-line", "a cell line name", "MOLM-13"),
    ("get study", "a study ID", "brca_tcga"),
    ("search study", "words to search for", "melanoma"),
    ("search author", "an author name", "Doudna"),
    ("get gwas", "a GWAS study or association ID", "GCST000001"),
];

/// How a retired message opens, and the same opening in a whole sentence.
const REMOVED: &[(&str, &str)] = &[
    ("renamed; use: ", "BioMCP 1.0 renamed this. Use "),
    ("retired; use: ", "BioMCP 1.0 removed this. Use "),
    ("dropped; use: ", "BioMCP 1.0 removed this. Use "),
    ("use: ", "BioMCP 1.0 removed this. Use "),
    ("retired; ", "BioMCP 1.0 removed this: "),
    ("dropped; ", "BioMCP 1.0 removed this: "),
    ("dropped in 1.0", "BioMCP 1.0 removed this"),
    ("moved to ", "BioMCP 1.0 moved this to "),
];

/// The Markdown view's copy of a reply: the note a person needs first, and the filled-in error.
pub(crate) fn view(reply: &Value, out: &mut String) -> Option<Value> {
    if let Some(note) = turned_off(reply) {
        out.push_str(&note);
        out.push_str("\n\n");
    }
    let message = message(reply)?;
    let mut filled = reply.clone();
    *filled.pointer_mut("/error/message")? = message.into();
    Some(filled)
}

/// Name the sources when the caller or the configuration turned off every one a command needed.
pub(crate) fn turned_off(reply: &Value) -> Option<String> {
    if reply.get("status").and_then(Value::as_str) != Some("failed") {
        return None;
    }
    let mut names: Vec<&str> = Vec::new();
    for source in reply.get("sources")?.as_array()? {
        if source.get("reason").and_then(Value::as_str) != Some("disabled") {
            return None;
        }
        let name = source.get("source")?.as_str()?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    (!names.is_empty()).then(|| {
        format!(
            "Every source this command needs is turned off: {}. Leave out --disable-sources, \
             or change disable_sources in the config file.",
            names.join(", ")
        )
    })
}

/// End a message as a sentence.
pub(crate) fn sentence(message: &str) -> String {
    let end = if message.ends_with(['.', '!', '?']) {
        ""
    } else {
        "."
    };
    format!("{message}{end}")
}

/// The error message with the reply's own option and accepted values in place of field names.
/// None keeps the message as it is.
pub(crate) fn message(reply: &Value) -> Option<String> {
    let field = |path| reply.pointer(path).and_then(Value::as_str);
    let text = field("/error/message")?;
    let mut values = Vec::new();
    for value in strings(reply.pointer("/error/valid_values")) {
        if !values.contains(&value) {
            values.push(value);
        }
    }
    let error = Error {
        reply,
        option: field("/error/option")
            .map(|option| option.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|option| !option.is_empty() && !option.chars().any(char::is_control)),
        values,
        command: command(reply),
    };
    if field("/error/code") == Some("usage.retired") {
        return Some(error.retired(text));
    }
    let known = ErrorMessage::ALL.iter().find(|m| m.as_str() == text);
    let filled = match known {
        Some(message) => error.known(*message),
        // The one message that is not fixed names its unknown option.
        None => text
            .split_once(". Use an option listed in valid_values")
            .map(|(unknown, _)| unknown.to_owned() + &error.options()),
    };
    filled.or_else(|| error.fields(text))
}

struct Error<'a> {
    reply: &'a Value,
    option: Option<String>,
    values: Vec<&'a str>,
    command: Option<String>,
}

impl Error<'_> {
    fn known(&self, message: ErrorMessage) -> Option<String> {
        use ErrorMessage as M;
        let command = self.command.as_deref().unwrap_or("this command");
        let option = self.option.as_deref().unwrap_or("this option");
        let flag = option.starts_with('-');
        let subject = if flag { option } else { command };
        let takes = self.takes();
        Some(match message {
            M::Arguments => self.saved().unwrap_or_else(|| {
                "the command is incomplete, or part of it is not accepted".into()
            }),
            M::ArgumentMissing => self.missing(command, option, flag),
            M::ArgumentRefused => format!("{option} is missing or not accepted for this input"),
            M::ArgumentNoValue => format!("{option} needs a value{takes}"),
            M::ArgumentValue => format!("{subject} does not accept that value{takes}"),
            M::ArgumentUnknown => format!("{command} has no such option{}", self.options()),
            M::ArgumentTextUnplaced => {
                format!("{command} takes no text outside an option. Give the words to {option}")
            }
            M::ArgumentRepeated => format!("{option} was given twice. Give it once{takes}"),
            M::ArgumentCombination if self.values.len() > 1 => {
                format!("{} cannot be combined as given", self.values.join(" and "))
            }
            M::ArgumentCombination => format!("{option} cannot be combined as given"),
            M::ArgumentSectionUnknown => format!("{option} is not a section{takes}"),
            M::ArgumentSectionNotId | M::ArgumentSectionNotIdTyped => format!(
                "{option} was read as a section, and there is no such section{takes}. \
                 To read it as an ID, give it first or use --section"
            ),
            M::FieldsUnknown | M::FieldsUnsaid => {
                let unplaced = strings(self.reply.pointer("/error/unplaced"));
                let unplaced = if unplaced.is_empty() {
                    String::new()
                } else {
                    format!(". It has no place for {}", listed(&unplaced))
                };
                format!("--fields does not accept every name given{unplaced}{takes}")
            }
            _ => return None,
        })
    }

    fn missing(&self, command: &str, option: &str, flag: bool) -> String {
        if !flag && let Some((_, need, example)) = NEEDS.iter().find(|row| row.0 == command) {
            return format!("{command} needs {need}, for example: biomcp {command} {example}");
        }
        match (flag, self.choices()) {
            (true, Some(choices)) => format!("{command} needs {option} with one of {choices}"),
            (true, None) => format!("{command} needs {option}{}", self.takes()),
            (false, Some(choices)) => format!("{command} needs one of {choices}"),
            (false, None) => format!("{command} needs a value{}", self.takes()),
        }
    }

    /// The saved commands, for a word that is not one of them (`crate::saved_words`).
    fn saved(&self) -> Option<String> {
        let choices = self
            .choices()
            .filter(|_| strings(self.reply.pointer("/next/0/args")).contains(&"saved"))?;
        Some(match &self.option {
            Some(word) => {
                format!("biomcp saved {word} is not a command. The saved commands are {choices}")
            }
            None => format!("biomcp saved needs one of its commands: {choices}"),
        })
    }

    fn retired(&self, text: &str) -> String {
        // The next call holds the ID that the fixed message leaves open.
        let next = strings(self.reply.pointer("/next/0/args"));
        let text = match next.as_slice() {
            ["get", "protein", id, "chembl"] if !id.chars().any(char::is_control) => {
                shlex::try_quote(id).map_or_else(|_| text.into(), |id| text.replace("<ID>", &id))
            }
            _ => text.to_owned(),
        };
        if let Some((rest, opening)) = REMOVED
            .iter()
            .find_map(|(from, to)| Some((text.strip_prefix(from)?, to)))
        {
            return format!("{opening}{rest}");
        }
        if ["removed", "retired", "dropped", "renamed"]
            .iter()
            .any(|word| text.contains(word))
        {
            return text;
        }
        format!("BioMCP 1.0 no longer accepts this form. {}", capital(&text))
    }

    /// Any other message that names a reply field gets that field's content.
    fn fields(&self, text: &str) -> Option<String> {
        if !text.contains("error.") && !text.contains("valid_values") {
            return None;
        }
        let values = if self.values.is_empty() {
            "the list in help".into()
        } else {
            format!("this list ({})", listed(&self.values))
        };
        let count = self
            .reply
            .pointer("/error/count")
            .and_then(Value::as_u64)
            .map_or_else(String::new, |count| format!(" of {count}"));
        Some(
            text.replace(
                "error.option",
                self.option.as_deref().unwrap_or("this option"),
            )
            .replace(" in error.count", &count)
            .replace("valid_values", &values),
        )
    }

    /// Short values to choose from, rather than one description of what is accepted.
    fn choices(&self) -> Option<String> {
        let described = matches!(self.values.as_slice(), [only] if only.contains(' '));
        (!described && !self.values.is_empty()).then(|| listed(&self.values))
    }

    fn takes(&self) -> String {
        match (self.choices(), self.values.first()) {
            (Some(choices), _) => format!(". Use one of {choices}"),
            (None, Some(described)) => {
                format!(". It takes: {}", described.trim_end_matches('.'))
            }
            (None, None) => String::new(),
        }
    }

    /// The command's options, unless a next call already leads to them.
    fn options(&self) -> String {
        if self.reply.pointer("/next/0").is_some() || self.values.is_empty() {
            return String::new();
        }
        format!(". Its options are {}", listed(&self.values))
    }
}

/// The `get gene` of the command at fault, from the help page or call the reply suggests.
fn command(reply: &Value) -> Option<String> {
    let args = strings(reply.pointer("/next/0/args"));
    let words = match args.as_slice() {
        ["help", words @ ..] => words,
        words => words,
    };
    let command = words.get(..2)?.join(" ");
    biomcp_types::command_paths()
        .iter()
        .any(|(verb, entity, _)| command == format!("{verb} {entity}"))
        .then_some(command)
}

fn strings(value: Option<&Value>) -> Vec<&str> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn listed(values: &[&str]) -> String {
    let more = values.len().saturating_sub(LISTED);
    let mut text = values
        .iter()
        .take(LISTED)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    if more > 0 {
        text.push_str(&format!(" and {more} more"));
    }
    text
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}
