//! Rows of records as one Markdown table, with a clear name for each column and plain values.
use super::{
    escape::{Form, source_link},
    label, nonfinite, plain, scalar, search,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Each field's path and the parts of its cell. A list of records has no parts, since no cell
/// holds one.
type Row = BTreeMap<String, Vec<String>>;

pub(super) fn table(
    items: &[Value],
    preferred: &[&str],
    source_links: bool,
    between: &str,
    form: Form,
    out: &mut String,
) {
    if matches!(form, Form::Coded) {
        return coded(items, preferred, source_links, out);
    }
    let rows = rows(items, &[]);
    let fields: BTreeSet<_> = rows
        .iter()
        .flat_map(BTreeMap::keys)
        .map(String::as_str)
        .collect();
    let shown = first(preferred.iter().copied(), &fields);
    let names = names(&shown, &[]);
    write(&rows, &shown, &names, between, source_links, form, out);
}
/// Search rows, with one line under the table naming the fields it leaves out.
pub(super) fn search(
    items: &[Value],
    columns: &[search::Column],
    between: &str,
    form: Form,
    out: &mut String,
) {
    let every_row = rows(items, columns);
    let rows = rows(&matched(items), columns);
    let filled = |path: &str| {
        rows.iter()
            .any(|row| row.get(path).is_some_and(|parts| !parts.is_empty()))
    };
    let fields: BTreeSet<_> = every_row
        .iter()
        .flat_map(BTreeMap::keys)
        .map(String::as_str)
        .collect();
    let (mut shown, rest): (Vec<_>, Vec<_>) = first(columns.iter().map(|(path, _)| *path), &fields)
        .into_iter()
        .partition(|path| filled(path) && columns.iter().any(|(column, _)| column == path));
    let fda_link =
        columns.contains(&search::FDA_APPLICATION) && shown.contains(&search::FDA_APPLICATION.0);
    let widest = search::WIDEST + usize::from(fda_link);
    // Every field when they fit. Rows narrowed with `--fields` can hold no leading column.
    if fields.len() <= widest || shown.is_empty() {
        shown.extend(rest.iter().filter(|path| filled(path)));
    }
    shown.truncate(widest);
    // A field is not left out when a shown one of the same name holds all its values.
    let last = |path: &str| path.rsplit('/').next().map(str::to_owned);
    let repeats = |path: &str| {
        shown.iter().any(|other| {
            last(path) == last(other)
                && every_row.iter().all(|row| {
                    row.get(path)
                        .is_none_or(|parts| row.get(*other) == Some(parts))
                })
        })
    };
    let mut every = first(shown.iter().copied(), &fields);
    every.retain(|path| shown.contains(path) || !repeats(path));
    let names = names(&every, columns);
    let (heads, left) = names.split_at(shown.len());
    write(&rows, &shown, heads, between, false, form, out);
    let mut left: Vec<_> = left.iter().map(String::as_str).collect();
    let values = |row: &Row, path: &str| row.get(path).map_or(0, Vec::len);
    if every_row.iter().zip(&rows).any(|(every, row)| {
        shown
            .iter()
            .any(|path| values(every, path) > values(row, path))
    }) {
        left.push(search::MATCHED.1);
    }
    if !left.is_empty() {
        out.push_str(&format!(
            "Fields left out: {}. `--format json` shows them.\n\n",
            form.line(&left.join(", "))
        ));
    }
}
// Each item keeps only the records the search matched. An item with none marked keeps them all.
fn matched(items: &[Value]) -> Vec<Value> {
    let hit = |record: &Value| record.get("matched") == Some(&Value::Bool(true));
    let mut items = items.to_vec();
    for item in &mut items {
        if let Some(records) = item
            .get_mut(search::MATCHED.0)
            .and_then(Value::as_array_mut)
            .filter(|records| records.iter().any(hit))
        {
            records.retain(hit);
        }
    }
    items
}
// The leading paths the rows hold, then every other path by name.
fn first<'a>(leading: impl Iterator<Item = &'a str>, fields: &BTreeSet<&'a str>) -> Vec<&'a str> {
    let mut paths: Vec<_> = leading.filter(|path| fields.contains(path)).collect();
    let rest: Vec<_> = fields
        .iter()
        .copied()
        .filter(|path| !paths.contains(path))
        .collect();
    paths.extend(rest);
    paths
}

fn rows(items: &[Value], columns: &[search::Column]) -> Vec<Row> {
    items
        .iter()
        .map(|item| {
            let mut row = Row::new();
            if let Some(fields) = item.as_object() {
                cells(fields, "", columns, &mut row);
            }
            row
        })
        .collect()
}
fn cells(fields: &Map<String, Value>, prefix: &str, columns: &[search::Column], row: &mut Row) {
    for (key, value) in fields {
        let path = format!("{prefix}{key}");
        if let Some(date) = date(value) {
            let suffix = if key.ends_with("date") { "" } else { "_date" };
            add(row, format!("{path}{suffix}"), vec![date]);
        } else if let Some(parts) = parts(value) {
            if !parts.is_empty() {
                add(row, path, parts);
            }
        } else if let Some(fields) = value.as_object() {
            cells(fields, &format!("{path}/"), columns, row);
        } else {
            let each = format!("{path}/*/");
            let read = columns.iter().any(|(column, _)| column.starts_with(&each));
            for record in value.as_array().into_iter().flatten() {
                match record.as_object().filter(|_| read) {
                    Some(fields) => cells(fields, &each, columns, row),
                    None => add(row, path.clone(), Vec::new()),
                }
            }
        }
    }
}
// The records of one list share a path, and a value several of them state shows once.
fn add(row: &mut Row, path: String, parts: Vec<String>) {
    let listed = path.contains("/*/");
    let cell = row.entry(path).or_default();
    for part in parts {
        if !(listed && cell.contains(&part)) {
            cell.push(part);
        }
    }
}
/// A registry date with its qualifier, as in `2028-08-01 (estimated)`.
fn date(value: &Value) -> Option<String> {
    let fields = value.as_object()?;
    let date = parts(fields.get("date")?)?.concat();
    let mut text = date;
    for (name, field) in fields {
        match (name.as_str(), field.as_str()) {
            ("date", _) | ("kind", Some("ACTUAL")) => {}
            ("kind", Some("ESTIMATED")) => text.push_str(" (estimated)"),
            ("unlisted_kind", Some(kind)) => text.push_str(&format!(" ({kind})")),
            _ => return None,
        }
    }
    Some(text)
}
/// The parts of a value one cell can hold.
fn parts(value: &Value) -> Option<Vec<String>> {
    if nonfinite(value).is_some() {
        return Some(vec![plain(value)]);
    }
    match value {
        Value::Null => Some(Vec::new()),
        Value::Array(items) => items
            .iter()
            .map(|item| (!item.is_array() && !item.is_object()).then(|| plain(item)))
            .collect(),
        Value::Object(fields) => {
            if fields.len() == 2 && fields.get("kind").is_some_and(|kind| kind == "source_text") {
                return Some(vec![plain(fields.get("value")?)]);
            }
            // An empty list states only its total. A list says its total when it shows fewer.
            if fields.len() == 1 && fields.get("total").is_some_and(|total| total == 0) {
                return Some(Vec::new());
            }
            let mut items = parts(fields.get("items").filter(|items| items.is_array())?)?;
            let total = fields.get("total").and_then(Value::as_u64);
            if fields.len() > 1 + usize::from(total.is_some()) {
                return None;
            }
            if let Some(total) = total.filter(|total| *total > items.len() as u64) {
                match items.last_mut() {
                    Some(last) => last.push_str(&format!(" ({total} in all)")),
                    None => items.push(format!("{total} in all")),
                }
            }
            Some(items)
        }
        _ => Some(vec![plain(value)]),
    }
}

// A field's own name; where two columns would share one, its parents' names come before it.
fn names(paths: &[&str], columns: &[search::Column]) -> Vec<String> {
    let parts: Vec<Vec<_>> = paths
        .iter()
        .map(|path| path.split('/').filter(|part| *part != "*").collect())
        .collect();
    // `found_by` holds the rank each source gave, under the source's own name.
    let mut taken: Vec<_> = parts
        .iter()
        .map(|parts| 1 + usize::from(parts.iter().rev().nth(1) == Some(&"found_by")))
        .collect();
    loop {
        let names: Vec<_> = paths
            .iter()
            .zip(&parts)
            .zip(&taken)
            .map(|((path, parts), taken)| {
                columns
                    .iter()
                    .find(|(column, name)| column == path && !name.is_empty())
                    .map_or_else(
                        || {
                            name(
                                parts
                                    .get(parts.len().saturating_sub(*taken)..)
                                    .unwrap_or(parts),
                            )
                        },
                        |(_, name)| (*name).to_owned(),
                    )
            })
            .collect();
        let mut longer = false;
        for ((name, parts), taken) in names.iter().zip(&parts).zip(&mut taken) {
            if *taken < parts.len() && names.iter().filter(|other| *other == name).count() > 1 {
                *taken += 1;
                longer = true;
            }
        }
        if !longer {
            return names;
        }
    }
}
fn name(parts: &[&str]) -> String {
    const INITIALS: [&str; 7] = ["ID", "URL", "DOI", "PMID", "PMCID", "NCT", "HGNC"];
    label(&parts.join("_"))
        .split(' ')
        .map(|word| {
            INITIALS
                .into_iter()
                .find(|initials| initials.eq_ignore_ascii_case(word))
                .unwrap_or(word)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn write(
    rows: &[Row],
    paths: &[&str],
    names: &[String],
    between: &str,
    source_links: bool,
    form: Form,
    out: &mut String,
) {
    let mut line = |cells: Vec<String>| out.push_str(&format!("| {} |\n", cells.join(" | ")));
    line(names.iter().map(|name| form.line(name)).collect());
    line(vec!["---".to_owned(); names.len()]);
    for row in rows {
        line(
            paths
                .iter()
                .map(|path| {
                    let text = row
                        .get(*path)
                        .map_or_else(String::new, |cell| cell.join(between));
                    if source_links && *path == "terms_url" {
                        source_link(&text)
                    } else {
                        form.line(&text)
                    }
                })
                .collect(),
        );
    }
    out.push('\n');
}

// The `fetch` tool's text keeps every nested field as its own column and its JSON lists.
fn coded(items: &[Value], preferred: &[&str], source_links: bool, out: &mut String) {
    let form = Form::Coded;
    let mut fields = BTreeSet::new();
    for item in items {
        leaf_paths(item, "", &mut fields);
    }
    let mut columns: Vec<_> = preferred
        .iter()
        .copied()
        .filter(|k| fields.contains(*k))
        .collect();
    columns.extend(
        fields
            .iter()
            .map(String::as_str)
            .filter(|k| !preferred.contains(k)),
    );
    out.push_str("| ");
    out.push_str(
        &columns
            .iter()
            .map(|name| form.line(&label(name)))
            .collect::<Vec<_>>()
            .join(" | "),
    );
    out.push_str(" |\n| ");
    out.push_str(&vec!["---"; columns.len()].join(" | "));
    out.push_str(" |\n");
    for item in items {
        out.push_str("| ");
        out.push_str(
            &columns
                .iter()
                .map(|name| {
                    item.pointer(&format!("/{name}"))
                        .map_or_else(String::new, |value| {
                            if source_links && *name == "terms_url" {
                                source_link(value.as_str().unwrap_or_default())
                            } else {
                                scalar(value, form)
                            }
                        })
                })
                .collect::<Vec<_>>()
                .join(" | "),
        );
        out.push_str(" |\n");
    }
    out.push('\n');
}
fn leaf_paths(value: &Value, prefix: &str, fields: &mut BTreeSet<String>) {
    if nonfinite(value).is_some() {
        fields.insert(prefix.to_owned());
        return;
    }
    if let Some(object) = value.as_object().filter(|o| !o.is_empty()) {
        for (key, value) in object {
            let key = key.replace('~', "~0").replace('/', "~1");
            let path = if prefix.is_empty() {
                key
            } else {
                format!("{prefix}/{key}")
            };
            leaf_paths(value, &path, fields);
        }
    } else {
        fields.insert(prefix.to_owned());
    }
}
