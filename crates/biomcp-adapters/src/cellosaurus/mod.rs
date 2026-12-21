//! Literal native Cellosaurus queries and request-bound identity checks.
mod release_reply;
pub use release_reply::to_release;
fetch! {
use biomcp_fetch::{Input, Read, Received};
mod count;
pub use count::count;
mod identity;
mod map;
mod raw;
mod receive;
mod release;
mod rows;
pub use release::release;
mod sections;
use biodata::{CellLineSourceId, CellosaurusAccession};
use biomcp_fetch::{
    Arg, BadReply, Freshness, InputError, KeyUse, Leg, PathSegment, ReplyMetadata, RequestError,
    SourceSpec, Terms,
};
use biomcp_types::{CellLineCard, CellLineHeader, CellLineSearchCommand, Source, Use};
pub use identity::native_database;
pub use sections::complete;
use std::time::Duration;
/// Publisher access and attribution policy, shared by admission and health.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Cellosaurus,
    base: "https://api.cellosaurus.org",
    terms: Terms {
        name: "Cellosaurus CC BY 4.0; cite Bairoch (2018)",
        url: "https://www.cellosaurus.org/description.html",
        usage: Use::Open,
    },
    quota: &crate::quotas::CELLOSAURUS,
    key: KeyUse::None,
    deadline: Duration::from_secs(25),
    command_budget: None,
};
const SEARCH_FIELDS: &str = "ac,id,sy,ox,di,ca";
const REVERSE_FIELDS: &str = "ac,id,sy,ox,di,ca,dr";
const REVERSE_LIMIT: u32 = 5;
const VARIATION_SEARCH_FIELDS: &str = "ac,id,sy,ox,di,ca,var";
const CARD_FIELDS: &str = "ac,id,ox,di,ca,sx,ag,problematic,caution,dt";
const VERIFY_FIELDS: &str = "ac,id,sy,ox,di,ca,sx,ag,dr,var,prob,caution,dt";
/// Source-ordered checked candidate page and original retrieval metadata.
#[derive(Debug)]
pub struct Page {
    /// Actual record refusals in the native page.
    pub refusals: crate::Refusal,
    /// Refused row identities and rejected native metadata.
    pub problems: Vec<biomcp_types::Problem>,
    /// Native row count before identity refusals.
    pub received: u32,
    /// Whole bounded headers.
    pub items: Vec<CellLineHeader>,
    /// Retrieval metadata, not release metadata.
    pub metadata: ReplyMetadata,
}
/// Checked candidates and the original reverse search coverage.
#[derive(Debug)]
pub struct Reverse {
    /// Only headers carrying the qualified cross-reference.
    pub window: crate::NativeWindow<CellLineHeader>,
    /// Problems from the checked candidate page.
    pub problems: Vec<biomcp_types::Problem>,
    /// Original retrieval metadata.
    pub metadata: ReplyMetadata,
}
/// Selected card and original retrieval metadata.
#[derive(Debug)]
pub struct Card {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Rejected native metadata for the selected record.
    pub problems: Vec<biomcp_types::Problem>,
    /// Absent only for the exact native404 contract.
    pub card: Option<CellLineCard>,
    /// Retrieval metadata.
    pub metadata: ReplyMetadata,
}
/// Escape one literal without normalizing its spelling.
pub fn literal(field: &str, value: &str) -> String {
    format!(
        "{field}:\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    )
}
/// Search literal text and native taxonomy, disease, variation and hierarchy fields within one checked window.
pub fn search(leg: &Leg<'_>, q: &CellLineSearchCommand) -> Result<Page, RequestError> {
    let accession = q
        .query()
        .and_then(|v| v.as_str().parse::<CellosaurusAccession>().ok());
    let mutations = q.mutation_terms();
    let shown = (q.gene().is_some() || !mutations.is_empty()).then_some(sections::Wanted {
        gene: q.gene(),
        mutations: &mutations,
    });
    candidates(
        leg,
        &search_query(q),
        q.limit(),
        (accession.is_some() || q.offset() > 0).then_some(q.offset()),
        shown,
        None,
    )
}
/// The native query for a search's literal text and fields.
fn search_query(q: &CellLineSearchCommand) -> String {
    let accession = q
        .query()
        .is_some_and(|v| v.as_str().parse::<CellosaurusAccession>().is_ok());
    let mut terms = Vec::new();
    if let Some(text) = q.query() {
        terms.push(literal(
            if accession { "ac" } else { "idsy" },
            text.as_str(),
        ));
    }
    // Native fields, including their source ontology identifiers; no local disease inference.
    // https://api.cellosaurus.org/api-fields documents ox and the NCIt-only din field.
    for (field, value) in [("ox", q.species()), ("din", q.disease())] {
        if let Some(value) = value {
            terms.push(literal(field, value.as_str()));
        }
    }
    // The var field holds a line's whole variation text; each term matches it independently.
    let mutations = q.mutation_terms();
    for value in q.gene().into_iter().chain(&mutations) {
        terms.push(literal("var", value.as_str()));
    }
    // The hi field names a line's parent, so filtering here keeps source paging correct.
    if q.exclude_derived() {
        terms.push("NOT hi:*".to_owned());
    }
    terms.join(" AND ")
}
/// Read a bounded candidate page, retaining the publisher's accession-only match total.
pub fn reverse(leg: &Leg<'_>, id: &CellLineSourceId) -> Result<Reverse, RequestError> {
    let query = literal("dr", id.accession());
    let page = candidates(
        leg,
        &query,
        REVERSE_LIMIT,
        (native_database(id) == Some("ChEMBL-Cells")).then_some(0),
        None,
        Some(id),
    )?;
    let total = count::query_count(leg, &query)?;
    if u64::from(page.received) > total {
        return Err(biomcp_fetch::bad_reply(Source::Cellosaurus, None));
    }
    Ok(Reverse {
        window: crate::NativeWindow::new(
            page.items,
            0,
            REVERSE_LIMIT,
            Some(total),
            page.received,
            page.refusals,
        ),
        problems: page.problems,
        metadata: page.metadata,
    })
}
fn candidates(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: Option<u32>,
    shown: Option<sections::Wanted<'_>>,
    source: Option<&CellLineSourceId>,
) -> Result<Page, RequestError> {
    let endpoint = SPEC.get("/search/cell-line").fresh(Freshness::Days(1));
    let fields = if source.is_some() {
        REVERSE_FIELDS
    } else if shown.is_some() {
        VARIATION_SEARCH_FIELDS
    } else {
        SEARCH_FIELDS
    };
    let mut args = vec![
        ("q", Arg::Text(query)),
        ("format", Arg::Text("json")),
        ("fields", Arg::Text(fields)),
        ("rows", Arg::Num(limit.into())),
    ];
    if let Some(offset) = offset {
        args.push(("start", Arg::Num(offset.into())));
    }
    let Received {
        value: reply,
        meta: metadata,
    } = leg.call(
        &endpoint,
        Input::Params(&args),
        Read::<raw::Response>::json()
            .check(&|reply| match reply {
                raw::Response::Records { data } if data.rows.len() <= limit as usize => Ok(()),
                _ => Err(BadReply),
            })
            .cache_if(&|reply| {
                let raw::Response::Records { data } = reply else {
                    return false;
                };
                crate::native_window::page_identities_admitted(&data.rows, |row| {
                    row.accession().is_ok()
                })
            }),
    )?;
    let raw::Response::Records { mut data } = reply else {
        return Err(InputError::Serialization.into());
    };
    let received = data.rows.len() as u32;
    let rejected = source.map_or(crate::Refusal::None, |id| {
        identity::qualified_rows(&mut data.rows, id)
    });
    let (items, problems, mut refusals) = rows::headers(data.rows, shown)?;
    refusals.include(rejected);
    Ok(Page {
        refusals,
        items,
        problems,
        received,
        metadata,
    })
}
/// Check the primary accession and optional exact qualified cross-reference before cache admission.
pub fn get(
    leg: &Leg<'_>,
    accession: &CellosaurusAccession,
    source: Option<&CellLineSourceId>,
) -> Result<Card, RequestError> {
    fetch_card(leg, accession, source, false)
}
fn fetch_card(
    leg: &Leg<'_>,
    accession: &CellosaurusAccession,
    source: Option<&CellLineSourceId>,
    complete: bool,
) -> Result<Card, RequestError> {
    let endpoint = SPEC
        .get("/cell-line")
        .with_segments(&[PathSegment::new(accession.as_str())?])
        .fresh(Freshness::Days(1))
        .json_absence();
    let fields = if source.is_some() || complete {
        VERIFY_FIELDS
    } else {
        CARD_FIELDS
    };
    let Received {
        value: reply,
        meta: metadata,
    } = leg.call(
        &endpoint,
        Input::Params(&[("format", Arg::Text("json")), ("fields", Arg::Text(fields))]),
        Read::<raw::Response>::json()
            .check(&|reply| identity::check_card(reply, accession, source)),
    )?;
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let card = match reply {
        raw::Response::Missing { .. } => None,
        raw::Response::Records { data } => data
            .rows
            .into_iter()
            .next()
            .map(|mut row| {
                problems.append(&mut row.problems);
                if row.name().is_none() {
                    crate::mapped::push_problem(
                        &mut problems,
                        Source::Cellosaurus,
                        crate::mapped::record(accession),
                        "name-list",
                    );
                }
                if complete {
                    let mapped = sections::card(row)?;
                    refusals.include(mapped.refusals);
                    problems.extend(mapped.problems);
                    Ok(mapped.value)
                } else {
                    map::card(row)
                }
            })
            .transpose()?,
    };
    Ok(Card {
        refusals,
        card,
        problems,
        metadata,
    })
}
/// Complete source policy and command declaration.
pub(crate) mod decl;
}
