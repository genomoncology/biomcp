//! Literal matches in original label text, before full-section pagination splits it.
use super::{
    Record,
    excerpt_text::{XmlText, around, cells, fold, match_end},
    page::FragmentIndex,
};
use crate::xml_element::{Element, body_nodes, descendants};
use biodata::Text;
use biomcp_fetch::{BadReply, RequestError};
use biomcp_types::{DrugLabelExcerpt, DrugLabelMatches, DrugLabelText, Source};
use std::ops::Range;

const EXCERPTS: usize = 5;
const HEADER_CHARS: usize = 200;

impl Record {
    /// Search one native field within `budget` serialized excerpt bytes. A missing field has no
    /// body, and a rejected field is unread.
    pub fn find_label(
        &self,
        heading: &str,
        terms: &[Text],
        budget: usize,
    ) -> Result<Option<DrugLabelText>, RequestError> {
        let bad = || biomcp_fetch::bad_reply(Source::OpenfdaLabel, Some(200));
        if self.0.problems.iter().any(|p| p.field.as_ref() == heading) {
            return Err(bad());
        }
        let Some(parts) = self.0.parts(heading) else {
            return Ok(None);
        };
        Ok(Some(DrugLabelText {
            label: self.0.reference()?,
            heading: biodata::DrugLabelHeading::new(heading.parse().map_err(|_| bad())?),
            remaining: None,
            text: "".into(),
            search: Some(
                excerpts(parts, terms, heading.ends_with("_table"), budget).map_err(|_| bad())?,
            ),
            retrieved: None,
            fragments: Box::default(),
            offset: 0,
            total: None,
        }))
    }
}

fn excerpts(
    parts: &[String],
    terms: &[Text],
    table: bool,
    budget: usize,
) -> Result<DrugLabelMatches, BadReply> {
    let fragments = FragmentIndex::new(parts)?;
    let mut terms = terms
        .iter()
        .map(|term| {
            fold(term.as_str(), &[])
                .map(|(ch, _)| ch)
                .collect::<String>()
        })
        .filter(|term| !term.is_empty())
        .collect::<Vec<_>>();
    // Terms with the same folded spelling describe the same occurrence.
    terms.sort_unstable();
    terms.dedup();
    let mut search = Search {
        terms: terms
            .into_iter()
            .map(|term| {
                let characters = term.chars().count();
                (term, characters)
            })
            .collect(),
        excerpts: Vec::new(),
        bytes: 0,
        budget,
        budget_exhausted: false,
        total: 0,
        truncated: false,
    };
    let structured = |part: &str| table && part.trim_start().starts_with("<table");
    let mut part_idx = 0;
    for group in parts.chunk_by(|a, b| !structured(a) && !structured(b)) {
        match group {
            [part] if structured(part) => {
                for table in descendants(part, "table")? {
                    search.table(part, part_idx, table, &fragments)?;
                }
            }
            [part] => search.add(part, &[], None, None, |at| {
                fragments.offset_of(part_idx, at)
            }),
            // A native fragment is a continuation of the same section text.
            parts => {
                let mut starts = Vec::with_capacity(parts.len());
                let mut concat = String::new();
                for (offset, part) in parts.iter().enumerate() {
                    let begin = concat.len();
                    concat.push_str(part);
                    if !part.is_empty() {
                        starts.push((begin, concat.len(), part_idx + offset));
                    }
                }
                search.add(&concat, &[], None, None, |at| {
                    let found = starts
                        .partition_point(|(_, end, _)| *end <= at)
                        .min(starts.len().saturating_sub(1));
                    let Some(&(begin, _, idx)) = starts.get(found) else {
                        return fragments.offset_of(part_idx, 0);
                    };
                    fragments.offset_of(idx, at.saturating_sub(begin))
                });
            }
        }
        part_idx += group.len();
    }
    Ok(DrugLabelMatches {
        matched: search.total != 0,
        total_matches: Some(search.total),
        excerpts: search.excerpts.into(),
        truncated: search.truncated,
    })
}

struct Search {
    terms: Vec<(String, usize)>,
    excerpts: Vec<DrugLabelExcerpt>,
    bytes: usize,
    budget: usize,
    budget_exhausted: bool,
    total: u64,
    truncated: bool,
}

impl Search {
    fn add(
        &mut self,
        text: &str,
        pipes: &[usize],
        header: Option<&str>,
        caption: Option<&str>,
        locator: impl Fn(usize) -> u32,
    ) {
        let mut origins = fold(text, pipes);
        let folded = origins.clone().map(|(ch, _)| ch).collect::<String>();
        let mut windows: Vec<Range<usize>> = Vec::new();
        let mut last_start = None;
        for (at, _) in folded.char_indices() {
            let Some((_, span)) = origins.next() else {
                break;
            };
            if last_start.replace(span.start) == Some(span.start) {
                continue;
            }
            let Some(tail) = folded.get(at..) else {
                continue;
            };
            for (term, length) in &self.terms {
                if !tail.starts_with(term) {
                    continue;
                }
                let Some(end) = match_end(origins.clone(), span.end, *length) else {
                    continue;
                };
                self.total += 1;
                if windows
                    .iter()
                    .any(|window| window.start <= span.start && end <= window.end)
                {
                    continue;
                }
                if self.budget_exhausted || self.excerpts.len() == EXCERPTS {
                    self.truncated = true;
                    continue;
                }
                let (window, excerpt) = around(text, span.start..end);
                let candidate = DrugLabelExcerpt {
                    text: excerpt.into(),
                    section_offset: locator(span.start),
                    table: {
                        let mut record = biodata::DrugLabelTableContext::default();
                        record.table_header = header.map(context);
                        record.table_caption = caption.map(context);
                        record
                    },
                };
                let size = serde_json::to_vec(&candidate).map_or(0, |bytes| bytes.len());
                let next_bytes = if self.excerpts.is_empty() {
                    size + 2
                } else {
                    self.bytes + 1 + size
                };
                if next_bytes > self.budget {
                    self.budget_exhausted = true;
                    self.truncated = true;
                    continue;
                }
                self.bytes = next_bytes;
                windows.push(window);
                self.excerpts.push(candidate);
            }
        }
    }

    fn table(
        &mut self,
        part: &str,
        part_idx: usize,
        table: Element<'_>,
        fragments: &FragmentIndex,
    ) -> Result<(), BadReply> {
        let caption = table
            .at(&["caption"])?
            .map(|el| XmlText::from_element(el, part))
            .transpose()?;
        let mut header = Vec::new();
        let mut rows = Vec::new();
        for (kind, element) in body_nodes(table.0)? {
            match kind.as_str() {
                "thead" => {
                    for row in element.children("tr")? {
                        header.push(cells(row, part)?);
                    }
                }
                "tbody" | "tfoot" => rows.extend(element.children("tr")?),
                "tr" => rows.push(element),
                _ => {}
            }
        }
        if let Some(caption) = caption.as_ref() {
            self.add(&caption.text, &[], None, None, |at| {
                caption.offset_of(part_idx, at, fragments)
            });
        }
        let caption_text = caption.as_ref().map(|c| c.text.as_str());
        let rows = rows
            .into_iter()
            .map(|row| cells(row, part))
            .collect::<Result<Vec<_>, _>>()?;
        let lead = rows.iter().take_while(|row| row.only_headers).count();
        let (leading_headers, data) = rows.split_at(lead);
        header.extend_from_slice(leading_headers);
        let headings = header
            .iter()
            .map(|row| row.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for row in data {
            self.add(
                &row.text,
                &row.pipes,
                nonblank(&headings),
                caption_text,
                |at| row.offset_of(part_idx, at, fragments),
            );
        }
        for row in header {
            self.add(&row.text, &row.pipes, None, caption_text, |at| {
                row.offset_of(part_idx, at, fragments)
            });
        }
        Ok(())
    }
}

fn nonblank(value: &str) -> Option<&str> {
    (!value.trim().is_empty()).then_some(value)
}

fn context(text: &str) -> Box<str> {
    let clipped = text.chars().take(HEADER_CHARS).collect::<String>();
    if clipped.len() < text.len() {
        format!("{clipped}…").into()
    } else {
        clipped.into()
    }
}
