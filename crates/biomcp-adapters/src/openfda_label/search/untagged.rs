//! Two-group paging for `--application-type` label searches: confirmed rows first, then matching
//! labels whose openFDA record states no application numbers (1598).
use super::Page;
use biomcp_fetch::{Leg, RequestError};

/// Separate totals when an application-type search also keeps matching labels whose openFDA
/// record states no application numbers (1598).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplicationTypeCounts {
    /// Matching labels carrying one of the requested application-number prefixes.
    pub matched: u64,
    /// Matching labels whose openFDA record states no application numbers.
    pub not_stated: u64,
}

pub(super) struct ScopedPage {
    pub(super) page: Page,
    pub(super) confirmed_rows: usize,
    pub(super) application_types: Option<ApplicationTypeCounts>,
}

impl ScopedPage {
    pub(super) fn confirmed(page: Page) -> Self {
        let confirmed_rows = page.window.rows.len();
        Self {
            page,
            confirmed_rows,
            application_types: None,
        }
    }
}

pub(super) fn split_page(
    leg: &Leg<'_>,
    found: Result<ScopedPage, RequestError>,
) -> (
    Result<Page, RequestError>,
    usize,
    Option<ApplicationTypeCounts>,
) {
    match found {
        Ok(found) => (
            super::super::with_empty_date(leg, Ok(found.page)),
            found.confirmed_rows,
            found.application_types,
        ),
        Err(error) => (Err(error), 0, None),
    }
}

/// Page two disjoint label groups in order: confirmed application-type matches first, then
/// matching labels whose openFDA record states no application numbers.
pub(super) fn with_untagged(
    limit: u32,
    offset: u32,
    mut confirmed: impl FnMut(u32, u32) -> Result<Page, RequestError>,
    mut untagged: impl FnMut(u32, u32) -> Result<Page, RequestError>,
) -> Result<ScopedPage, RequestError> {
    let first = confirmed(limit, offset)?;
    let mut confirmed_total = first.window.total().unwrap_or(0);
    if confirmed_total == 0 && offset > 0 {
        // openFDA answers 404 NOT_FOUND once skip passes the confirmed total; probe at offset 0
        // to learn the true confirmed total and place this offset in the untagged group.
        confirmed_total = confirmed(1, 0)?.window.total().unwrap_or(0);
    }
    let confirmed_rows = first.window.rows.len();
    let mut taken = first.window.received();
    let mut rows = first.window.rows;
    let mut problems = first.problems;
    let mut updated = first.updated;
    let mut metadata = first.metadata;
    let untagged_total = if taken < limit {
        let skip = u64::from(offset).saturating_sub(confirmed_total);
        let skip = u32::try_from(skip)
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))?;
        let rest = untagged(limit - taken, skip)?;
        let mut rest_total = rest.window.total().unwrap_or(0);
        if rest_total == 0 && skip > 0 {
            rest_total = untagged(1, 0)?.window.total().unwrap_or(0);
        }
        taken += rest.window.received();
        if updated.is_none() {
            updated = rest.updated;
        }
        if confirmed_rows == 0 && !rest.window.rows.is_empty() {
            metadata = rest.metadata;
        }
        rows.extend(rest.window.rows);
        problems.extend(rest.problems);
        rest_total
    } else {
        // A full confirmed page still counts untagged labels so totals and paging include them.
        untagged(1, 0)?.window.total().unwrap_or(0)
    };
    let total = confirmed_total.saturating_add(untagged_total);
    let application_types = (untagged_total > 0).then_some(ApplicationTypeCounts {
        matched: confirmed_total,
        not_stated: untagged_total,
    });
    Ok(ScopedPage {
        page: Page {
            window: crate::NativeWindow::new(
                rows,
                offset,
                limit,
                Some(total),
                taken,
                crate::Refusal::None,
            ),
            updated,
            problems,
            metadata,
        },
        confirmed_rows,
        application_types,
    })
}
