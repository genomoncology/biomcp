use super::{raw::Record, subsection};
use crate::text_parts::{escaped_bytes, split, split_ranges};
use biomcp_fetch::{BadReply, RequestError, bad_reply};
use biomcp_types::{DrugLabelFragment, DrugLabelText, Source};
use std::ops::Range;
/// Fragments keep a fixed size so offsets mean the same text whatever the reply budget.
const FRAGMENT_BYTES: usize = 6144;

/// Maps each native part and byte offset within it to the zero-based `section_offset` fragment
/// index produced by [`fragments`].
pub(super) struct FragmentIndex {
    parts: Vec<(u32, Vec<Range<usize>>)>,
}

impl FragmentIndex {
    pub(super) fn new(parts: &[String]) -> Result<Self, BadReply> {
        let mut out = Vec::with_capacity(parts.len());
        let mut next: u32 = 0;
        for part in parts {
            let ranges = if part.is_empty() {
                std::iter::once(Range { start: 0, end: 0 }).collect()
            } else {
                split_ranges(part, FRAGMENT_BYTES)
            };
            let count = u32::try_from(ranges.len()).map_err(|_| BadReply)?;
            out.push((next, ranges));
            next = next.checked_add(count).ok_or(BadReply)?;
        }
        Ok(Self { parts: out })
    }

    pub(super) fn offset_of(&self, part_idx: usize, byte_offset: usize) -> u32 {
        let Some((base, ranges)) = self.parts.get(part_idx) else {
            return 0;
        };
        let local = match ranges.binary_search_by(|range| {
            if byte_offset < range.start {
                std::cmp::Ordering::Greater
            } else if byte_offset >= range.end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        }) {
            Ok(idx) => idx,
            Err(idx) => idx.min(ranges.len().saturating_sub(1)),
        };
        *base + local as u32
    }
}
/// One selected subsection or why the source text could not identify it.
#[derive(Debug)]
pub enum SubsectionPage {
    /// One complete heading, paged within its subtree.
    Data(Box<DrugLabelText>),
    /// No numbered heading matches the selector.
    Missing,
    /// Multiple supported headings match the selector, as the label prints them.
    Ambiguous(Vec<biodata::DrugLabelHeading>),
}

struct Fragment {
    meta: DrugLabelFragment,
    text: String,
}
pub(crate) fn label_page_parts<'a>(
    source: Source,
    reference: biodata::DrugLabelReference,
    heading: &str,
    parts: impl Iterator<Item = (usize, usize, &'a str)>,
    offset: u32,
    limit: u32,
    budget: usize,
) -> Result<DrugLabelText, RequestError> {
    let all = fragments(source, parts)?;
    let total = all.len() as u64;
    let mut text = String::new();
    let mut selected = Vec::new();
    let mut bytes = 0;
    for fragment in all.into_iter().skip(offset as usize).take(limit as usize) {
        let size = escaped_bytes(&fragment.text);
        if bytes + size > budget {
            break;
        }
        bytes += size;
        text.push_str(&fragment.text);
        selected.push(fragment.meta);
    }
    let remaining = total.saturating_sub(u64::from(offset) + selected.len() as u64);
    Ok(DrugLabelText {
        label: reference,
        heading: biodata::DrugLabelHeading::new(
            heading.parse().map_err(|_| bad_reply(source, Some(200)))?,
        ),
        remaining: (remaining > 0).then_some(remaining),
        search: None,
        text: text.into(),
        retrieved: None,
        fragments: selected.into(),
        offset,
        total: Some(total),
    })
}

impl Record {
    /// Page whole text fragments until the next would pass `budget` escaped bytes of text.
    /// A budget of at least one fragment (6,144) always returns one; a section sharing a
    /// reply's spent budget may return none and continues at the same offset.
    /// Offsets and totals count fragments, never characters, sentences or source array elements.
    pub(super) fn label(
        &self,
        heading: &str,
        offset: u32,
        limit: u32,
        budget: usize,
    ) -> Result<Option<DrugLabelText>, RequestError> {
        self.parts(heading)
            .map(|parts| {
                self.label_page(
                    heading,
                    parts
                        .iter()
                        .enumerate()
                        .map(|(index, part)| (index, 0, part.as_str())),
                    offset,
                    limit,
                    budget,
                )
            })
            .transpose()
    }

    fn label_page<'a>(
        &self,
        heading: &str,
        parts: impl Iterator<Item = (usize, usize, &'a str)>,
        offset: u32,
        limit: u32,
        budget: usize,
    ) -> Result<DrugLabelText, RequestError> {
        label_page_parts(
            self.source,
            self.reference()?,
            heading,
            parts,
            offset,
            limit,
            budget,
        )
    }
}
impl super::Record {
    /// Select one numbered subtree before applying the same fragment limits as a whole field.
    pub fn label_subsection(
        &self,
        field: &str,
        asked: &str,
        offset: u32,
        limit: u32,
        budget: usize,
    ) -> Result<SubsectionPage, RequestError> {
        let Some(parts) = self.0.parts(field) else {
            return Ok(SubsectionPage::Missing);
        };
        let headings = match &self.0.titles {
            Some(titles) => {
                subsection::spl_headings(parts, titles.get(field).map_or(&[], Vec::as_slice))
            }
            None => subsection::headings(parts),
        };
        let mut matching = headings
            .iter()
            .enumerate()
            .filter(|(_, h)| h.matches(asked));
        let Some((index, heading)) = matching.next() else {
            return Ok(SubsectionPage::Missing);
        };
        let others: Vec<_> = matching.map(|(_, h)| h.printed()).collect();
        if !others.is_empty() {
            let titles = std::iter::once(heading.printed())
                .chain(others)
                .map(|title| {
                    biodata::Text::new(&title)
                        .map(biodata::DrugLabelHeading::new)
                        .map_err(|_| bad_reply(self.0.source, Some(200)))
                })
                .collect::<Result<_, _>>()?;
            return Ok(SubsectionPage::Ambiguous(titles));
        }
        let end = heading
            .section_end
            .map(|at| (heading.part, at))
            .or_else(|| {
                headings
                    .iter()
                    .skip(index + 1)
                    .find(|h| !heading.contains(h))
                    // A table row can repeat the next number before its heading. Reading on to
                    // the last one may add text, but never cuts this subsection short.
                    .and_then(|next| {
                        headings
                            .iter()
                            .rev()
                            .find(|h| h.number == next.number && next.number != heading.number)
                            .or(Some(next))
                    })
                    .map(|h| (h.part, h.at))
            });
        let slice = parts
            .iter()
            .enumerate()
            .skip(heading.part)
            .take_while(|(index, _)| end.is_none_or(|end| *index <= end.0))
            .filter_map(|(index, part)| {
                let start = if index == heading.part { heading.at } else { 0 };
                let stop = end
                    .filter(|end| index == end.0)
                    .map_or(part.len(), |end| end.1);
                let (preceding, from_start) = part.split_at(start);
                let (text, _) = from_start.split_at(stop - start);
                let last = end.map_or(parts.len() - 1, |end| end.0);
                if index == last {
                    let text = text.trim_end();
                    (!text.is_empty()).then(|| (index, preceding.chars().count(), text))
                } else {
                    Some((index, preceding.chars().count(), text))
                }
            });
        self.0
            .label_page(&heading.printed(), slice, offset, limit, budget)
            .map(|data| SubsectionPage::Data(Box::new(data)))
    }
}

fn fragments<'a>(
    source: Source,
    parts: impl Iterator<Item = (usize, usize, &'a str)>,
) -> Result<Vec<Fragment>, RequestError> {
    let bad = || bad_reply(source, Some(200));
    let mut fragments = Vec::new();
    for (source_part, start, part) in parts {
        let mut source_offset = u32::try_from(start).map_err(|_| bad())?;
        let pieces = if part.is_empty() {
            vec![String::new()]
        } else {
            split(part, FRAGMENT_BYTES)
        };
        for text in pieces {
            let characters = u32::try_from(text.chars().count()).map_err(|_| bad())?;
            fragments.push(Fragment {
                meta: DrugLabelFragment {
                    source_part: u32::try_from(source_part).map_err(|_| bad())?,
                    source_offset,
                    characters,
                },
                text,
            });
            source_offset = source_offset.checked_add(characters).ok_or_else(bad)?;
        }
    }
    Ok(fragments)
}
