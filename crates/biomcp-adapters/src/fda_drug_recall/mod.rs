//! Native FDA drug enforcement recall records.
use biomcp_fetch::{Input, Read};
mod map;
mod named;
mod raw;
mod record;
use crate::raw::Field;
use biodata::{DrugRecallNumber, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Leg, RequestError, SourceSpec};
use biomcp_types::{DrugRecallCard, DrugRecallHeader, DrugSearch, Problem, SearchName, Source};
pub(crate) use map::date;
pub use named::{first_page, later_page};
pub use record::to_recalls;
use std::time::Duration;
/// Shared openFDA admission policy for recall and its exact enforcement lookup.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::FdaDrugRecall,
    base: "https://api.fda.gov",
    terms: crate::openfda::TERMS,
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
/// One bounded native recall-record page.
#[derive(Debug)]
pub struct Page {
    /// Native headers, without event deduplication.
    pub items: Box<[DrugRecallHeader]>,
    /// Native count of recall records.
    pub total: u64,
    /// Rejected optional values with record provenance, and one problem per declined record.
    pub problems: Vec<Problem>,
    /// Whether a native record was declined, such as one without a recall number.
    pub refusals: crate::Refusal,
    /// Native records on the page, declined ones included; the next page starts after them.
    pub consumed: u32,
    /// How many of the matched records carry the typed name, when the page puts those first.
    pub named: Option<u64>,
}
/// One request's checked records before they are mapped.
struct Rows {
    results: Vec<raw::Record>,
    total: u64,
    updated: Option<biodata::PartialDate>,
}
fn literal(value: &Text) -> String {
    biomcp_types::openfda_phrase(value.as_str())
}
/// BioMCP's own bound on one native recall request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Whether one request can carry this name group with the search's other filters.
pub fn names_fit(q: &DrugSearch, names: &[SearchName]) -> bool {
    expression(q, &strs(names)).len() <= NAME_QUERY_MAX_BYTES
}

/// Any of the names in the product description or harmonized names.
fn name_group(names: &[&str]) -> String {
    let names: Vec<_> = names
        .iter()
        .map(|name| {
            let name = biomcp_types::openfda_phrase(name);
            format!("product_description:{name} OR openfda.brand_name:{name} OR openfda.generic_name:{name}")
        })
        .collect();
    format!("({})", names.join(" OR "))
}

/// The native selector: each name in the product description or harmonized names, with the
/// other filters. One name gives the typed name's own selector.
fn expression(q: &DrugSearch, names: &[&str]) -> String {
    let mut terms = Vec::new();
    if !names.is_empty() {
        terms.push(name_group(names));
    }
    for (field, value) in [
        ("recalling_firm", q.firm()),
        ("status", q.status()),
        ("reason_for_recall", q.reason()),
    ] {
        if let Some(value) = value {
            terms.push(format!("{field}:{}", literal(value)));
        }
    }
    if let Some(value) = q.classification() {
        terms.push(format!("classification:\"{value}\""));
    }
    if q.initiated_from().is_some() || q.initiated_to().is_some() {
        let compact = |d: biodata::PartialDate| d.to_string().replace('-', "");
        let from = q.initiated_from().map_or_else(|| "*".into(), compact);
        let to = q.initiated_to().map_or_else(|| "*".into(), compact);
        terms.push(format!("recall_initiation_date:[{from} TO {to}]"));
    }
    terms.join(" AND ")
}
fn strs(names: &[SearchName]) -> Vec<&str> {
    names.iter().map(SearchName::as_str).collect()
}

/// Search one bounded page for a group of names in one native query; the total is the
/// source's own count for that query, never a sum per name.
pub fn search_names(
    leg: &Leg<'_>,
    q: &DrugSearch,
    names: &[SearchName],
) -> Result<Page, RequestError> {
    let selector = expression(q, &strs(names));
    let found = rows(leg, &selector, q.limit(), Some(q.offset()))?;
    Ok(page(leg, found, None))
}

fn endpoint() -> biomcp_fetch::Endpoint {
    SPEC.get("/drug/enforcement.json")
        .fresh(Freshness::Days(1))
        .bytes(2 * 1024 * 1024)
        .json_absence()
}

/// Read one window of a selector's records, newest first. A count reads one record and no `skip`.
fn rows(
    leg: &Leg<'_>,
    selector: &str,
    limit: u32,
    skip: Option<u32>,
) -> Result<Rows, RequestError> {
    let mut args = Vec::new();
    if !selector.is_empty() {
        args.push(("search", Arg::Text(selector)));
    }
    args.push(("limit", Arg::Num(limit.into())));
    if let Some(skip) = skip {
        args.push(("skip", Arg::Num(skip.into())));
    }
    args.push(("sort", Arg::Text("recall_initiation_date:desc")));
    let skip = skip.unwrap_or(0);
    let reply = crate::openfda::page(
        Source::FdaDrugRecall,
        leg,
        &endpoint(),
        &args,
        skip,
        limit,
        &|reply| counts(reply, skip, limit, false),
    )?
    .value;
    Ok(match reply {
        raw::Response::Page { meta, results } => Rows {
            results,
            total: meta.results.total,
            updated: meta.last_updated(),
        },
        raw::Response::Absent { .. } => Rows {
            results: Vec::new(),
            total: 0,
            updated: None,
        },
    })
}

/// Map a page's records; an empty search says how current its dataset is.
fn page(leg: &Leg<'_>, rows: Rows, named: Option<u64>) -> Page {
    if rows.total == 0 && rows.updated.is_none() {
        crate::openfda::date::ensure_empty(leg, &endpoint());
    }
    let mut page = Page {
        items: Box::default(),
        total: rows.total,
        problems: Vec::new(),
        refusals: crate::Refusal::None,
        consumed: u32::try_from(rows.results.len()).unwrap_or(u32::MAX),
        named,
    };
    page.items = rows
        .results
        .into_iter()
        .filter_map(|row| {
            let row = map::mapped(row);
            crate::mapped::page_problems(&mut page.problems, row.problems);
            page.refusals.include(row.refusals);
            row.value.map(|card| card.header)
        })
        .collect();
    page
}
fn counts<T>(reply: &raw::Response<T>, skip: u32, limit: u32, exact: bool) -> Result<(), BadReply> {
    if let raw::Response::Page { meta, .. } = reply
        && (meta.results.skip != skip
            || meta.results.limit != limit
            || exact && meta.results.total != 1)
    {
        return Err(BadReply);
    }
    Ok(())
}
/// An exact lookup failure retains its conflicting identity field.
#[derive(Debug)]
pub struct Failure {
    /// Source or local request failure.
    pub error: RequestError,
    /// Wrong returned recall identity; never admitted to the cache.
    pub identity_field: Option<&'static str>,
}
fn exact(
    leg: &Leg<'_>,
    path: &'static str,
    field: &'static str,
    id: &DrugRecallNumber,
) -> Result<Option<raw::Record>, Failure> {
    let selector = format!("{field}.exact:\"{id}\"");
    let endpoint = SPEC
        .get(path)
        .fresh(Freshness::Days(1))
        .bytes(2 * 1024 * 1024)
        .json_absence();
    let carries = |r: &raw::Record| {
        r.recall_number
            .as_ref()
            .and_then(Field::as_ref)
            .map(String::as_str)
            == Some(id.as_str())
    };
    let identity = |reply: &raw::Response<raw::Record>| !matches!(reply,raw::Response::Page {results,..} if !results.iter().all(carries));
    let reply = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("search", Arg::Text(&selector)),
                ("limit", Arg::Num(1)),
                ("skip", Arg::Num(0)),
            ]),
            Read::<raw::Response<raw::Record>>::json()
                .check(&|reply| counts(reply, 0, 1, true))
                .cache_if(&identity),
        )
        .map(|received| received.value)
        .map_err(|error| Failure {
            error,
            identity_field: None,
        })?;
    if !identity(&reply) {
        return Err(Failure {
            error: biomcp_fetch::SourceError {
                source: Source::FdaDrugRecall,
                reason: biomcp_types::Reason::BadReply,
                status: Some(200),
                tls_cause: None,
                retry_after: None,
            }
            .into(),
            identity_field: Some(field),
        });
    }
    Ok(match reply {
        raw::Response::Page { results, .. } => results.into_iter().next(),
        raw::Response::Absent { .. } => None,
    })
}
/// Fetch one native recall number without accepting another record.
pub fn get(
    leg: &Leg<'_>,
    id: &DrugRecallNumber,
) -> Result<Option<crate::Mapped<DrugRecallCard>>, Failure> {
    // The identity check admits only rows carrying this recall number, so each maps to a card.
    exact(leg, "/drug/enforcement.json", "recall_number", id).map(|row| {
        row.map(map::mapped).and_then(|row| {
            row.value.map(|value| crate::Mapped {
                value,
                problems: row.problems,
                refusals: row.refusals,
            })
        })
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
