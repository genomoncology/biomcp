//! One structural view of serialized JSON and its schema presentation hints.
mod article;
mod cell_line;
mod escape;
mod help;
mod hints;
mod marks;
pub(crate) mod protein;
mod search;
mod table;
#[cfg(test)]
mod tests;
use biomcp_types::{Help, ResponseBody};
use escape::{Form, source_link};
use serde_json::Value;
use std::io;
use table::table;

/// The Markdown page a person reads.
pub(crate) fn markdown(value: &Value) -> io::Result<Vec<u8>> {
    write(value, Form::Page)
}
/// The same page with every source character coded, for the `fetch` tool to decode.
pub(crate) fn coded(value: &Value) -> io::Result<Vec<u8>> {
    write(value, Form::Coded)
}
fn write(value: &Value, form: Form) -> io::Result<Vec<u8>> {
    let value = &arranged(value, form);
    let identity = schema_id(value);
    let schema: Value = crate::schema::find(identity)
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or(Value::Null);
    let hint = hints::find(identity);
    let mut out = String::new();
    let filled = crate::plain::view(value, &mut out);
    let value = filled.as_ref().unwrap_or(value);
    if let Some(note) = protein::note(value) {
        out.push_str(note);
        out.push_str("\n\n");
    }
    opened(value, form, &mut out);
    if value.get("status").and_then(Value::as_str) == Some("absent")
        && !value
            .pointer("/result/population")
            .and_then(|population| population.get("record"))
            .is_some_and(gnomad_lookup)
    {
        for source in value
            .get("sources")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if source.get("state").and_then(Value::as_str) == Some("ok") {
                no_data(&source["source"], None, form, &mut out);
            }
        }
    }
    for source in value
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for notice in source
            .get("notices")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if notice.get("kind").and_then(Value::as_str) == Some("litvar-rsid-hint") {
                out.push_str(&form.block(&plain(&notice["message"])));
                out.push_str("\n\n");
            }
            if notice.get("kind").and_then(Value::as_str) == Some("pubmed-warning") {
                out.push_str("**PubMed warning ");
                out.push_str(&scalar(&notice["name"], form));
                out.push_str(":** ");
                out.push_str(&form.labelled(&plain(&notice["phrases"])));
                out.push_str("\n\n");
            } else if notice.get("kind").and_then(Value::as_str) == Some("not-found-words") {
                out.push_str("**PubMed dropped supplied words:** ");
                out.push_str(&form.labelled(&plain(&notice["words"])));
                out.push_str("\n\n");
            }
        }
    }
    if value.get("error").is_some() {
        out.push_str("# Error\n\n");
    }
    let view = View {
        root: &schema,
        hint,
        source_links: false,
        search: search::columns(identity).filter(|_| matches!(form, Form::Page)),
        between: search::between(identity),
        reader_marks: matches!(form, Form::Page) && marks::written_by_reader(identity),
        form,
    };
    if identity == Help::SCHEMA {
        help::render(value, &mut out);
    } else {
        view.object(value, &schema, 2, &mut out);
    }
    Ok(out.into_bytes())
}
/// Put first which disease a name opened, and why. The reply states it on the source that settled
/// it, after a result that can run to pages (1665).
fn opened(reply: &Value, form: Form, out: &mut String) {
    let notices = reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .filter(|_| schema_id(reply).starts_with("biomcp.disease-"));
    let opened = |message: &&Value| {
        message
            .as_str()
            .is_some_and(|text| text.starts_with("Opened "))
    };
    if let Some(message) = notices
        .into_iter()
        .flatten()
        .filter_map(|notice| notice.get("message"))
        .find(opened)
    {
        out.push_str(&form.block(&plain(message)));
        out.push_str("\n\n");
    }
}

fn schema_id(value: &Value) -> &str {
    value
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default()
}
// The reply in reading order. The `fetch` tool's text and help keep their own.
fn arranged(value: &Value, form: Form) -> Value {
    let mut value = crate::key_order::sorted(value);
    if matches!(form, Form::Page) && schema_id(&value) != Help::SCHEMA {
        crate::key_order::answer_first(&mut value);
    }
    cell_line::capped(schema_id(&value), &value).unwrap_or(value)
}
struct View<'a> {
    root: &'a Value,
    hint: Option<&'a hints::Hint>,
    source_links: bool,
    /// The leading columns of the search rows this part of the reply holds.
    search: Option<&'static [search::Column]>,
    /// What stands between the values one table cell holds.
    between: &'static str,
    /// Markdown fields hold the article reader's marks, which a page leaves out.
    reader_marks: bool,
    form: Form,
}
impl View<'_> {
    fn object(&self, value: &Value, schema: &Value, depth: usize, out: &mut String) {
        let Some(fields) = value.as_object() else {
            return;
        };
        let form = self.form;
        state_note(value, form, out);
        let arm_section = fields
            .get("arms")
            .and_then(Value::as_array)
            .zip(eligibility_arm_schema(schema, self.root));
        for (name, value) in fields {
            // The coordinate note already leads the text as prose.
            if name == "schema"
                || name == "coordinate_note"
                || (name == "arms" && arm_section.is_some())
                || (name == "query"
                    && (value.is_null()
                        || value.as_object().is_some_and(serde_json::Map::is_empty)))
            {
                continue;
            }
            let node = property(schema, name, self.root).unwrap_or(&Value::Null);
            if value.as_array().is_some_and(Vec::is_empty) && node.get("default") == Some(value) {
                continue;
            }
            if (value.is_object() || value.is_array()) && nonfinite(value).is_none() {
                heading(name, depth, form, out);
                if typed_step(value, node, self.root, form, out) {
                    continue;
                } else if name == "next" {
                    steps(value, node, self.root, form, out);
                } else if !(name == "parts"
                    && self
                        .hint
                        .is_some_and(|hint| hint.schema == biomcp_types::ArticleCards::SCHEMA)
                    && article::parts(value, form, out))
                {
                    View {
                        source_links: depth == 2 && name == "sources",
                        search: self.search.filter(|_| {
                            matches!((depth, name.as_str()), (2, "result") | (3, "items"))
                        }),
                        ..*self
                    }
                    .render(value, node, depth + 1, out);
                }
            } else {
                let text = if self.source_links && name == "terms_url" {
                    source_link(value.as_str().unwrap_or_default())
                } else if self.reader_marks && contains_markdown(node, self.root) {
                    form.labelled(&marks::words(&plain(value)))
                } else {
                    form.labelled(&plain(value))
                };
                out.push_str(&format!("**{}:** {text}\n\n", form.line(name)));
            }
        }
        if let Some((arms, item_schema)) = arm_section {
            self.eligibility_arms(arms, item_schema, depth, out);
        }
    }

    fn eligibility_arms(
        &self,
        arms: &[Value],
        item_schema: &Value,
        depth: usize,
        out: &mut String,
    ) {
        let depth = depth.min(4);
        heading("arms", depth, self.form, out);
        for arm in arms {
            let mut criteria = arm.clone();
            let title = criteria
                .as_object_mut()
                .and_then(|fields| fields.remove("heading"));
            if let Some(title) = title.as_ref().and_then(Value::as_str) {
                let title = self.form.line(title);
                out.push_str(&format!("{} {title}\n\n", "#".repeat(depth + 1)));
            }
            self.object(&criteria, item_schema, depth + 2, out);
        }
    }

    fn render(&self, value: &Value, schema: &Value, depth: usize, out: &mut String) {
        match value {
            Value::Object(_) => self.object(value, schema, depth, out),
            Value::Array(items) => self.array(items, schema, depth, out),
            _ => {
                out.push_str(&self.form.block(&plain(value)));
                out.push_str("\n\n");
            }
        }
    }
    fn array(&self, items: &[Value], schema: &Value, depth: usize, out: &mut String) {
        let item_schema = member(schema, "items", self.root).unwrap_or(&Value::Null);
        if !items.is_empty()
            && items
                .iter()
                .all(|value| projected_step(value, item_schema, self.root))
        {
            for item in items {
                typed_step(item, item_schema, self.root, self.form, out);
            }
            return;
        }
        if items.is_empty() {
            out.push_str("None\n\n");
            return;
        }
        if let Some(columns) = self.search.filter(|_| items.iter().all(Value::is_object)) {
            for item in items {
                table_notes(item, self.form, out);
            }
            table::search(items, columns, self.between, self.form, out);
        } else if let Some(hint) = self.hint.filter(|h| !h.title.is_empty())
            && items.iter().any(|item| item.pointer(hint.title).is_some())
        {
            for item in items {
                let title = item.pointer(hint.title).or_else(|| item.get("input"));
                let title = title.map_or_else(String::new, |title| scalar(title, self.form));
                out.push_str(&format!("# {title}\n\n"));
                self.object(item, item_schema, depth, out);
            }
        } else if items.iter().all(Value::is_object)
            && !items.iter().any(nested_records)
            && !contains_markdown(item_schema, self.root)
        {
            for item in items {
                table_notes(item, self.form, out);
            }
            table(
                items,
                self.hint.map_or(&[], |h| h.columns),
                self.source_links,
                self.between,
                self.form,
                out,
            );
        } else {
            for item in items {
                if item.is_object() {
                    self.object(item, item_schema, depth, out);
                } else {
                    // Later lines line up with the first, so they stay in the item.
                    let text = self.form.block(&plain(item)).replace('\n', "\n  ");
                    out.push_str(&format!("- {text}\n"));
                }
            }
            out.push('\n');
        }
    }
}
// Tables flatten nested objects, so visit their source states before flattening.
fn table_notes(value: &Value, form: Form, out: &mut String) {
    state_note(value, form, out);
    if let Some(fields) = value.as_object() {
        for field in fields.values().filter(|field| field.is_object()) {
            table_notes(field, form, out);
        }
    }
}
fn gnomad_lookup(record: &Value) -> bool {
    record.get("namespace").and_then(Value::as_str)
        == Some(biomcp_query::sources::GNOMAD_VARIANT_DATASET)
}

// An empty answer names what the source was asked, so it does not read as a failed join.
fn no_data(source: &Value, record: Option<&Value>, form: Form, out: &mut String) {
    let scalar = |value: &Value| scalar(value, form);
    if source.as_str() == Some("gnomad")
        && let Some(record) = record.filter(|record| gnomad_lookup(record))
    {
        out.push_str(&format!(
            "gnomad found no variant record for {} in {}.\n\n",
            scalar(&record["id"]),
            scalar(&record["namespace"]),
        ));
        return;
    }
    let asked = record
        .and_then(|record| record.get("id"))
        .map(|id| {
            match record
                .and_then(|r| r.get("namespace"))
                .and_then(Value::as_str)
            {
                Some(namespace) if namespace != "unknown" => {
                    format!(" for {}:{}", form.line(namespace), scalar(id))
                }
                _ => format!(" for {}", scalar(id)),
            }
        })
        .unwrap_or_default();
    out.push_str(&format!("{} returned no data{asked}.\n\n", scalar(source)));
}
fn state_note(value: &Value, form: Form, out: &mut String) {
    let scalar = |value: &Value| scalar(value, form);
    let Some(source) = value.get("source").filter(|source| source.is_string()) else {
        return;
    };
    match value.get("state").and_then(Value::as_str) {
        Some("empty") => no_data(source, value.get("record"), form, out),
        Some("unavailable" | "failed") => {
            if let Some(reason) = value.get("reason") {
                if reason.as_str() == Some("out-of-scope") {
                    out.push_str(&format!(
                        "This variant class is out of scope for the {} lookup.\n\n",
                        scalar(source)
                    ));
                    return;
                }
                out.push_str(&format!(
                    "{} failed (reason: {}); resolve this reason and retry the request.\n\n",
                    scalar(source),
                    scalar(reason)
                ));
            }
        }
        _ => {}
    }
}
fn eligibility_arm_schema<'a>(node: &'a Value, root: &'a Value) -> Option<&'a Value> {
    let item = member(property(node, "arms", root)?, "items", root)?;
    (item.get("$ref").and_then(Value::as_str) == Some("#/$defs/Reply_TrialEligibilityArm"))
        .then_some(item)
}

fn heading(name: &str, depth: usize, form: Form, out: &mut String) {
    out.push_str(&format!(
        "{} {}\n\n",
        "#".repeat(depth.min(6)),
        form.line(&label(name))
    ));
}
fn label(name: &str) -> String {
    let name = name.rsplit('/').next().unwrap_or(name).replace('_', " ");
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}
// A value in a table cell, heading or label, on one line.
fn scalar(value: &Value, form: Form) -> String {
    form.line(&plain(value))
}
fn plain(value: &Value) -> String {
    nonfinite(value)
        .or_else(|| value.as_str())
        .map_or_else(|| value.to_string(), str::to_owned)
}
// The native scalar union has exactly one field. Do not reinterpret source metadata objects.
fn nonfinite(value: &Value) -> Option<&'static str> {
    let object = value.as_object().filter(|object| object.len() == 1)?;
    match object.get("kind")?.as_str()? {
        "nan" => Some("NaN"),
        "positive-infinity" => Some("+Inf"),
        "negative-infinity" => Some("-Inf"),
        _ => None,
    }
}
// Nested record collections need their own headings and tables, rather than
// escaped JSON inside one cell of their parent's table.
fn nested_records(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.values().any(nested_records),
        Value::Array(items) => items.iter().any(|item| item.is_object() || item.is_array()),
        _ => false,
    }
}
// Fenced command text retains shell syntax while making terminal controls visible.
fn controls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if escape::control(ch) {
            out.push_str(&escape::visible(ch));
        } else {
            out.push(ch);
        }
    }
    out
}
fn projected_step(value: &Value, schema: &Value, root: &Value) -> bool {
    value.get("name").is_some()
        && value.get("arguments").is_some()
        && crate::schema::steps::paths(root, schema, value)
            .iter()
            .any(String::is_empty)
}
fn typed_step(value: &Value, schema: &Value, root: &Value, form: Form, out: &mut String) -> bool {
    if !projected_step(value, schema, root) {
        return false;
    }
    if let Some(kind) = value.get("kind") {
        out.push_str(&format!("**{}:**\n\n", scalar(kind, form)));
    }
    let call = serde_json::json!({"name":value["name"],"arguments":value["arguments"]}).to_string();
    let longest = call.split(|ch| ch != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    out.push_str(&format!("{fence}json\n{call}\n{fence}\n\n"));
    true
}

fn steps(value: &Value, schema: &Value, root: &Value, form: Form, out: &mut String) {
    let item = member(schema, "items", root).unwrap_or(schema);
    for step in value.as_array().into_iter().flatten() {
        if typed_step(step, item, root, form, out) {
            continue;
        }
        let Some(args) = step.get("args").and_then(Value::as_array) else {
            continue;
        };
        if let Some(kind) = step.get("kind") {
            out.push_str(&format!("**{}:**\n\n", scalar(kind, form)));
        }
        let args = args
            .iter()
            .filter_map(Value::as_str)
            .map(controls)
            .map(|arg| {
                if arg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_./:-".contains(c))
                    && !arg.is_empty()
                {
                    arg
                } else {
                    format!("'{}'", arg.replace('\'', "'\\''"))
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let longest = args.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(3.max(longest + 1));
        out.push_str(&format!("{fence}sh\nbiomcp {args}\n{fence}\n\n"));
        if let Some(options) = step
            .get("options")
            .and_then(Value::as_object)
            .filter(|options| !options.is_empty())
        {
            let listed = options
                .iter()
                .map(|(name, form)| {
                    let text = format!("{name} {}", form.as_str().unwrap_or_default());
                    format!("`{}`", controls(&text).replace('`', "'"))
                })
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("Options to add: {listed}\n\n"));
        }
    }
}
fn resolve<'a>(node: &'a Value, root: &'a Value) -> &'a Value {
    node.get("$ref")
        .and_then(Value::as_str)
        .and_then(|r| r.strip_prefix('#'))
        .and_then(|p| root.pointer(p))
        .map_or(node, |v| resolve(v, root))
}
fn member<'a>(node: &'a Value, name: &str, root: &'a Value) -> Option<&'a Value> {
    let node = resolve(node, root);
    node.get(name).or_else(|| {
        ["anyOf", "oneOf"]
            .into_iter()
            .filter_map(|k| node.get(k).and_then(Value::as_array))
            .flatten()
            .find_map(|n| member(n, name, root))
    })
}
fn alternatives(node: &Value) -> impl Iterator<Item = &Value> {
    ["anyOf", "oneOf"]
        .into_iter()
        .filter_map(|key| node.get(key).and_then(Value::as_array))
        .flatten()
}
fn property<'a>(node: &'a Value, name: &str, root: &'a Value) -> Option<&'a Value> {
    let node = resolve(node, root);
    node.get("properties")
        .and_then(|properties| properties.get(name))
        .or_else(|| alternatives(node).find_map(|branch| property(branch, name, root)))
}
fn contains_markdown(node: &Value, root: &Value) -> bool {
    markdown_in_graph(node, root, &mut Vec::new())
}
// Recursive schema definitions describe finite response values. Visit each schema
// node once so presentation discovery also terminates on recursive definitions.
fn markdown_in_graph<'a>(node: &'a Value, root: &'a Value, seen: &mut Vec<&'a Value>) -> bool {
    let node = resolve(node, root);
    if seen.iter().any(|previous| std::ptr::eq(*previous, node)) {
        return false;
    }
    seen.push(node);
    node.get("format").and_then(Value::as_str) == Some("markdown")
        || node
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|properties| {
                properties
                    // Present trial arm rows already select block layout as nested records.
                    .iter()
                    .filter(|(key, _)| key.as_str() != "matched_arms")
                    .any(|(_, p)| markdown_in_graph(p, root, seen))
            })
        || node
            .get("items")
            .is_some_and(|item| markdown_in_graph(item, root, seen))
        || alternatives(node).any(|branch| markdown_in_graph(branch, root, seen))
}
