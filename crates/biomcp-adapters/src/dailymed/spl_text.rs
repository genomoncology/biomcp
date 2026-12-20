//! Attribute, block boundary, and text normalization helpers for HL7 SPL XML parsing.
use super::spl_parse::Parser;
use crate::openfda_label;
use biomcp_fetch::BadReply;
use quick_xml::events::BytesStart;

impl Parser {
    pub(super) fn close_section(&mut self) -> Result<(), BadReply> {
        let mut frame = self.sections.pop().ok_or(BadReply)?;
        let text = frame.text.trim();
        if let Some((start, title_end)) = frame.title {
            frame.titles.insert(
                0,
                openfda_label::SplTitle {
                    start,
                    title_end,
                    section_end: text.len(),
                },
            );
        }
        let field = frame.field.unwrap_or("spl_unclassified_section");
        let is_subsection = !self.sections.is_empty();
        if !(field == "spl_unclassified_section" && is_subsection) {
            if !text.is_empty() {
                self.doc
                    .titles
                    .entry(field.to_owned())
                    .or_default()
                    .push(frame.titles.clone());
                self.doc
                    .sections
                    .entry(field.to_owned())
                    .or_default()
                    .push(text.to_owned());
            }
            if !frame.tables.is_empty() {
                let table_field = format!("{field}_table");
                if openfda_label::HEADINGS.contains(&table_field.as_str()) {
                    self.doc
                        .sections
                        .entry(table_field)
                        .or_default()
                        .extend(frame.tables.iter().cloned());
                }
            }
        }
        if let Some(parent) = self.sections.last_mut() {
            if !text.is_empty() {
                push_newline(&mut parent.text);
                let base = parent.text.len();
                for mut title in frame.titles {
                    title.start += base;
                    title.title_end += base;
                    title.section_end += base;
                    parent.titles.push(title);
                }
                parent.text.push_str(text);
            }
            parent.tables.extend(frame.tables);
        }
        Ok(())
    }

    pub(super) fn handle_doc_header(
        &mut self,
        name: &str,
        tag: &BytesStart<'_>,
    ) -> Result<(), BadReply> {
        match name {
            "id" => {
                if let Some(root) = attr(tag, "root")? {
                    self.doc.id = Some(root.parse().map_err(|_| BadReply)?);
                }
            }
            "setId" => {
                if let Some(root) = attr(tag, "root")? {
                    self.doc.set_id = Some(root.parse().map_err(|_| BadReply)?);
                }
            }
            "versionNumber" => self.doc.version = attr(tag, "value")?,
            "effectiveTime" => self.doc.effective_time = attr(tag, "value")?,
            _ => {}
        }
        Ok(())
    }

    pub(super) fn on_block_open(&mut self, name: &str) {
        let Some(frame) = self.sections.last_mut() else {
            return;
        };
        match name {
            "title" | "paragraph" | "item" | "caption" | "tr" | "br" => {
                push_newline(&mut frame.text);
                if name == "title" && self.stack.len() == frame.depth + 1 {
                    frame.title = Some((frame.text.len(), frame.text.len()));
                }
            }
            "td" | "th" => push_space(&mut frame.text),
            _ => {}
        }
    }

    pub(super) fn on_block_close(&mut self, name: &str) {
        let Some(frame) = self.sections.last_mut() else {
            return;
        };
        if name == "title"
            && self.stack.len() == frame.depth + 1
            && let Some((_, end)) = &mut frame.title
        {
            *end = frame.text.trim_end().len();
        }
        if matches!(name, "title" | "paragraph" | "item" | "caption" | "tr") {
            push_newline(&mut frame.text);
        }
    }

    pub(super) fn on_text(&mut self, raw: &str) {
        if self.capture_target.is_some() {
            self.capture_buf.push_str(raw);
        }
        let Some(frame) = self.sections.last_mut() else {
            return;
        };
        let in_title = self.stack.last().is_some_and(|tag| tag == "title");
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if !raw.is_empty() && !frame.text.ends_with([' ', '\n']) {
                frame.text.push(' ');
            }
            return;
        }
        if raw.starts_with(char::is_whitespace) && !frame.text.is_empty() {
            push_space(&mut frame.text);
        }
        if in_title {
            frame.text.push_str(&collapse_spaces(raw));
        } else {
            append_normalized(&mut frame.text, raw);
        }
        if raw.ends_with(char::is_whitespace) {
            push_space(&mut frame.text);
        }
    }
}

pub(super) fn local_name(raw: &str) -> &str {
    raw.rsplit_once(':').map_or(raw, |(_, name)| name)
}

pub(super) fn attr(tag: &BytesStart<'_>, key: &str) -> Result<Option<String>, BadReply> {
    for attribute in tag.attributes() {
        let attribute = attribute.map_err(|_| BadReply)?;
        if local_name(attribute.key.as_ref()) == key {
            let value = attribute
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|_| BadReply)?
                .into_owned();
            if !value.is_empty() {
                return Ok(Some(value));
            }
        }
    }
    Ok(None)
}

pub(super) fn push_unique(list: &mut Vec<String>, value: String) {
    let trimmed = value.trim();
    if !trimmed.is_empty() && !list.iter().any(|seen| seen == trimmed) {
        list.push(trimmed.to_owned());
    }
}

pub(super) fn push_newline(buf: &mut String) {
    while buf.ends_with(' ') {
        buf.pop();
    }
    if !buf.is_empty() && !buf.ends_with('\n') {
        buf.push('\n');
    }
}

pub(super) fn push_space(buf: &mut String) {
    if !buf.is_empty() && !buf.ends_with([' ', '\n']) {
        buf.push(' ');
    }
}

pub(super) fn collapse_spaces(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn append_normalized(buf: &mut String, raw: &str) {
    let mut prev_space = buf.ends_with([' ', '\n']) || buf.is_empty();
    for ch in raw.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                buf.push(' ');
                prev_space = true;
            }
        } else {
            buf.push(ch);
            prev_space = false;
        }
    }
}
