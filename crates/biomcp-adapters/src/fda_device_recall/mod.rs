//! Native product recall records with exact optional enforcement classification.
mod map;
mod raw;

/// Turn a saved openFDA device recall reply (`/device/recall.json`) into its BioData recalls, in
/// page order, with no network; a no-match reply has none. The page must hold every row its
/// reported window promises, and every row needs a well-formed recall number. Each recall
/// carries no enforcement fields: BioMCP adds them from the enforcement record with the same
/// recall number.
pub fn to_recalls(reply: &[u8]) -> Result<Vec<biodata::DeviceRecall>, crate::ConvertError> {
    Ok(crate::openfda::rows::<raw::Record>(reply)?
        .into_iter()
        .map(|row| map::mapped(row).value)
        .collect())
}

fetch! {
mod exact;
use exact::batch;
pub use exact::{Failure, enforcement, enforcement_only, get};
mod phrase;
pub(crate) use phrase::phrase;
pub use phrase::{expression, spaced_name};
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, RequestError, SourceSpec};
use biomcp_types::{DiagnosticCandidate, DiagnosticSearch, Problem, Source};
use raw::Identity;
use std::{collections::HashMap, time::Duration};
/// Shared openFDA admission policy for recall and its exact enforcement lookup.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::FdaDeviceRecall,
    base: "https://api.fda.gov",
    terms: crate::openfda::TERMS,
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const RECALL: &str = "/device/recall.json";
const ENFORCEMENT: &str = "/device/enforcement.json";
/// One bounded native recall-record page.
#[derive(Debug)]
pub struct Page {
    /// Native headers, without event deduplication.
    pub items: Box<[DiagnosticCandidate]>,
    /// Native count of recall records; enforcement records under a classification filter.
    pub total: u64,
    /// Rejected optional values with record provenance, and one problem per declined record.
    pub problems: Vec<Problem>,
    /// Rows whose exact identity has no record in the joined openFDA dataset.
    pub unmatched: u32,
    /// Whether a native record was declined for a malformed recall number.
    pub refusals: crate::Refusal,
    /// Native records on the page, declined ones included; the next page starts after them.
    pub consumed: u32,
    /// A failed join leaves the selected rows and their total unchanged.
    pub join_failure: Option<Failure>,
}
/// Native lot lists (`code_info`, `more_code_info`) reach 9.9 MB in one record and
/// 19 MB across a 50-record page (openFDA bulk export, 2026-11-10), so a smaller
/// bound fails whole pages; a larger page still fails as too-large, never trimmed.
const PAGE_BYTES: u64 = 32 * 1024 * 1024;
fn endpoint(path: &'static str) -> Endpoint {
    SPEC.get(path)
        .fresh(Freshness::Days(1))
        .bytes(PAGE_BYTES)
        .json_absence()
}
fn selected<T: crate::openfda::Item>(
    leg: &Leg<'_>,
    q: &DiagnosticSearch,
    path: &'static str,
    sort: &str,
) -> Result<(Vec<T>, u64), RequestError> {
    let selector = expression(q);
    let mut args = Vec::new();
    if !selector.is_empty() {
        args.push(("search", Arg::Text(&selector)));
    }
    args.extend([
        ("limit", Arg::Num(q.limit().into())),
        ("skip", Arg::Num(q.offset().into())),
        ("sort", Arg::Text(sort)),
    ]);
    let ep = endpoint(path);
    let reply = crate::openfda::page(
        Source::FdaDeviceRecall,
        leg,
        &ep,
        &args,
        q.offset(),
        q.limit(),
        &|reply| counts(reply, q.offset(), q.limit(), false),
    )?;
    Ok(match reply.value {
        raw::Response::Page { meta, results } => {
            if meta.results.total == 0 && meta.last_updated().is_none() {
                crate::openfda::date::ensure_empty(leg, &ep);
            }
            (results, meta.results.total)
        }
        raw::Response::Absent { .. } => {
            crate::openfda::date::ensure_empty(leg, &ep);
            (Vec::new(), 0)
        }
    })
}
/// The page's records with a well-formed recall number; each declined record adds a problem.
fn admitted<T, K: raw::Key>(rows: Vec<raw::Row<T, K>>, problems: &mut Vec<Problem>) -> Vec<T> {
    rows.into_iter()
        .filter_map(|row| match row {
            raw::Row::Admitted(row) => Some(row),
            raw::Row::Declined(key) => {
                problems.push(key.declined());
                None
            }
        })
        .collect()
}
type Joined<A, B> = (Vec<(A, Option<B>)>, u32, Option<Failure>);
/// One exact request pairs a page with its records in the other openFDA recall dataset.
fn joined<A: Identity, B: Identity + crate::openfda::Item>(
    leg: &Leg<'_>,
    found: Vec<A>,
    path: &'static str,
    field: &'static str,
) -> Joined<A, B> {
    let ids: Vec<_> = found.iter().map(|row| row.id().clone()).collect();
    let (other, failure) = match batch::<B>(leg, path, field, &ids) {
        Ok(rows) => (rows, None),
        Err(failure) => (Vec::new(), Some(failure)),
    };
    let mut other: HashMap<_, _> = other
        .into_iter()
        .map(|row| (row.id().clone(), row))
        .collect();
    let rows: Vec<_> = found
        .into_iter()
        .map(|row| {
            let matched = other.remove(row.id());
            (row, matched)
        })
        .collect();
    let unmatched = if failure.is_some() {
        0
    } else {
        rows.iter().filter(|(_, other)| other.is_none()).count() as u32
    };
    (rows, unmatched, failure)
}
/// Search one bounded source-ordered native page and join its classifications in one request.
/// A classification selects enforcement records first, then joins their native recall records.
pub fn search(leg: &Leg<'_>, q: &DiagnosticSearch) -> Result<Page, RequestError> {
    let mut problems = Vec::new();
    let (items, total, consumed, unmatched, join_failure): (Box<[_]>, _, _, _, _) =
        if q.classification().is_some() {
            let (found, total) = selected::<raw::Row<raw::Enforcement, raw::EnforcementKey>>(
                leg,
                q,
                ENFORCEMENT,
                "recall_initiation_date:desc",
            )?;
            let consumed = found.len();
            let found = admitted(found, &mut problems);
            let (rows, unmatched, failure) =
                joined::<_, raw::Record>(leg, found, RECALL, "product_res_number");
            let items = rows
                .into_iter()
                .map(|(mut class, record)| {
                    let row = match record {
                        Some(record) => map::row(record, &mut problems),
                        None => map::bare(&mut class, &mut problems),
                    };
                    map::candidate(row, Some(class), &mut problems)
                })
                .collect();
            (items, total, consumed, unmatched, failure)
        } else {
            let (found, total) = selected::<raw::Row<raw::Record, raw::RecordKey>>(
                leg,
                q,
                RECALL,
                "event_date_initiated:desc",
            )?;
            let consumed = found.len();
            let found = admitted(found, &mut problems);
            let (rows, unmatched, failure) =
                joined::<_, raw::Enforcement>(leg, found, ENFORCEMENT, "recall_number");
            let items = rows
                .into_iter()
                .map(|(record, class)| {
                    let row = map::row(record, &mut problems);
                    map::candidate(row, class, &mut problems)
                })
                .collect();
            (items, total, consumed, unmatched, failure)
        };
    let refusals = if items.len() < consumed {
        crate::Refusal::Refused
    } else {
        crate::Refusal::None
    };
    Ok(Page {
        items,
        total,
        problems,
        unmatched,
        refusals,
        consumed: u32::try_from(consumed).unwrap_or(u32::MAX),
        join_failure,
    })
}
fn counts<T>(reply: &raw::Response<T>, skip: u32, limit: u32, exact: bool) -> Result<(), BadReply> {
    if let raw::Response::Page { meta, .. } = reply
        && (meta.results.skip != skip
            || meta.results.limit != limit
            || exact && !(1..=u64::from(limit)).contains(&meta.results.total))
    {
        return Err(BadReply);
    }
    Ok(())
}
/// Complete source policy and command declaration.
pub(crate) mod decl;
}
