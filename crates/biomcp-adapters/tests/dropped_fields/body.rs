//! A source field is tested by removing it at each occurrence in the reply.
use super::Check;
use serde_json::Value;
use std::collections::BTreeSet;

#[path = "paths.rs"]
mod paths;
#[path = "table.rs"]
mod table;
#[path = "xml.rs"]
mod xml;

pub(super) enum Format {
    Json,
    JsonRows(&'static str),
    JsonText,
    JsonTextRows(&'static str),
    Csv {
        delimiter: u8,
        preamble_lines: usize,
    },
    Xml,
    Html,
}

pub(super) fn dropped(
    body: &Value,
    format: Format,
    mut unchanged: impl FnMut(Value) -> Check<bool>,
) -> Check<BTreeSet<String>> {
    let mut lost = BTreeSet::new();
    match format {
        Format::Json | Format::JsonRows(_) | Format::JsonText | Format::JsonTextRows(_) => {
            let is_text = matches!(format, Format::JsonText | Format::JsonTextRows(_));
            let document = if is_text {
                serde_json::from_str(text(body)?)?
            } else {
                body.clone()
            };
            let rows = match format {
                Format::JsonRows(pointer) | Format::JsonTextRows(pointer) => Some(
                    document
                        .pointer(pointer)
                        .and_then(Value::as_array)
                        .ok_or("recorded JSON reply has no rows")?,
                ),
                _ => document.as_array(),
            };
            if rows.is_some_and(Vec::is_empty)
                || document.as_object().is_some_and(serde_json::Map::is_empty)
            {
                return Err("recorded JSON reply has no rows".into());
            }
            let mut fields = BTreeSet::new();
            paths::paths(&document, &mut Vec::new(), &mut fields);
            if fields.is_empty() {
                return Err("recorded JSON reply has no fields".into());
            }
            for field in fields {
                let mut candidate = document.clone();
                paths::remove(&mut candidate, &field);
                if is_text {
                    candidate = Value::from(serde_json::to_string(&candidate)?);
                }
                if unchanged(candidate)? {
                    lost.insert(paths::pointer(&field));
                }
            }
        }
        Format::Csv {
            delimiter,
            preamble_lines,
        } => {
            let table = table::Table::read(text(body)?, delimiter, preamble_lines)?;
            for (index, name) in table.columns().enumerate() {
                if unchanged(Value::from(table.remove(index)?))? {
                    lost.insert(format!("/{}", name.replace('~', "~0").replace('/', "~1")));
                }
            }
        }
        Format::Xml | Format::Html => {
            let text = text(body)?;
            for (path, edits) in xml::fields(text, matches!(format, Format::Html))? {
                if unchanged(Value::from(xml::remove(text, &edits)?))? {
                    lost.insert(path);
                }
            }
        }
    }
    Ok(lost)
}

fn text(body: &Value) -> Check<&str> {
    body.as_str()
        .ok_or_else(|| "recorded text body missing".into())
}
