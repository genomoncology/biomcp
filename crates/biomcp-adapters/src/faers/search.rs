use super::{SPEC, raw, suspect};
use biodata::PartialDate;
use biomcp_fetch::{Arg, BadReply, Freshness, Leg, Received, ReplyMetadata, RequestError};
use biomcp_types::{
    AdverseEventDrugRole, AdverseEventHeader, AdverseEventSearch, AdverseEventSource,
};
/// One native ordered report page; no drug/reaction-array join.
#[derive(Debug)]
pub struct Page {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Rejected optional source metadata.
    pub problems: Vec<biomcp_types::Problem>,
    /// Applicable filtered terminology terms, independent of service terms.
    pub components: Box<[biomcp_types::ComponentLabel]>,
    /// Whole report headers in source order.
    pub items: Vec<AdverseEventHeader>,
    /// Matching reports, never a population denominator.
    pub total: u64,
    /// Suspect-role candidates, by position newest first from 0, whose report alone is over the
    /// reply size limit, so their role was not checked (1479).
    pub unread: Vec<u32>,
    /// Suspect-role matches whose suspect product as reported carries a typed name. A search in
    /// any role reads no drug entries here; [`reported`] asks the publisher instead.
    pub reported: Option<u64>,
    /// Publisher dataset date, independent of retrieval.
    pub updated: Option<PartialDate>,
    /// Original received record metadata.
    pub metadata: ReplyMetadata,
}
/// The checked reports or the publisher count that rules out checking them.
#[derive(Debug)]
pub enum SearchResult {
    /// The suspect check, if requested, stayed within its candidate limit.
    Page(Page),
    /// The report search cannot be checked within the candidate limit.
    CandidateCap(suspect::CandidateCap),
}
/// Exact literal source expression with analyzed reaction phrase-match semantics.
pub fn expression(query: &AdverseEventSearch) -> String {
    query.faers_expression()
}
/// Read one checked native page; component policy applies before cache, replay or HTTP.
/// `typed` is the caller's own query, before its names were widened.
pub fn search(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<AdverseEventSearch>,
    typed: &AdverseEventSearch,
) -> Result<SearchResult, RequestError> {
    if query.source() != AdverseEventSource::Faers {
        return Err(biomcp_fetch::InputError::Serialization.into());
    }
    let selector = expression(query);
    if query.reaction().is_some() {
        crate::adverse_event_sources::components::meddra(leg)?;
    }
    let components = if query.reaction().is_some() {
        crate::adverse_event_sources::components::labels(
            biomcp_types::Source::Faers,
            biomcp_types::Source::Meddra,
        )?
    } else {
        Box::default()
    };
    let (
        Received {
            value,
            meta: metadata,
        },
        unread,
        reported,
    ) = if query.drug_role() == AdverseEventDrugRole::Suspect {
        let candidates = super::pages::candidates(leg, &selector)?;
        match suspect::filter(leg, (query, typed), &selector, candidates) {
            Ok(checked) => checked,
            Err(cap) => return Ok(SearchResult::CandidateCap(cap)),
        }
    } else {
        (
            fetch(leg, &selector, query.offset(), query.limit())?,
            Vec::new(),
            None,
        )
    };
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Faers,
        record: None,
        list: Vec::new(),
    };
    let endpoint = SPEC.get("").fresh(Freshness::Days(1)).json_absence();
    let page = match value {
        raw::Response::Page { meta, results } => {
            let items = results
                .into_iter()
                .map(|v| header(v, &mut problems))
                .collect();
            let updated = meta.last_updated().or_else(|| {
                (meta.results.total == 0)
                    .then(|| crate::openfda::date::ensure_empty(leg, &endpoint))
                    .flatten()
            });
            Page {
                refusals: crate::Refusal::None,
                components,
                items,
                total: meta.results.total,
                unread,
                reported,
                updated,
                problems: problems.list,
                metadata,
            }
        }
        raw::Response::Absent { .. } => Page {
            refusals: crate::Refusal::None,
            components,
            items: Vec::new(),
            total: 0,
            unread,
            reported,
            updated: crate::openfda::date::ensure_empty(leg, &endpoint),
            problems: Vec::new(),
            metadata,
        },
    };
    Ok(SearchResult::Page(page))
}
/// Check whether FAERS holds at least one report for this drug query (without reading a page).
pub fn has_reports(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<AdverseEventSearch>,
) -> Result<bool, RequestError> {
    if query.source() != AdverseEventSource::Faers {
        return Err(biomcp_fetch::InputError::Serialization.into());
    }
    Ok(count(leg, &expression(query))?.0 > 0)
}

/// Count the reports whose product as reported carries a typed name, under the search's other
/// filters, with the publisher's dataset date.
pub fn reported(
    leg: &Leg<'_>,
    typed: &AdverseEventSearch,
) -> Result<(u64, Option<PartialDate>), RequestError> {
    if typed.reaction().is_some() {
        crate::adverse_event_sources::components::meddra(leg)?;
    }
    count(leg, &typed.faers_reported_expression())
}

fn count(leg: &Leg<'_>, selector: &str) -> Result<(u64, Option<PartialDate>), RequestError> {
    Ok(match fetch::<raw::Header>(leg, selector, 0, 1)?.value {
        raw::Response::Page { meta, .. } => (meta.results.total, meta.last_updated()),
        raw::Response::Absent { .. } => (0, None),
    })
}

pub(super) fn fetch<T: crate::openfda::Item>(
    leg: &Leg<'_>,
    selector: &str,
    offset: u32,
    limit: u32,
) -> Result<Received<raw::Response<T>>, RequestError> {
    let endpoint = SPEC.get("").fresh(Freshness::Days(1)).json_absence();
    crate::openfda::page(
        biomcp_types::Source::Faers,
        leg,
        &endpoint,
        &[
            ("search", Arg::Text(selector)),
            ("limit", Arg::Num(limit.into())),
            ("skip", Arg::Num(offset.into())),
            ("sort", Arg::Text("receivedate:desc")),
        ],
        offset,
        limit,
        &|reply| {
            if let raw::Response::Page { meta, .. } = reply
                && (meta.results.skip != offset || meta.results.limit != limit)
            {
                return Err(BadReply);
            }
            Ok(())
        },
    )
}

/// One report row, with openFDA's words beside its `serious` code.
fn header(v: raw::Header, problems: &mut crate::mapped::Problems) -> AdverseEventHeader {
    problems.record = crate::mapped::record(&v.safetyreportid);
    AdverseEventHeader {
        summary: {
            let mut record = biodata::AdverseEventReportSummary::new(v.safetyreportid);
            record.version = problems.field("safetyreportversion", v.safetyreportversion);
            record.serious = problems.field("serious", v.serious).map(Into::into);
            record.first_received = problems.field("receivedate", v.receivedate);
            record
        },
        source: AdverseEventSource::Faers,
    }
}
