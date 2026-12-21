//! Drugs@FDA application search by name group, applicant prefix and requested order.
use super::{Order, Page, applicant_prefix, literal, page};
use biodata::Text;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::SearchName;
/// Discover exact product brand or ingredient names, then product word fields, then openFDA's
/// own brand and generic fields after a zero total. An applicant narrows any tier by a native
/// sponsor_name prefix wildcard, or selects alone.
pub fn search(
    leg: &Leg<'_>,
    text: Option<&SearchName>,
    applicant: Option<&Text>,
    limit: u32,
    offset: u32,
    order: Order<'_>,
) -> Result<Page, RequestError> {
    let names: Vec<&str> = text.map(SearchName::as_str).into_iter().collect();
    let at = |step| {
        let selector = selector(&names, applicant, order, step);
        page(leg, &selector, order, limit, offset, None)
    };
    let exact = at(NameStep::Exact)?;
    if exact.found() || text.is_none() {
        return with_empty_date(leg, Ok(exact));
    }
    let words = at(NameStep::Words)?;
    if words.found() {
        return with_empty_date(leg, Ok(words));
    }
    with_empty_date(leg, at(NameStep::OpenFda))
}

fn with_empty_date(leg: &Leg<'_>, page: Result<Page, RequestError>) -> Result<Page, RequestError> {
    page.map(|mut page| {
        if page.total == 0 && page.updated.is_none() {
            page.updated = crate::openfda::date::ensure_empty(leg, &super::APPLICATION);
        }
        page
    })
}

/// BioMCP's own bound on one native Drugs@FDA request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Which name step a Drugs@FDA search pages, chosen on its first page by the names it searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NameStep {
    /// Exact product brand and ingredient names.
    Exact,
    /// Product word matches, after the typed name has no exact match.
    Words,
    /// openFDA's own brand and generic fields, after `products` has no match.
    OpenFda,
}

fn sponsor(applicant: &Text) -> String {
    let prefix = applicant_prefix(applicant);
    // An applicant of refused characters alone leaves no prefix; openFDA answers an empty phrase
    // with no matches (live, 2026-11-15), where a bare wildcard would select every sponsor.
    if prefix.is_empty() {
        return "sponsor_name:\"\"".into();
    }
    let mut term = String::from("sponsor_name:");
    for c in prefix.chars() {
        if !c.is_alphanumeric() {
            term.push('\\');
        }
        term.push(c);
    }
    term.push('*');
    term
}

/// Applications with any submission dated in the window: a superset of those first approved in
/// it, since openFDA cannot filter on one chosen submission.
fn dated(order: Order<'_>) -> String {
    let day = |date: Option<biodata::PartialDate>, (month, day): (u8, u8)| {
        date.map_or("*".into(), |d| {
            format!(
                "{:04}{:02}{:02}",
                d.year(),
                d.month().unwrap_or(month),
                d.day().unwrap_or(day)
            )
        })
    };
    format!(
        "submissions.submission_status_date:[{} TO {}]",
        day(order.approved_from, (1, 1)),
        // openFDA accepts day 31 in a shorter month (live, 2026-12-18).
        day(order.approved_to, (12, 31))
    )
}

/// One native selector for a name group at one step, narrowed by the applicant prefix and the
/// application types; with neither name nor applicant, the approval window's dates select.
fn selector(names: &[&str], applicant: Option<&Text>, order: Order<'_>, step: NameStep) -> String {
    let names = (!names.is_empty()).then(|| {
        names
            .iter()
            .map(|name| {
                let name = literal(name);
                match step {
                    NameStep::Exact => format!(
                        "products.brand_name.exact:{name} OR products.active_ingredients.name.exact:{name}"
                    ),
                    NameStep::Words => format!(
                        "products.brand_name:{name} OR products.active_ingredients.name:{name}"
                    ),
                    NameStep::OpenFda => {
                        format!("openfda.brand_name:{name} OR openfda.generic_name:{name}")
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    });
    let types = (!order.application_types.is_empty()).then(|| {
        let types: Vec<_> = order
            .application_types
            .iter()
            .map(|kind| format!("{}*", kind.prefix()))
            .collect();
        format!("application_number:({})", types.join(" OR "))
    });
    let filters: Vec<_> = [
        applicant.map(sponsor),
        order.by_date.then(|| dated(order)),
        types,
    ]
    .into_iter()
    .flatten()
    .collect();
    match names {
        Some(names) if filters.is_empty() => names,
        Some(names) => format!("({names}) AND {}", filters.join(" AND ")),
        None => filters.join(" AND "),
    }
}

/// Whether one request can carry this name group.
pub fn names_fit(names: &[SearchName], applicant: Option<&Text>, order: Order<'_>) -> bool {
    selector(&strs(names), applicant, order, NameStep::Exact).len() <= NAME_QUERY_MAX_BYTES
}

fn strs(names: &[SearchName]) -> Vec<&str> {
    names.iter().map(SearchName::as_str).collect()
}

/// Search one bounded name group in one native request; never combine per-name totals. The
/// first page takes the first step the group's names find, so every name of one drug pages the
/// same step (1420).
pub fn search_widened(
    leg: &Leg<'_>,
    names: &[SearchName],
    applicant: Option<&Text>,
    (limit, offset): (u32, u32),
    selected: Option<NameStep>,
    order: Order<'_>,
) -> (Result<Page, RequestError>, NameStep) {
    let names = strs(names);
    let at = |step| {
        page(
            leg,
            &selector(&names, applicant, order, step),
            order,
            limit,
            offset,
            None,
        )
    };
    if let Some(step) = selected {
        return (with_empty_date(leg, at(step)), step);
    }
    for step in [NameStep::Exact, NameStep::Words] {
        let found = at(step);
        match &found {
            Err(_) => return (found, step),
            Ok(page) if page.found() => return (found, step),
            Ok(_) => {}
        }
    }
    (
        with_empty_date(leg, at(NameStep::OpenFda)),
        NameStep::OpenFda,
    )
}

/// Fallback name lookup on openFDA's own brand and generic fields when `products` has no match.
pub fn search_openfda_names(
    leg: &Leg<'_>,
    text: &Text,
    limit: u32,
    offset: u32,
) -> Result<Page, RequestError> {
    let name = literal(text.as_str());
    page(
        leg,
        &format!("openfda.brand_name:{name} OR openfda.generic_name:{name}"),
        Order::default(),
        limit,
        offset,
        None,
    )
}
