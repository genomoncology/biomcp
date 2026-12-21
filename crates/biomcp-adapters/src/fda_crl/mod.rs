//! openFDA published Complete Response Letters (`transparency/crl.json`).
pub(crate) mod decl;
mod map;
mod raw;
mod record;
mod text;
pub use map::Letter;
pub use record::to_letters;
pub use text::{classify_match, opening, opening_matches};

use biodata::{DocumentText, PartialDate};
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, RequestError, SourceSpec};
use biomcp_types::{
    DrugCrlHeader, DrugCrlText, DrugSearch, Problem, SearchName, Source, parse_crl_application,
};
use std::time::Duration;

/// Maximum compact JSON-escaped bytes per verbatim letter text fragment.
pub const FRAGMENT_BYTES: usize = 6144;

/// Maximum native bytes admitted for one CRL search or lookup page (up to 50 full letters).
const PAGE_BYTES: u64 = 8 * 1024 * 1024;

/// Shared openFDA admission policy for Complete Response Letters.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::FdaCrl,
    base: "https://api.fda.gov",
    terms: crate::openfda::TERMS,
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

const ENDPOINT: Endpoint = SPEC
    .get("/transparency/crl.json")
    .fresh(Freshness::Days(1))
    .bytes(PAGE_BYTES)
    .json_absence();

/// One bounded page of complete response letter headers.
#[derive(Debug)]
pub struct Page {
    /// Matching letter headers, newest letter date first.
    pub items: Box<[DrugCrlHeader]>,
    /// Native openFDA match total.
    pub total: u64,
    /// Native openFDA dataset `last_updated` date.
    pub updated: Option<PartialDate>,
    /// Rejected optional field values.
    pub problems: Vec<Problem>,
    /// Native record refusals, if any.
    pub refusals: crate::Refusal,
    /// Native records returned on this page.
    pub consumed: u32,
}

/// Complete response letters fetched for a `get drug --source fda-crl` lookup.
#[derive(Debug)]
pub struct Letters {
    /// Matching letters with verbatim text, newest letter date first.
    pub items: Vec<Letter>,
    /// Native openFDA match total.
    pub total: u64,
    /// Native openFDA dataset `last_updated` date.
    pub updated: Option<PartialDate>,
    /// Rejected optional field values.
    pub problems: Vec<Problem>,
    /// Native record refusals, if any.
    pub refusals: crate::Refusal,
}

/// BioMCP's own bound on one native CRL request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Build the openFDA `application_number` selector for a parsed application prefix and 6-digit
/// number; BLA lookups match both `BLA` and the `BL` prefix openFDA uses on some records.
pub fn application_selector(prefix: &str, digits: &str) -> String {
    if matches!(prefix, "BLA" | "BL") {
        format!("(application_number:\"BLA {digits}\" OR application_number:\"BL {digits}\")")
    } else {
        format!("application_number:\"{prefix} {digits}\"")
    }
}

/// Build the openFDA search selector for one or more drug or company names.
pub fn names_selector(names: &[&str]) -> String {
    let clauses: Vec<String> = names
        .iter()
        .map(|name| {
            let phrase = biomcp_types::openfda_phrase(name);
            format!("text:{phrase} OR company_name:{phrase}")
        })
        .collect();
    format!("({})", clauses.join(" OR "))
}

/// Build the openFDA selector for an exact PDF file name lookup.
pub fn file_name_selector(file_name: &str) -> String {
    format!("file_name:{}", biomcp_types::openfda_phrase(file_name))
}

/// Split verbatim letter text into mechanical 6,144-byte fragments and return the requested one.
pub fn fragment(text: Option<&DocumentText>, offset: u32) -> DrugCrlText {
    let Some(text) = text else {
        return DrugCrlText {
            offset,
            total: 0,
            text: None,
        };
    };
    let parts = crate::text_parts::split(text.as_str(), FRAGMENT_BYTES);
    let total = u32::try_from(parts.len()).unwrap_or(u32::MAX);
    let slice = parts
        .into_iter()
        .nth(offset as usize)
        .map(DocumentText::from);
    DrugCrlText {
        offset,
        total,
        text: slice,
    }
}

/// Whether one request can carry this name group with the search's other filters.
pub fn names_fit(q: &DrugSearch, names: &[SearchName]) -> bool {
    expression(q, &strs(names)).len() <= NAME_QUERY_MAX_BYTES
}

fn expression(q: &DrugSearch, names: &[&str]) -> String {
    let mut terms = Vec::new();
    if let [single] = names
        && let Some((prefix, digits)) = parse_crl_application(single)
    {
        terms.push(application_selector(prefix, digits));
    } else if !names.is_empty() {
        terms.push(names_selector(names));
    }
    if let Some(company) = q.company() {
        terms.push(format!(
            "company_name:{}",
            biomcp_types::openfda_phrase(company.as_str())
        ));
    }
    terms.join(" AND ")
}

fn strs(names: &[SearchName]) -> Vec<&str> {
    names.iter().map(SearchName::as_str).collect()
}

fn is_name_search(names: &[&str]) -> bool {
    !names.is_empty() && !matches!(names, [single] if parse_crl_application(single).is_some())
}

/// Search one bounded page of complete response letters, newest letter date first.
pub fn search_names(
    leg: &Leg<'_>,
    q: &DrugSearch,
    names: &[SearchName],
) -> Result<Page, RequestError> {
    let name_strs = strs(names);
    let selector = expression(q, &name_strs);
    let mark_names: &[&str] = if is_name_search(&name_strs) {
        &name_strs
    } else {
        &[]
    };
    let mut args = Vec::new();
    if !selector.is_empty() {
        args.push(("search", Arg::Text(&selector)));
    }
    args.extend([
        ("limit", Arg::Num(q.limit().into())),
        ("skip", Arg::Num(q.offset().into())),
        ("sort", Arg::Text("letter_date:desc")),
    ]);
    let reply = crate::openfda::page(
        Source::FdaCrl,
        leg,
        &ENDPOINT,
        &args,
        q.offset(),
        q.limit(),
        &|reply| counts(reply, q.offset(), q.limit()),
    )?
    .value;
    let mut page = Page {
        items: Box::default(),
        total: 0,
        updated: None,
        problems: Vec::new(),
        refusals: crate::Refusal::None,
        consumed: 0,
    };
    match reply {
        raw::Response::Page { meta, results } => {
            page.updated = meta.last_updated();
            if meta.results.total == 0 && page.updated.is_none() {
                page.updated = crate::openfda::date::ensure_empty(leg, &ENDPOINT);
            }
            page.total = meta.results.total;
            page.consumed = u32::try_from(results.len()).unwrap_or(u32::MAX);
            page.items = results
                .into_iter()
                .map(|row| {
                    let row = map::mapped(row);
                    crate::mapped::page_problems(&mut page.problems, row.problems);
                    page.refusals.include(row.refusals);
                    let mut header = row.value.header;
                    header.matched_in =
                        text::classify_match(&header, row.value.text.as_ref(), mark_names);
                    header
                })
                .collect();
        }
        raw::Response::Absent { .. } => {
            page.updated = crate::openfda::date::ensure_empty(leg, &ENDPOINT);
        }
    }
    Ok(page)
}

/// Fetch up to 50 matching complete response letters for one selector, newest letter date first.
pub fn fetch_letters(leg: &Leg<'_>, selector: &str) -> Result<Letters, RequestError> {
    let args = [
        ("search", Arg::Text(selector)),
        ("limit", Arg::Num(50)),
        ("skip", Arg::Num(0)),
        ("sort", Arg::Text("letter_date:desc")),
    ];
    let reply = crate::openfda::page(Source::FdaCrl, leg, &ENDPOINT, &args, 0, 50, &|reply| {
        counts(reply, 0, 50)
    })?
    .value;
    let mut letters = Letters {
        items: Vec::new(),
        total: 0,
        updated: None,
        problems: Vec::new(),
        refusals: crate::Refusal::None,
    };
    match reply {
        raw::Response::Page { meta, results } => {
            letters.updated = meta.last_updated();
            if meta.results.total == 0 && letters.updated.is_none() {
                letters.updated = crate::openfda::date::ensure_empty(leg, &ENDPOINT);
            }
            letters.total = meta.results.total;
            letters.items = results
                .into_iter()
                .map(|row| {
                    let row = map::mapped(row);
                    crate::mapped::page_problems(&mut letters.problems, row.problems);
                    letters.refusals.include(row.refusals);
                    row.value
                })
                .collect();
        }
        raw::Response::Absent { .. } => {
            letters.updated = crate::openfda::date::ensure_empty(leg, &ENDPOINT);
        }
    }
    Ok(letters)
}

fn counts<T>(reply: &raw::Response<T>, skip: u32, limit: u32) -> Result<(), BadReply> {
    if let raw::Response::Page { meta, .. } = reply
        && (meta.results.skip != skip || meta.results.limit != limit)
    {
        return Err(BadReply);
    }
    Ok(())
}
