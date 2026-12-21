//! Remove like-named elements and attributes across repeated XML records.
use super::super::Check;
use quick_xml::{
    Reader, Writer,
    events::{BytesStart, Event},
};
use std::{collections::BTreeMap, ops::Range};

pub(super) type Fields = BTreeMap<String, Vec<Edit>>;

pub(super) struct Edit {
    bytes: Range<usize>,
    replacement: Vec<u8>,
}

struct OpenElement {
    path: String,
    start: usize,
    columns: usize,
}

pub(super) fn fields(text: &str, html: bool) -> Check<Fields> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().check_end_names = !html;
    let mut result = Fields::new();
    let mut stack: Vec<OpenElement> = Vec::new();
    loop {
        let before = reader.buffer_position().try_into()?;
        let event = reader.read_event()?;
        let after = reader.buffer_position().try_into()?;
        match event {
            Event::Start(node) if html && is_void(&node) => {
                let path = element_path(&mut stack, &node);
                attributes(&mut result, &path, &node, before..after, false)?;
                delete_element(&mut result, path, before..after);
            }
            Event::Start(node) => {
                let path = element_path(&mut stack, &node);
                attributes(&mut result, &path, &node, before..after, false)?;
                stack.push(OpenElement {
                    path,
                    start: before,
                    columns: 0,
                });
            }
            Event::Empty(node) => {
                let path = element_path(&mut stack, &node);
                attributes(&mut result, &path, &node, before..after, true)?;
                if !stack.is_empty() {
                    delete_element(&mut result, path, before..after);
                }
            }
            Event::End(_) => {
                let node = stack.pop().ok_or("unmatched XML end")?;
                if !stack.is_empty() {
                    delete_element(&mut result, node.path, node.start..after);
                }
            }
            Event::Eof if stack.is_empty() => return Ok(result),
            Event::Eof => return Err("unclosed XML element".into()),
            _ => {}
        }
    }
}

fn is_void(node: &BytesStart<'_>) -> bool {
    matches!(
        node.name().as_ref(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn element_path(stack: &mut [OpenElement], node: &BytesStart<'_>) -> String {
    let name = node.name();
    let name = name.as_ref();
    let Some(parent) = stack.last_mut() else {
        return format!("/{name}");
    };
    if parent.path.ends_with("/tr") && matches!(name, "th" | "td") {
        // HTML cells are positional fields within each row.
        let index = parent.columns;
        parent.columns += 1;
        return format!("{}/{name}[{index}]", parent.path);
    }
    format!("{}/{name}", parent.path)
}

fn delete_element(fields: &mut Fields, path: String, bytes: Range<usize>) {
    fields.entry(path).or_default().push(Edit {
        bytes,
        replacement: Vec::new(),
    });
}

fn attributes(
    fields: &mut Fields,
    path: &str,
    node: &BytesStart<'_>,
    bytes: Range<usize>,
    empty: bool,
) -> Check {
    let attributes = node.attributes().collect::<Result<Vec<_>, _>>()?;
    for removed in &attributes {
        let name = removed.key.as_ref();
        let mut changed = node.to_owned();
        changed.clear_attributes();
        changed.extend_attributes(
            attributes
                .iter()
                .filter(|attr| attr.key != removed.key)
                .cloned(),
        );
        let mut encoded = Writer::new(Vec::new());
        encoded.write_event(if empty {
            Event::Empty(changed)
        } else {
            Event::Start(changed)
        })?;
        fields
            .entry(format!("{path}/@{name}"))
            .or_default()
            .push(Edit {
                bytes: bytes.clone(),
                replacement: encoded.into_inner(),
            });
    }
    Ok(())
}

pub(super) fn remove(text: &str, edits: &[Edit]) -> Check<String> {
    let mut candidate = text.as_bytes().to_vec();
    for edit in edits.iter().rev() {
        candidate.splice(edit.bytes.clone(), edit.replacement.iter().copied());
    }
    Ok(String::from_utf8(candidate)?)
}
