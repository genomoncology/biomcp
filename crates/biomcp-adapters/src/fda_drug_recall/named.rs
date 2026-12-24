//! Recalls that carry the typed name ahead of those that carry only its other names (1666).
//! openFDA sorts by one date field and never by match, so the two parts are two searches, each
//! newest first. The rest are the whole group's records without the typed name, so the parts
//! share no record and add up to the group's own total.
use super::{Page, Rows, SPEC, expression, name_group, page, rows, strs};
use biodata::Text;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{DrugSearch, SearchName};

/// Read the first page in two requests. The group's newest records come first, with the source's
/// own total, so a second request that fails leaves the page newest first and `named` absent.
pub fn first_page(
    leg: &Leg<'_>,
    q: &DrugSearch,
    names: &[SearchName],
    typed: &Text,
) -> Result<Page, RequestError> {
    let mut found = rows(leg, &expression(q, &strs(names)), q.limit(), Some(0))?;
    if found.total == 0 {
        return Ok(page(leg, found, None));
    }
    let own = aside(leg, |leg| {
        rows(leg, &expression(q, &[typed.as_str()]), q.limit(), Some(0))
    });
    let own = match own {
        // A stored reply can be older than the other one; two datasets' records don't combine.
        Ok(own) if own.total <= found.total && same_data(&own, &found) => own,
        Ok(_) | Err(_) => return Ok(page(leg, found, None)),
    };
    let mut results = own.results;
    // Any naming record among the group's newest is also among the newest naming records.
    let rest: Vec<_> = found
        .results
        .into_iter()
        .filter(|row| !results.contains(row))
        .collect();
    results.extend(rest);
    results.truncate(q.limit() as usize);
    found.results = results;
    Ok(page(leg, found, Some(own.total)))
}

/// Read a later page. `known` is the first page's count of naming records and its total. With it
/// the page takes two requests. An offset typed by hand has none, so when it falls after the
/// naming records their count takes one more.
pub fn later_page(
    leg: &Leg<'_>,
    q: &DrugSearch,
    names: &[SearchName],
    typed: &Text,
    known: Option<(u64, u64)>,
) -> Result<Page, RequestError> {
    let typed = [typed.as_str()];
    let own_selector = expression(q, &typed);
    let rest_selector = format!(
        "{} AND NOT {}",
        expression(q, &strs(names)),
        name_group(&typed)
    );
    let count = |selector: &str| {
        aside(leg, |leg| rows(leg, selector, 1, None)).map(|counted| counted.total)
    };
    if let Some((named, _)) = known
        && let Some(skip) = u64::from(q.offset()).checked_sub(named)
    {
        let mut rest = rows(leg, &rest_selector, q.limit(), Some(narrow(skip)))?;
        // FDA may have published since the first page; then the parts are read again below.
        if count(&own_selector).unwrap_or(named) == named {
            rest.total += named;
            return Ok(page(leg, rest, Some(named)));
        }
    }
    let mut found = rows(leg, &own_selector, q.limit(), Some(q.offset()))?;
    let named = found.total;
    let left = q.limit().saturating_sub(narrow(found.results.len() as u64));
    let others = if left == 0 {
        match (count(&rest_selector), known) {
            (Ok(others), _) => others,
            (Err(_), Some((named, total))) => total.saturating_sub(named),
            (Err(error), None) => return Err(error),
        }
    } else {
        let skip = u64::from(q.offset()).saturating_sub(named);
        let rest = rows(leg, &rest_selector, left, Some(narrow(skip)))?;
        found.results.extend(rest.results);
        found.updated = found.updated.or(rest.updated);
        rest.total
    };
    found.total += others;
    Ok(page(leg, found, Some(named)))
}

/// Read beside the page's own requests, so a failure here leaves the page's status alone.
fn aside<T>(leg: &Leg<'_>, read: impl FnOnce(&Leg<'_>) -> T) -> T {
    let second = leg.sibling(&SPEC);
    let value = read(&second);
    let _ = second.finish();
    value
}

fn same_data(first: &Rows, second: &Rows) -> bool {
    first
        .updated
        .zip(second.updated)
        .is_none_or(|(first, second)| first == second)
}

fn narrow(count: u64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
