//! Bounded HL7 SPL XML parser feeding DailyMed label sections and product identity fields.
use super::{
    loinc,
    spl::{MAX_BYTES, SplDocument},
    spl_text::{attr, collapse_spaces, local_name, push_newline, push_unique},
};
use crate::openfda_label;
use biomcp_fetch::BadReply;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

const MAX_NODES: usize = 200_000;
const MAX_DEPTH: usize = 64;
const NDC_OID: &str = "2.16.840.1.113883.6.69";
const PRODUCT_DATA_CODE: &str = "48780-1";

pub(super) struct SectionFrame {
    pub(super) depth: usize,
    pub(super) field: Option<&'static str>,
    pub(super) is_product_data: bool,
    pub(super) text: String,
    pub(super) tables: Vec<String>,
}

#[derive(Default)]
pub(super) struct Parser {
    pub(super) doc: SplDocument,
    pub(super) stack: Vec<String>,
    pub(super) sections: Vec<SectionFrame>,
    table_start: Option<(usize, usize)>,
    pub(super) capture_target: Option<CaptureTarget>,
    pub(super) capture_buf: String,
    part_depth: usize,
    root_seen: bool,
    nodes: usize,
}

#[derive(Clone, Copy)]
pub(super) enum CaptureTarget {
    Brand,
    Generic,
}

pub(super) fn decode(xml: &str) -> Result<SplDocument, BadReply> {
    if xml.len() as u64 > MAX_BYTES {
        return Err(BadReply);
    }
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let mut reader = Reader::from_str(xml);
    reader.config_mut().enable_all_checks(true);
    let mut parser = Parser::default();
    loop {
        let start_pos = reader.buffer_position() as usize;
        match reader.read_event().map_err(|_| BadReply)? {
            Event::Start(tag) => parser.on_open(&tag, start_pos, false)?,
            Event::Empty(tag) => parser.on_open(&tag, start_pos, true)?,
            Event::End(tag) => {
                let end_pos = reader.buffer_position() as usize;
                let end_name = tag.name();
                parser.on_close(local_name(end_name.as_ref()), xml, end_pos)?;
            }
            Event::Text(text) => parser.on_text(text.as_ref()),
            Event::CData(text) => parser.on_text(text.as_ref()),
            Event::GeneralRef(entity) => {
                if let Some(ch) = entity.resolve_char_ref().map_err(|_| BadReply)? {
                    let mut buf = [0u8; 4];
                    parser.on_text(ch.encode_utf8(&mut buf));
                } else {
                    let resolved = quick_xml::escape::resolve_predefined_entity(entity.as_ref())
                        .ok_or(BadReply)?;
                    parser.on_text(resolved);
                }
            }
            Event::DocType(_) => return Err(BadReply),
            Event::Eof => {
                return if parser.root_seen && parser.stack.is_empty() {
                    Ok(parser.doc)
                } else {
                    Err(BadReply)
                };
            }
            _ => {}
        }
    }
}

impl Parser {
    fn on_open(
        &mut self,
        tag: &BytesStart<'_>,
        start_pos: usize,
        empty: bool,
    ) -> Result<(), BadReply> {
        self.nodes += 1;
        if self.nodes > MAX_NODES || self.stack.len() >= MAX_DEPTH {
            return Err(BadReply);
        }
        let tag_name = tag.name();
        let name = local_name(tag_name.as_ref());
        if self.stack.is_empty() {
            if self.root_seen || name != "document" {
                return Err(BadReply);
            }
            self.root_seen = true;
        }
        let depth = self.stack.len();
        self.handle_metadata_open(name, depth, tag)?;
        if name == "section" {
            self.sections.push(SectionFrame {
                depth,
                field: None,
                is_product_data: false,
                text: String::new(),
                tables: Vec::new(),
            });
        } else if name == "table" && self.table_start.is_none() && !self.sections.is_empty() {
            self.table_start = Some((start_pos, depth));
        } else if name == "part" && self.in_product_data() {
            self.part_depth += 1;
        }
        self.on_block_open(name);
        if empty {
            if name == "section" {
                self.close_section()?;
            } else if name == "table"
                && let Some((_, d)) = self.table_start
                && d == depth
            {
                self.table_start = None;
            } else if name == "part" && self.in_product_data() {
                self.part_depth = self.part_depth.saturating_sub(1);
            }
        } else {
            self.stack.push(name.to_owned());
            self.maybe_start_capture(name);
        }
        Ok(())
    }

    fn handle_metadata_open(
        &mut self,
        name: &str,
        depth: usize,
        tag: &BytesStart<'_>,
    ) -> Result<(), BadReply> {
        if depth == 1 {
            return self.handle_doc_header(name, tag);
        }
        if name == "code"
            && let Some(frame) = self.sections.last_mut()
            && depth == frame.depth + 1
            && let Some(code) = attr(tag, "code")?
        {
            frame.field = loinc::heading(&code);
            frame.is_product_data = code == PRODUCT_DATA_CODE;
            return Ok(());
        }
        if !self.in_product_data() {
            return Ok(());
        }
        let parent = self.stack.last().map(String::as_str);
        match (parent, name) {
            (Some("approval"), "id") => {
                if let Some(ext) = attr(tag, "extension")? {
                    push_unique(&mut self.doc.application_numbers, ext);
                }
            }
            (_, "routeCode") => {
                if let Some(route) = attr(tag, "displayName")? {
                    push_unique(&mut self.doc.routes, route);
                }
            }
            (Some("definingMaterialKind"), "code") => {
                if attr(tag, "codeSystem")?.as_deref() == Some(NDC_OID)
                    && let Some(ndc) = attr(tag, "code")?
                {
                    push_unique(&mut self.doc.original_packager_ndcs, ndc);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn maybe_start_capture(&mut self, name: &str) {
        if name != "name" || !self.in_product_data() || self.part_depth != 0 {
            return;
        }
        let len = self.stack.len();
        if len >= 3 {
            let parent = self.stack.get(len - 2).map(String::as_str);
            let grandparent = self.stack.get(len - 3).map(String::as_str);
            if matches!(
                (grandparent, parent),
                (
                    Some("manufacturedProduct"),
                    Some("manufacturedProduct" | "manufacturedMedicine")
                )
            ) {
                self.capture_target = Some(CaptureTarget::Brand);
                self.capture_buf.clear();
            } else if parent == Some("genericMedicine") {
                self.capture_target = Some(CaptureTarget::Generic);
                self.capture_buf.clear();
            }
        }
    }

    fn on_close(&mut self, name: &str, xml: &str, end_pos: usize) -> Result<(), BadReply> {
        let expected = self.stack.pop().ok_or(BadReply)?;
        if expected != name {
            return Err(BadReply);
        }
        let depth = self.stack.len();
        if name == "name"
            && let Some(target) = self.capture_target.take()
        {
            let value = collapse_spaces(&self.capture_buf);
            if !value.is_empty() {
                match target {
                    CaptureTarget::Brand => push_unique(&mut self.doc.brand_names, value),
                    CaptureTarget::Generic => push_unique(&mut self.doc.generic_names, value),
                }
            }
            self.capture_buf.clear();
        }
        if name == "part" && self.in_product_data() {
            self.part_depth = self.part_depth.saturating_sub(1);
        }
        if name == "table"
            && let Some((start_pos, start_depth)) = self.table_start
            && start_depth == depth
        {
            self.table_start = None;
            if let Some(slice) = xml.get(start_pos..end_pos)
                && let Some(frame) = self.sections.last_mut()
            {
                frame.tables.push(slice.to_owned());
            }
        }
        self.on_block_close(name);
        if name == "section" {
            self.close_section()?;
        }
        Ok(())
    }

    fn close_section(&mut self) -> Result<(), BadReply> {
        let frame = self.sections.pop().ok_or(BadReply)?;
        let text = frame.text.trim();
        let field = frame.field.unwrap_or("spl_unclassified_section");
        let is_subsection = !self.sections.is_empty();
        if !(field == "spl_unclassified_section" && is_subsection) {
            if !text.is_empty() {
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
                parent.text.push_str(text);
            }
            parent.tables.extend(frame.tables);
        }
        Ok(())
    }

    fn in_product_data(&self) -> bool {
        self.sections.iter().any(|frame| frame.is_product_data)
    }
}
