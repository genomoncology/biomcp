//! Match normalized text while retaining source byte ranges for excerpts.
use super::page::FragmentIndex;
use crate::xml_element::{Element, body_nodes};
use biomcp_fetch::BadReply;
use caseless::Caseless;
use quick_xml::{Reader, events::Event};
use std::ops::Range;

const EXCERPT_CHARS: usize = 600;

pub(super) fn fold(
    text: &str,
    pipes: &[usize],
) -> impl Iterator<Item = (char, Range<usize>)> + Clone {
    let mut was_space = true;
    text.trim_end()
        .char_indices()
        .filter_map(move |(at, ch)| {
            let space = ch.is_whitespace() || (ch == '|' && pipes.binary_search(&at).is_ok());
            let repeated_space = std::mem::replace(&mut was_space, space) && space;
            if repeated_space {
                return None;
            }
            let folded = if space { ' ' } else { dash(ch) };
            Some((folded, at..at + ch.len_utf8()))
        })
        .flat_map(|(ch, span)| {
            case_fold(ch)
                .into_iter()
                .flatten()
                .map(move |folded| (folded, span.clone()))
        })
}

// A full Unicode fold expands one scalar into at most three. Store that expansion so
// the position iterator can be copied when locating the end of a matched phrase.
fn case_fold(ch: char) -> [Option<char>; 3] {
    if ch.is_ascii() {
        return [Some(ch.to_ascii_lowercase()), None, None];
    }
    let mut folded = std::iter::once(ch).default_case_fold();
    std::array::from_fn(|_| folded.next())
}

fn dash(ch: char) -> char {
    match ch {
        '\u{058a}'
        | '\u{05be}'
        | '\u{1400}'
        | '\u{1806}'
        | '\u{2010}'..='\u{2015}'
        | '\u{2053}'
        | '\u{207b}'
        | '\u{208b}'
        | '\u{2212}'
        | '\u{2e17}'
        | '\u{2e1a}'
        | '\u{2e3a}'
        | '\u{2e3b}'
        | '\u{2e40}'
        | '\u{2e5d}'
        | '\u{301c}'
        | '\u{3030}'
        | '\u{30a0}'
        | '\u{fe31}'
        | '\u{fe32}'
        | '\u{fe58}'
        | '\u{fe63}'
        | '\u{ff0d}'
        | '\u{10ead}' => '-',
        _ => ch,
    }
}

/// Do not end halfway through a source character expanded by Unicode case folding.
pub(super) fn match_end(
    mut rest: impl Iterator<Item = (char, Range<usize>)>,
    first_end: usize,
    characters: usize,
) -> Option<usize> {
    let end = match characters.checked_sub(2) {
        Some(skip) => rest.nth(skip)?.1.end,
        None => first_end,
    };
    rest.next()
        .is_none_or(|(_, span)| span.end != end)
        .then_some(end)
}

/// Give the surrounding paragraph, clipping at Unicode character boundaries when needed.
pub(super) fn around(text: &str, hit: Range<usize>) -> (Range<usize>, Box<str>) {
    let before = text.get(..hit.start).unwrap_or_default();
    let matched = text.get(hit.clone()).unwrap_or_default();
    let after = text.get(hit.end..).unwrap_or_default();
    let before = ["\n\n", "\r\n\r\n"]
        .iter()
        .filter_map(|breaks| before.rsplit_once(*breaks).map(|(_, tail)| tail))
        .min_by_key(|tail| tail.len())
        .unwrap_or(before);
    let after = ["\n\n", "\r\n\r\n"]
        .iter()
        .filter_map(|breaks| after.split_once(*breaks).map(|(head, _)| head))
        .min_by_key(|head| head.len())
        .unwrap_or(after);
    let room = EXCERPT_CHARS.saturating_sub(matched.chars().count());
    let left = before
        .char_indices()
        .rev()
        .take(room / 2)
        .last()
        .map_or("", |(at, _)| before.get(at..).unwrap_or_default());
    let remaining = room.saturating_sub(left.chars().count());
    let until = after
        .char_indices()
        .nth(remaining)
        .map_or(after.len(), |(at, _)| at);
    let span = hit.start.saturating_sub(left.len())..hit.end + until;
    let excerpt = words(text.get(span.clone()).unwrap_or_default());
    let prefix = if left.len() < before.len() { "…" } else { "" };
    let suffix = if until < after.len() { "…" } else { "" };
    (span, format!("{prefix}{excerpt}{suffix}").into())
}

pub(super) fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy)]
struct XmlTextSpan {
    text_begin: usize,
    text_end: usize,
    xml_start: usize,
    direct: bool,
}

pub(super) struct XmlText {
    pub(super) text: String,
    spans: Vec<XmlTextSpan>,
}

impl XmlText {
    pub(super) fn from_element(element: Element<'_>, part: &str) -> Result<Self, BadReply> {
        let mut text = String::new();
        let mut spans = Vec::new();
        append_xml_text(element, part, &mut text, &mut spans)?;
        Ok(Self { text, spans })
    }

    pub(super) fn offset_of(&self, part_idx: usize, at: usize, fragments: &FragmentIndex) -> u32 {
        xml_offset(&self.spans, part_idx, at, fragments)
    }
}

#[derive(Clone)]
pub(super) struct Row {
    pub(super) text: String,
    pub(super) pipes: Vec<usize>,
    spans: Vec<XmlTextSpan>,
    pub(super) only_headers: bool,
}

impl Row {
    pub(super) fn offset_of(&self, part_idx: usize, at: usize, fragments: &FragmentIndex) -> u32 {
        xml_offset(&self.spans, part_idx, at, fragments)
    }
}

fn xml_offset(spans: &[XmlTextSpan], part_idx: usize, at: usize, fragments: &FragmentIndex) -> u32 {
    let idx = spans
        .partition_point(|span| span.text_end <= at)
        .min(spans.len().saturating_sub(1));
    let Some(span) = spans.get(idx) else {
        return fragments.offset_of(part_idx, 0);
    };
    let within = if span.direct {
        let len = span.text_end.saturating_sub(span.text_begin);
        at.saturating_sub(span.text_begin)
            .min(len.saturating_sub(1))
    } else {
        0
    };
    fragments.offset_of(part_idx, span.xml_start + within)
}

fn subslice_start(parent: &str, child: &str) -> usize {
    let parent_start = parent.as_ptr() as usize;
    let child_start = child.as_ptr() as usize;
    debug_assert!(
        child_start >= parent_start && child_start <= parent_start + parent.len(),
        "XML element slice must stay within its parent part"
    );
    child_start.saturating_sub(parent_start)
}

fn append_xml_text(
    element: Element<'_>,
    part: &str,
    text: &mut String,
    spans: &mut Vec<XmlTextSpan>,
) -> Result<(), BadReply> {
    let xml = element.0.strip_prefix('\u{feff}').unwrap_or(element.0);
    let base = subslice_start(part, xml);
    biomcp_decode::xml::validate(xml).ok_or(BadReply)?;
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    loop {
        let begin = reader.buffer_position() as usize;
        match reader.read_event().map_err(|_| BadReply)? {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Text(value) if depth != 0 => {
                let slice = value.as_ref();
                if !slice.is_empty() {
                    let text_begin = text.len();
                    text.push_str(slice);
                    spans.push(XmlTextSpan {
                        text_begin,
                        text_end: text.len(),
                        xml_start: base + begin,
                        direct: true,
                    });
                }
            }
            Event::CData(value) => {
                let slice = value.as_ref();
                if !slice.is_empty() {
                    let text_begin = text.len();
                    text.push_str(slice);
                    spans.push(XmlTextSpan {
                        text_begin,
                        text_end: text.len(),
                        xml_start: base + begin + "<![CDATA[".len(),
                        direct: true,
                    });
                }
            }
            Event::GeneralRef(value) => {
                let text_begin = text.len();
                if let Some(ch) = value.resolve_char_ref().map_err(|_| BadReply)? {
                    text.push(ch);
                } else {
                    text.push_str(
                        quick_xml::escape::resolve_predefined_entity(value.as_ref())
                            .ok_or(BadReply)?,
                    );
                }
                if text.len() > text_begin {
                    spans.push(XmlTextSpan {
                        text_begin,
                        text_end: text.len(),
                        xml_start: base + begin,
                        direct: false,
                    });
                }
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

pub(super) fn cells(row: Element<'_>, part: &str) -> Result<Row, BadReply> {
    let mut text = String::new();
    let mut pipes = Vec::new();
    let mut spans = Vec::new();
    let mut only_headers = true;
    let mut first = true;
    for (kind, cell) in body_nodes(row.0)? {
        if matches!(kind.as_str(), "td" | "th") {
            only_headers &= kind == "th";
            if !first {
                text.push(' ');
                pipes.push(text.len());
                text.push_str("| ");
            }
            first = false;
            append_xml_text(cell, part, &mut text, &mut spans)?;
        }
    }
    Ok(Row {
        text,
        pipes,
        spans,
        only_headers: only_headers && !first,
    })
}
