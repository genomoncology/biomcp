//! Preserve original cell coordinates while returning matching text before context.
use super::Page;
use biodata::{SupplementSheetRow, Text};
use biomcp_types::{CellFragment, Reason, SheetRow};
const FRAGMENT_BYTES: usize = 1000;
pub(super) use crate::text_find::contains;
pub(super) fn matches(row: &SheetRow, needles: &[String]) -> bool {
    row.fragment.as_ref().map_or_else(
        || {
            row.row
                .cells
                .iter()
                .any(|cell| contains(cell.as_str(), needles))
        },
        |fragment| !fragment.first_row && contains(fragment.text.as_str(), needles),
    )
}
pub(super) fn push(
    out: &mut Page,
    sheet: Option<&Text>,
    row: &SupplementSheetRow,
    first_row: &SupplementSheetRow,
    needles: &[String],
    matching: Option<bool>,
) -> Result<(), Reason> {
    let simple = SheetRow {
        row: {
            let mut record = row.clone();
            record.sheet = sheet.cloned();
            record
        },
        first_row: first_row.clone(),
        fragment: None,
    };
    if serde_json::to_vec(&simple).is_ok_and(|v| v.len() <= FRAGMENT_BYTES) {
        if matching != Some(false) {
            out.push(simple)?;
        }
        return Ok(());
    }
    for (is_first_row, cells) in [(true, &first_row.cells), (false, &row.cells)] {
        for (column, value) in cells.iter().enumerate() {
            let mut offset = 0;
            for chunk in chunks(value.as_str(), needles) {
                let length = chunk.chars().count() as u32;
                let hit = !is_first_row && contains(&chunk, needles);
                if matching.is_none_or(|v| v == hit) {
                    out.push(SheetRow {
                        row: bare(sheet.cloned(), row.row),
                        first_row: bare(None, first_row.row),
                        fragment: Some(CellFragment {
                            first_row: is_first_row,
                            column: column as u32 + 1,
                            offset,
                            text: chunk.into(),
                        }),
                    })?;
                }
                offset += length;
            }
        }
    }
    Ok(())
}
/// A row's place without its cells, for a fragment that carries one cell's text.
fn bare(sheet: Option<Text>, row: u32) -> SupplementSheetRow {
    {
        let mut record = SupplementSheetRow::new(row);
        record.sheet = sheet;

        record
    }
}
fn chunks(value: &str, needles: &[String]) -> Vec<String> {
    let ordinary = bounded_chunks(value);
    if ordinary.iter().any(|chunk| contains(chunk, needles)) {
        return ordinary;
    }
    // Avoid hiding a literal match across a fixed-size fragment boundary.
    let lower = value.to_lowercase();
    let Some(start) = needles.iter().filter_map(|needle| lower.find(needle)).min() else {
        return ordinary;
    };
    let mut lower_offset = 0;
    let cut = value
        .char_indices()
        .find_map(|(byte, c)| {
            let width = c.to_lowercase().map(char::len_utf8).sum::<usize>();
            let found = (start < lower_offset + width).then_some(byte);
            lower_offset += width;
            found
        })
        .unwrap_or(0);
    if cut == 0 {
        return ordinary;
    }
    let mut parts = bounded_chunks(&value[..cut]);
    parts.extend(bounded_chunks(&value[cut..]));
    parts
}
fn bounded_chunks(value: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut chunk = String::new();
    let mut bytes = 0;
    for c in value.chars() {
        let cost = if c == '"' || c == '\\' || c.is_control() {
            6
        } else {
            c.len_utf8()
        };
        if bytes + cost > FRAGMENT_BYTES && !chunk.is_empty() {
            chunks.push(std::mem::take(&mut chunk));
            bytes = 0;
        }
        chunk.push(c);
        bytes += cost;
    }
    if !chunk.is_empty() || chunks.is_empty() {
        chunks.push(chunk);
    }
    chunks
}
