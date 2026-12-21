//! The registry's own "Inclusion Criteria" and "Exclusion Criteria" headings and list lines; never eligibility rules.
pub(crate) use super::criteria_headings::heading;
pub use super::criteria_headings::{arm_heading, has_unrecognized_markdown_heading};
use super::criteria_headings::{markdown_heading, other_criteria_heading, section};

/// One page of registry criteria, with any named arms in source order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Criteria outside a named arm.
    pub unscoped: Split,
    /// Named arms with text or headings on this page.
    pub arms: Vec<Arm>,
}

/// Criteria under a registry arm heading.
#[derive(Debug, PartialEq, Eq)]
pub struct Arm {
    /// The registry title without its heading markup or inline criteria label.
    pub heading: Box<str>,
    /// Criteria within this arm, which may continue on another page.
    pub criteria: Split,
}

/// Registry text within one scope, split at its criteria headings.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Split {
    /// This page's text before the first heading, trimmed.
    pub preamble: Option<Box<str>>,
    /// Items below an inclusion heading, when this page holds that heading or such an item.
    pub inclusion: Option<Vec<Box<str>>>,
    /// Items below an exclusion heading, when this page holds that heading or such an item.
    pub exclusion: Option<Vec<Box<str>>>,
}

/// Whether the registry marks arms, or unambiguously marks both criteria lists.
pub fn splits(text: &str) -> bool {
    layout(text).is_some()
}

enum Layout {
    Lists,
    Arms,
}

fn layout(text: &str) -> Option<Layout> {
    let (mut arms, mut inclusion, mut exclusion) = (false, false, false);
    for line in text.lines() {
        match heading(line) {
            Some((true, _)) => exclusion = true,
            Some((false, _)) => inclusion = true,
            None if arm_heading(line).is_some() => arms = true,
            None if markdown_heading(line).is_some() => return None,
            None if other_criteria_heading(line) => return None,
            None => {}
        }
    }
    if arms {
        Some(Layout::Arms)
    } else {
        (inclusion && exclusion).then_some(Layout::Lists)
    }
}

/// Splits a page of unscoped criteria into the registry's own inclusion and exclusion items.
pub fn split(text: &str, start: usize, page: &str) -> Option<Split> {
    matches!(layout(text), Some(Layout::Lists))
        .then(|| split_items(text, start, page))
        .flatten()
}

/// Splits a page beginning at byte `start` into registry arms and items.
pub fn split_page(text: &str, start: usize, page: &str) -> Option<Page> {
    if matches!(layout(text)?, Layout::Lists) {
        return split_items(text, start, page).map(|unscoped| Page {
            unscoped,
            arms: Vec::new(),
        });
    }
    let end = start.checked_add(page.len())?;
    let arms = text
        .split_inclusive('\n')
        .scan(0, |offset, line| {
            let position = *offset;
            *offset += line.len();
            Some((position, line))
        })
        .filter_map(|(position, line)| arm_heading(line).map(|(title, _)| (position, Some(title))));
    let boundaries = arms.chain(std::iter::once((text.len(), None)));
    let mut out = Page::default();
    let (mut block_start, mut title) = (0, None);
    for (block_end, next_title) in boundaries {
        let left = start.max(block_start);
        let right = end.min(block_end);
        if left < right {
            let criteria = split_items(
                text.get(block_start..block_end)?,
                left - block_start,
                text.get(left..right)?,
            )?;
            if let Some(title) = title {
                out.arms.push(Arm {
                    heading: Box::from(title),
                    criteria,
                });
            } else {
                out.unscoped = criteria;
            }
        }
        if block_end >= end {
            break;
        }
        (block_start, title) = (block_end, next_title);
    }
    Some(out)
}

// An item includes any more deeply indented lines.
fn split_items(text: &str, start: usize, page: &str) -> Option<Split> {
    let before = text.get(..start)?;
    let starts_on_line = before.is_empty() || before.ends_with('\n');
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let whole_line = text.get(line_start..)?.lines().next();
    let continued_heading = whole_line.filter(|_| !starts_on_line).and_then(section);
    let mut excluded = continued_heading
        .or_else(|| text.get(..line_start)?.lines().rev().find_map(section))
        .map(|(excluded, _)| excluded);
    let mut out = Split::default();
    let mut preamble = String::new();
    let mut item: Option<(usize, String)> = None;
    let close = |out: &mut Split, item: &mut Option<(usize, String)>, section: Option<bool>| {
        if let (Some((_, body)), Some(excluded)) = (item.take(), section) {
            let body = body.trim();
            if !body.is_empty() {
                list(out, excluded).push(body.into());
            }
        }
    };
    let remaining = text.get(start..)?;
    for (index, (line, source_line)) in page
        .split_inclusive('\n')
        .zip(remaining.split_inclusive('\n'))
        .enumerate()
    {
        let complete_start = index > 0 || starts_on_line;
        let complete_end = line.len() == source_line.len();
        if let Some((_, inline)) = arm_heading(
            whole_line
                .filter(|_| !complete_start)
                .unwrap_or(source_line),
        ) {
            excluded = inline;
            if let Some(inline) = inline {
                list(&mut out, inline);
            }
            continue;
        }
        if complete_start
            && (complete_end || heading(source_line).is_some())
            && let Some((new_section, rest)) = heading(line)
        {
            close(&mut out, &mut item, excluded);
            excluded = Some(new_section);
            list(&mut out, new_section);
            if !rest.is_empty() {
                item = Some((0, rest.to_owned()));
            }
            continue;
        }
        if excluded.is_none() {
            preamble.push_str(line);
            continue;
        }
        let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
        match item.as_mut() {
            Some((_, body)) if line.trim().is_empty() => body.push_str(line),
            Some((first, body)) if indent > *first => body.push_str(line),
            _ if line.trim().is_empty() => {}
            _ => {
                close(&mut out, &mut item, excluded);
                item = Some((indent, line.to_owned()));
            }
        }
    }
    close(&mut out, &mut item, excluded);
    let preamble = preamble.trim();
    out.preamble = (!preamble.is_empty()).then(|| preamble.into());
    Some(out)
}

/// The section's list, present from its heading or first item on this page.
fn list(out: &mut Split, excluded: bool) -> &mut Vec<Box<str>> {
    if excluded {
        out.exclusion.get_or_insert_with(Vec::new)
    } else {
        out.inclusion.get_or_insert_with(Vec::new)
    }
}
