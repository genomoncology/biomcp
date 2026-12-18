//! Every record a next step or a correction names comes from the request or the reply.
//!
//! Models copy a suggested call exactly, so a step that carries an example ID or a schema
//! minimum, such as `--civic-profile 1`, sends them to the wrong record (1251, 1255). Each
//! word a step carries must appear on its own in the call, in BioMCP's reply outside its
//! steps, or, unless it is a bare number, in the recorded replies of a source the reply names.
//! A one- or two-digit record selector must appear in its own reply field.
//! A refusal made before any source is read names none, so an example drawn from the case's
//! recordings fails. Not checked:
//! command vocabulary the schemas list (sources, sections, kinds), label headings and
//! `--fields` names; bracketed placeholders such as `<N>`; state BioMCP mints for a
//! continuation (`MINTED`); help steps, which only name commands; and bare numbers outside
//! record selectors, which size, place or code a read (limits, offsets, pages, SEER codes)
//! rather than choose it.
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

/// Options whose value BioMCP mints for the next call: cursors, pools and snapshots.
const MINTED: &[&str] = &[
    "next_page",
    "snapshot",
    "bundle_revision",
    "civic_cursor",
    "pool",
];

/// Options whose words name the reply's own fields, which its schema defines.
const FIELD_NAMES: &[&str] = &["fields"];

/// Fail when a step in `reply` carries a value found in neither the call nor the replies.
pub(crate) fn check(
    request: &Value,
    reply: &Value,
    vocabulary: &BTreeSet<String>,
    replay: Option<&Path>,
) -> Result<(), String> {
    let mut steps = Vec::new();
    collect_steps(reply, &mut steps);
    if steps.is_empty() {
        return Ok(());
    }
    let mut known = String::new();
    text(request, false, &mut known);
    text(reply, true, &mut known);
    let mut read = BTreeSet::new();
    named_sources(reply, false, &mut read);
    let mut sources = Sources {
        known: &known,
        reply,
        replay,
        read: &read,
        recorded: None,
    };
    for step in steps {
        for (option, value) in values(step) {
            // A fill-in such as `<text>` is a placeholder by its brackets, as in `options`.
            if MINTED.contains(&option.as_str())
                || FIELD_NAMES.contains(&option.as_str())
                || value.starts_with('<') && value.ends_with('>')
                // A whole value of the call or reply, such as a DOI with a comma, is its own.
                || !short_selector(&option, &value)
                    && known.lines().any(|line| line == value.to_lowercase())
            {
                continue;
            }
            for word in value.split([' ', ',']).map(str::to_lowercase) {
                if !sources.carries(&word, &option, vocabulary) {
                    if short_selector(&option, &word) {
                        return Err(format!(
                            "short next-step selector {option:?}={word:?} has no matching reply field: {step}"
                        ));
                    }
                    return Err(format!(
                        "next step carries {word:?}, found in neither the request nor the reply: {step}"
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(in crate::runner) fn short_selector_trial() -> libtest_mimic::Trial {
    crate::runner::transcript::trial("query-validation/short-next-selectors", || {
        check_short_selectors().map_err(Into::into)
    })
}

fn check_short_selectors() -> Result<(), String> {
    use serde_json::json;

    let request = json!(["get", "variant", "BRAF V600E"]);
    let mut reply = json!({
        "result":{"profiles":[{"record":{"id":"12"},"evidence_count":2}]},
        "next":[
            {"args":["get","variant","BRAF V600E","--civic-profile","12"]},
            {"name":"variant","arguments":{"action":"get","get":{
                "id":"BRAF V600E","civic_profile":12}}}
        ]
    });
    let words = BTreeSet::new();
    check(&request, &reply, &words, None)?;
    for (step, path, wrong) in [
        (0, "/next/0/args/4", json!("2")),
        (1, "/next/1/arguments/get/civic_profile", json!(2)),
    ] {
        let correct = std::mem::replace(reply.pointer_mut(path).ok_or(path)?, wrong);
        match check(&request, &reply, &words, None) {
            Err(error) if error.contains("short next-step selector \"civic_profile\"=\"2\"") => {}
            outcome => return Err(format!("planted selector in step {step}: {outcome:?}")),
        }
        *reply.pointer_mut(path).ok_or(path)? = correct;
    }
    Ok(())
}

/// Where a step's words may come from: the call and BioMCP's reply, then the recorded
/// replies of the sources the reply names, read once and only when needed.
struct Sources<'a> {
    known: &'a str,
    reply: &'a Value,
    replay: Option<&'a Path>,
    read: &'a BTreeSet<String>,
    recorded: Option<String>,
}

impl Sources<'_> {
    /// A word is vocabulary or shown on its own, not inside a longer word (`met` is not in
    /// `metastatic`), or each of its letter and digit runs is: an ID
    /// such as `NDA213246` may join an application type and number the reply lists apart.
    fn carries(&mut self, word: &str, option: &str, vocabulary: &BTreeSet<String>) -> bool {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        if short_selector(option, word) {
            return selector_value(self.reply, option, word);
        }
        if word.is_empty()
            || vocabulary.contains(word)
            || biomcp_types::openfda_label_field(word).is_some()
        {
            return true;
        }
        if word.chars().all(|c| c.is_ascii_digit()) {
            return !selects_record(option)
                || self.known.lines().any(|line| line == word)
                || number(self.known, word)
                || number(self.recorded(), word);
        }
        // In an ID that joins letters and digits, the digits name the record and must be shown;
        // a prefix of up to three letters, such as `BLA` or `chr`, names only its kind.
        let numbered = word.chars().any(|c| c.is_ascii_digit());
        shown(self.known, word)
            || shown(self.recorded(), word)
            || runs(word).all(|run| {
                if run.chars().all(|c| c.is_ascii_digit()) {
                    number(self.known, run) || number(self.recorded(), run)
                } else {
                    let letters = run.chars().count();
                    letters < 3
                        || numbered && letters == 3
                        || spelled(self.known, run)
                        || spelled(self.recorded(), run)
                }
            })
    }

    fn recorded(&mut self) -> &str {
        let (replay, read) = (self.replay, self.read);
        self.recorded.get_or_insert_with(|| replies(replay, read))
    }
}

/// The runs of letters and of digits in a word, without the marks between them.
fn runs(word: &str) -> impl Iterator<Item = &str> {
    word.split(|c: char| !c.is_alphanumeric())
        .flat_map(|part| {
            let mut runs = Vec::new();
            let mut start = 0;
            for (at, c) in part.char_indices().skip(1) {
                let before = part.get(..at).and_then(|head| head.chars().next_back());
                if before.is_some_and(|b| b.is_ascii_digit() != c.is_ascii_digit()) {
                    runs.extend(part.get(start..at));
                    start = at;
                }
            }
            runs.extend(part.get(start..));
            runs
        })
        .filter(|run| !run.is_empty())
}

/// A positional input, its typed spelling (`query`, `input`, `id`), or an option that names
/// one record by its ID, index or profile.
fn selects_record(option: &str) -> bool {
    matches!(option, "" | "id" | "input" | "query")
        || ["_id", "_index", "_profile"]
            .iter()
            .any(|end| option.ends_with(end))
}

/// Small selectors need a whole value in the reply field that identifies that record.
fn short_selector(option: &str, word: &str) -> bool {
    (1..=2).contains(&word.len())
        && word.bytes().all(|byte| byte.is_ascii_digit())
        && selects_record(option)
}

fn selector_value(reply: &Value, option: &str, word: &str) -> bool {
    fn exact(value: &Value, word: &str) -> bool {
        match value {
            Value::Number(number) => number.as_u64().is_some_and(|n| n.to_string() == word),
            Value::String(value) => value == word,
            Value::Array(items) => items.iter().any(|item| exact(item, word)),
            _ => false,
        }
    }
    fn find(value: &Value, option: &str, word: &str) -> bool {
        match value {
            Value::Array(items) => items.iter().any(|item| find(item, option, word)),
            Value::Object(fields) => fields.iter().any(|(name, item)| {
                if name == "next" {
                    return false;
                }
                let positional = matches!(option, "" | "id" | "input" | "query")
                    && matches!(name.as_str(), "id" | "input" | "query");
                let selected = match (option, name.as_str()) {
                    ("civic_profile", "profiles" | "allele_profiles") => {
                        row_selector(item, &["/record/id", "/id"], word)
                    }
                    ("drug_index", "drugs") => item
                        .get("records")
                        .is_some_and(|rows| row_selector(rows, &["/index"], word)),
                    _ => false,
                };
                selected
                    || (positional || name == option) && exact(item, word)
                    || find(item, option, word)
            }),
            _ => false,
        }
    }
    fn row_selector(rows: &Value, paths: &[&str], word: &str) -> bool {
        rows.as_array().into_iter().flatten().any(|row| {
            paths
                .iter()
                .any(|path| row.pointer(path).is_some_and(|id| exact(id, word)))
        })
    }
    let correction = reply.get("error").is_some_and(|error| {
        error
            .get("option")
            .and_then(Value::as_str)
            .map(key)
            .as_deref()
            == Some(option)
            && error
                .get("valid_values")
                .is_some_and(|values| exact(values, word))
    });
    let site = matches!(option, "" | "id" | "input" | "query")
        && reply.get("schema").and_then(Value::as_str)
            == Some(<biomcp_types::DiseaseSites as biomcp_types::ResponseBody>::SCHEMA)
        && reply
            .pointer("/result/items")
            .is_some_and(|rows| row_selector(rows, &["/code"], word));
    correction || site || find(reply, option, word)
}

/// A number shown on its own, not as digits inside a longer number.
fn number(text: &str, digits: &str) -> bool {
    bounded(text, digits, |c| c.is_ascii_digit())
}

/// A word shown on its own, not as letters or digits inside a longer word.
fn shown(text: &str, word: &str) -> bool {
    bounded(text, word, char::is_alphanumeric)
}

/// A run of letters shown on its own, not inside a longer run of letters.
fn spelled(text: &str, letters: &str) -> bool {
    bounded(text, letters, char::is_alphabetic)
}

/// `part` occurs in `text` with no `joins` character directly before or after it.
fn bounded(text: &str, part: &str, joins: impl Fn(char) -> bool) -> bool {
    text.match_indices(part).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at + part.len()..)
            .and_then(|tail| tail.chars().next());
        [before, after]
            .into_iter()
            .all(|c| c.is_none_or(|c| !joins(c)))
    })
}

/// The sources a reply names outside its steps, lower-cased: the text under each `source`
/// or `sources` field.
fn named_sources(value: &Value, named: bool, out: &mut BTreeSet<String>) {
    match value {
        Value::String(source) if named => {
            out.insert(source.to_lowercase());
        }
        Value::Object(fields) => {
            for (name, item) in fields {
                if name != "next" {
                    named_sources(item, matches!(name.as_str(), "source" | "sources"), out);
                }
            }
        }
        Value::Array(items) => items
            .iter()
            .for_each(|item| named_sources(item, named, out)),
        _ => {}
    }
}

/// Lower-case scalars and field names, one per line, skipping steps when they are the reply's own.
fn text(value: &Value, skip_steps: bool, out: &mut String) {
    match value {
        Value::String(item) => {
            out.push_str(&item.to_lowercase());
            out.push('\n');
        }
        Value::Number(number) => {
            out.push_str(&number.to_string());
            out.push('\n');
        }
        Value::Array(items) => items.iter().for_each(|item| text(item, skip_steps, out)),
        Value::Object(fields) => {
            for (name, item) in fields {
                if !(skip_steps && name == "next") {
                    // Field names count too: `--fields` names them.
                    out.push_str(&name.to_lowercase());
                    out.push('\n');
                    text(item, skip_steps, out);
                }
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}

/// The case's recorded replies of the named sources, lower-cased. Each source records under
/// its own folder, and a source read through another endpoint under `<source>-<endpoint>`.
fn replies(replay: Option<&Path>, named: &BTreeSet<String>) -> String {
    fn read(path: &Path, out: &mut String) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
                read(&entry.path(), out);
            }
        } else if let Ok(body) = std::fs::read_to_string(path) {
            out.push_str(&body.to_lowercase());
        }
    }
    let mut out = String::new();
    for entry in replay
        .and_then(|path| std::fs::read_dir(path).ok())
        .into_iter()
        .flatten()
        .flatten()
    {
        let folder = entry.file_name().to_string_lossy().to_lowercase();
        if named.iter().any(|source| {
            folder == *source
                || folder
                    .strip_prefix(source.as_str())
                    .is_some_and(|rest| rest.starts_with('-'))
        }) {
            read(&entry.path(), &mut out);
        }
    }
    out
}

/// Every step object under a `next` field, at any depth.
fn collect_steps<'a>(value: &'a Value, steps: &mut Vec<&'a Value>) {
    match value {
        Value::Object(fields) => {
            for (name, item) in fields {
                match (name.as_str(), item) {
                    ("next", Value::Array(items)) => {
                        steps.extend(items.iter().filter(|item| item.is_object()));
                    }
                    _ => collect_steps(item, steps),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_steps(item, steps)),
        _ => {}
    }
}

/// Each value a step carries with the option it belongs to (`""` for a positional input):
/// CLI words, typed arguments other than the action, and option values that are not
/// placeholders.
fn values(step: &Value) -> Vec<(String, String)> {
    let mut values = Vec::new();
    if step.get("name").and_then(Value::as_str) == Some("help") {
        return values;
    }
    if let Some(args) = step.get("args").and_then(Value::as_array) {
        words(args, &mut values);
    }
    if let Some(arguments) = step.get("arguments") {
        scalars("", arguments, &mut values);
    }
    if let Some(options) = step.get("options").and_then(Value::as_object) {
        for (name, value) in options {
            if let Some(value) = value.as_str()
                && !(value.starts_with('<') && value.ends_with('>'))
            {
                values.push((key(name), value.to_owned()));
            }
        }
    }
    values
}

/// CLI words: global options, two command words, positional inputs, then options. A help
/// step carries no values.
fn words(args: &[Value], values: &mut Vec<(String, String)>) {
    let mut command = 0;
    let mut option = String::new();
    for word in args.iter().filter_map(Value::as_str) {
        if let Some(name) = word.strip_prefix("--") {
            match name.split_once('=') {
                Some((name, value)) => values.push((key(name), value.to_owned())),
                None => option = key(name),
            }
        } else if !option.is_empty() {
            values.push((std::mem::take(&mut option), word.to_owned()));
        } else if command < 2 {
            if word == "help" {
                values.clear();
                return;
            }
            command += 1;
        } else {
            values.push((String::new(), word.to_owned()));
        }
    }
}

fn scalars(name: &str, value: &Value, values: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => values.push((name.to_owned(), text.clone())),
        Value::Number(number) => values.push((name.to_owned(), number.to_string())),
        Value::Array(items) if name == "args" => words(items, values),
        Value::Array(items) => items.iter().for_each(|item| scalars(name, item, values)),
        Value::Object(fields) => {
            for (field, item) in fields {
                if field != "action" {
                    scalars(field, item, values);
                }
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}

fn key(option: &str) -> String {
    option.trim_start_matches('-').replace('-', "_")
}
