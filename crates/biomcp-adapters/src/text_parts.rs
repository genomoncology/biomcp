//! Mechanical Unicode-safe splitting measured in compact JSON-escaped bytes.
use std::ops::Range;

pub(crate) fn split(row: &str, budget: usize) -> Vec<String> {
    split_ranges(row, budget)
        .into_iter()
        .map(|range| row.get(range).unwrap_or_default().to_owned())
        .collect()
}

pub(crate) fn split_ranges(row: &str, budget: usize) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut bytes = 0;
    for (i, ch) in row.char_indices() {
        let size = escaped_char(ch);
        if bytes + size > budget {
            out.push(start..i);
            start = i;
            bytes = 0;
        }
        bytes += size;
    }
    if start < row.len() {
        out.push(start..row.len());
    }
    out
}
/// Compact JSON escaped bytes for a string's contents, excluding surrounding quotes.
pub fn escaped_bytes(text: &str) -> usize {
    text.chars().map(escaped_char).sum()
}
/// Take whole characters until the next JSON escape or UTF-8 character would exceed the budget.
pub fn escaped_prefix<'a>(text: &'a str, remaining: &mut usize) -> &'a str {
    for (i, ch) in text.char_indices() {
        let Some(left) = remaining.checked_sub(escaped_char(ch)) else {
            return text.get(..i).unwrap_or_default();
        };
        *remaining = left;
    }
    text
}

fn escaped_char(ch: char) -> usize {
    match ch {
        '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        c if c <= '\u{1f}' => 6,
        c => c.len_utf8(),
    }
}
