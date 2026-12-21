//! The row date: the newest date FDA prints in a row's own device cell.
//!
//! FDA's live page (2026-11-14) prints every date in parentheses in the device cell, one per
//! listed device number, as `MM/DD/YYYY` or once `M/DD/YYYY`. Two cells are malformed there
//! (`08/22/0218`, `06/28/ 2024`); those rows keep the source cell and have no checked date.
use biodata::{PartialDate, PublisherDate};

/// FDA's premarket approval pathway began in 1976, so an earlier year is a typo.
const FIRST_YEAR: u16 = 1976;

/// The newest checked date, or the source cell when its date groups cannot be read.
pub(super) fn row_date(cell: &str) -> Option<PublisherDate> {
    cell.contains(['(', ')']).then(|| PublisherDate::read(cell, newest_date(cell)))
}

fn newest_date(cell: &str) -> Option<PartialDate> {
    let mut newest: Option<PartialDate> = None;
    let mut rest = cell;
    while let Some(open) = rest.find('(') {
        let after = rest.get(open + 1..)?;
        let close = after.find(')')?;
        let date = date(after.get(..close)?)?;
        if newest.is_none_or(|v| key(date) > key(v)) {
            newest = Some(date);
        }
        rest = after.get(close + 1..)?;
    }
    if rest.contains(')') {
        return None;
    }
    newest
}

/// Year, month and day for ordering.
pub(super) fn key(date: PartialDate) -> (u16, u8, u8) {
    (
        date.year(),
        date.month().unwrap_or_default(),
        date.day().unwrap_or_default(),
    )
}

fn date(text: &str) -> Option<PartialDate> {
    let (year, month, day) = crate::source_date::NumericDate::MonthFirstSlash.parts(text.trim())?;
    if year < FIRST_YEAR {
        return None;
    }
    PartialDate::new(year, Some(month), Some(day)).ok()
}
