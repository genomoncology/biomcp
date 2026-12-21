//! Delimited text tables, the CSV and TSV forms publishers ship their files in.
//!
//! BioMCP's fetch layer reads a downloaded file through these, and so does a public conversion
//! of the same file, so a saved file is split into rows the same way.
use crate::BadReply;
use std::collections::BTreeSet;

/// One data line of a table.
#[derive(Debug)]
pub struct Line {
    /// The row's number for diagnostics: its physical line in the file, counting the header.
    pub number: usize,
    /// The line's cells paired with their column names, in column order, or `None` when the
    /// line has the wrong number of cells. Empty cells are left out unless the caller keeps them.
    pub cells: Option<Vec<(String, String)>>,
}

/// Read comma-separated records after `banner_lines` physical lines; the next record names the
/// columns. Quoted cells may hold commas, doubled quotes and line breaks. After a banner, a line
/// of `+` cells is a separator and is skipped. `keep_empty` keeps empty cells.
pub fn csv(body: &[u8], banner_lines: usize, keep_empty: bool) -> Result<Vec<Line>, BadReply> {
    let mut text = std::str::from_utf8(body).map_err(|_| BadReply)?;
    for _ in 0..banner_lines {
        text = text.split_once('\n').ok_or(BadReply)?.1;
    }
    let mut records = records(text)?.into_iter();
    let names = records.next().ok_or(BadReply)?;
    let unique: BTreeSet<_> = names.iter().collect();
    if names.iter().any(String::is_empty) || unique.len() != names.len() {
        return Err(BadReply);
    }
    let mut lines = Vec::new();
    for (index, values) in records.enumerate() {
        if banner_lines > 0
            && values
                .iter()
                .all(|v| !v.is_empty() && v.bytes().all(|c| c == b'+'))
        {
            continue;
        }
        let cells = (values.len() == names.len()).then(|| {
            names
                .iter()
                .cloned()
                .zip(values)
                .filter(|(_, v)| keep_empty || !v.is_empty())
                .collect()
        });
        lines.push(Line {
            number: index + banner_lines + 2,
            cells,
        });
    }
    Ok(lines)
}

/// Read tab-separated cells under a header line that names the columns.
pub fn tsv(body: &[u8]) -> Result<Vec<Line>, BadReply> {
    let text = std::str::from_utf8(body).map_err(|_| BadReply)?;
    let mut lines = text.lines();
    let header = lines.next().ok_or(BadReply)?;
    tsv_lines(header, lines, 2)
}

/// Read tab-separated cells after leading `#` banner lines; the last of them names the columns.
pub fn commented_tsv(body: &[u8]) -> Result<Vec<Line>, BadReply> {
    let text = std::str::from_utf8(body).map_err(|_| BadReply)?;
    let banner = text
        .lines()
        .take_while(|line| line.starts_with('#'))
        .count();
    let header = text
        .lines()
        .nth(banner.checked_sub(1).ok_or(BadReply)?)
        .and_then(|line| line.strip_prefix('#'))
        .ok_or(BadReply)?;
    tsv_lines(header, text.lines().skip(banner), banner + 1)
}

fn tsv_lines<'a>(
    header: &str,
    lines: impl Iterator<Item = &'a str>,
    first: usize,
) -> Result<Vec<Line>, BadReply> {
    let names: Vec<_> = header.split('\t').collect();
    let unique: BTreeSet<_> = names.iter().collect();
    if names
        .iter()
        .any(|name| name.is_empty() || name.contains('"'))
        || unique.len() != names.len()
    {
        return Err(BadReply);
    }
    let mut out = Vec::new();
    for (index, line) in lines.enumerate() {
        let values = line
            .split('\t')
            .map(tsv_cell)
            .collect::<Result<Vec<_>, _>>()?;
        let cells = (values.len() == names.len()).then(|| {
            names
                .iter()
                .zip(values)
                .filter(|(_, value)| !value.is_empty())
                .map(|(name, value)| ((*name).to_owned(), value.to_owned()))
                .collect()
        });
        out.push(Line {
            number: index + first,
            cells,
        });
    }
    Ok(out)
}

fn tsv_cell(value: &str) -> Result<&str, BadReply> {
    if value.starts_with('"') || value.ends_with('"') {
        value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .filter(|v| !v.contains('"'))
            .ok_or(BadReply)
    } else if value.contains('"') {
        Err(BadReply)
    } else {
        Ok(value)
    }
}

// Quoting is a wire boundary: keep the complete logical-record state machine here.
fn records(text: &str) -> Result<Vec<Vec<String>>, BadReply> {
    let mut chars = text.chars().peekable();
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let (mut quoted, mut closed, mut started) = (false, false, false);
    while let Some(c) = chars.next() {
        started = true;
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    quoted = false;
                    closed = true;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() && !closed => quoted = true,
            ',' => {
                row.push(std::mem::take(&mut cell));
                closed = false;
            }
            '\n' | '\r' => {
                if c == '\r' && chars.next() != Some('\n') {
                    return Err(BadReply);
                }
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                closed = false;
                started = false;
            }
            '"' => return Err(BadReply),
            _ if closed => return Err(BadReply),
            _ => cell.push(c),
        }
    }
    if quoted {
        return Err(BadReply);
    }
    if started {
        row.push(cell);
        rows.push(row);
    }
    Ok(rows)
}
