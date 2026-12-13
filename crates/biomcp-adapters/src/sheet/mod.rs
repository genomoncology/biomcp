//! Bounded local spreadsheet readers; parsing never evaluates formulas or links.
mod preflight;
mod xlsx;

use biomcp_fetch::LocalDeadline;
use biomcp_types::{Reason, SupplementFileKind};
/// A row while it is read: its one-based number and its cells in column positions.
struct Draft {
    number: u32,
    cells: Vec<String>,
}
/// One sheet as the file states it: its name and last row number, and its populated rows.
#[derive(Debug)]
pub struct Sheet {
    /// The sheet's name and its last one-based row number; absent when the file names the sheet
    /// with no text, whose rows are still read.
    pub sheet: Option<biodata::SupplementSheet>,
    /// Populated rows in file order, each with its own number and cells; `sheet` is absent.
    pub rows: Vec<biodata::SupplementSheetRow>,
}
impl Sheet {
    /// The sheet's name, when the file gives it one.
    pub fn name(&self) -> Option<&biodata::Text> {
        self.sheet.as_ref().map(|sheet| &sheet.name)
    }
    /// The file's sheet with every row; control characters in its name become visible escapes.
    fn stated(name: &str, drafts: Vec<Draft>) -> Self {
        let rows: Vec<_> = drafts
            .into_iter()
            .map(|draft| {
                let mut record = biodata::SupplementSheetRow::new(draft.number);
                record.cells = draft
                    .cells
                    .iter()
                    .map(|cell| cell.as_str().into())
                    .collect();
                record
            })
            .collect();
        let last = rows.last().map_or(0, |row| row.row);
        let sheet = match biodata::Text::from_source(name) {
            Ok(name) => Some(biodata::SupplementSheet::new(name, last)),
            // An empty name: the sheet is kept without one, and its reader says so.
            Err(_) => None,
        };
        Self { sheet, rows }
    }
}
struct Limits {
    entries: usize,
    directory: usize,
    xml: usize,
    expanded: usize,
    strings: usize,
    text: usize,
    cells: usize,
}
const LIMITS: Limits = Limits {
    entries: 4096,
    directory: 4 * 1024 * 1024,
    xml: 16 * 1024 * 1024,
    expanded: 64 * 1024 * 1024,
    strings: 65536,
    text: 1024 * 1024,
    cells: 1000000,
};
/// Parse checked bytes under the command's remaining local deadline.
pub fn read(
    bytes: &[u8],
    kind: SupplementFileKind,
    end: LocalDeadline,
) -> Result<Vec<Sheet>, Reason> {
    check(&end)?;
    match kind {
        SupplementFileKind::Xlsx => xlsx::read(bytes, &end),
        SupplementFileKind::Csv | SupplementFileKind::Tsv => delimited(bytes, kind, end),
        SupplementFileKind::Txt => {
            let text = std::str::from_utf8(bytes).map_err(|_| Reason::BadReply)?;
            let mut rows = Vec::new();
            for (index, line) in text.lines().enumerate() {
                check(&end)?;
                rows.push(Draft {
                    number: u32::try_from(index + 1).map_err(|_| Reason::TooLarge)?,
                    cells: vec![line.to_owned()],
                });
            }
            Ok(vec![Sheet::stated("text", rows)])
        }
        _ => Err(Reason::Unsupported),
    }
}
fn check(end: &LocalDeadline) -> Result<(), Reason> {
    if end.expired() {
        Err(Reason::DeadlineExceeded)
    } else {
        Ok(())
    }
}
fn delimited(
    bytes: &[u8],
    kind: SupplementFileKind,
    end: LocalDeadline,
) -> Result<Vec<Sheet>, Reason> {
    // The transport's checked byte ceiling bounds CSV allocation; buffer capacity is no cap.
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(if kind == SupplementFileKind::Tsv {
            b'\t'
        } else {
            b','
        })
        .from_reader(bytes);
    let mut rows = Vec::new();
    for (index, result) in reader.records().enumerate() {
        check(&end)?;
        let record = result.map_err(|_| Reason::BadReply)?;
        rows.push(Draft {
            number: u32::try_from(index + 1).map_err(|_| Reason::TooLarge)?,
            cells: record.iter().map(str::to_owned).collect(),
        });
    }
    Ok(vec![Sheet::stated("text", rows)])
}
