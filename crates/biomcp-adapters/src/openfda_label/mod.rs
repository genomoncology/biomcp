//! Source-scoped openFDA label identities, name discovery and literal label-field search.
use biomcp_fetch::{SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::OpenfdaLabel,
    base: "https://api.fda.gov/drug/label.json",
    terms: Terms {
        name: crate::drug_sources::FDA_TERMS.name,
        url: crate::drug_sources::FDA_TERMS.url,
        usage: crate::drug_sources::FDA_TERMS.usage,
    },
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod admit;
#[cfg(feature = "fetch")]
mod dailymed;
#[cfg(feature = "fetch")]
pub(crate) use dailymed::DailyMedSpl;
#[cfg(feature = "fetch")]
pub(crate) use raw::{SplTitle, SplTitles};
mod excerpt_text;
pub(crate) mod excerpts;
mod label_identity;
mod map;
pub(crate) mod page;
mod raw;
mod record;
pub use record::to_drugs;
mod sentence;
mod subsection;
mod text_name;
mod wire;
use biodata::{DrugId, Text};
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, ReplyMetadata, RequestError};
/// Exact native headings supported by the label surface.
pub use biomcp_types::OPENFDA_LABEL_HEADINGS as HEADINGS;
pub use map::Record;
pub use page::SubsectionPage;
use raw::Record as RawRecord;
/// Name lookups read 50 whole labels per page, and openFDA cannot return fewer fields.
/// Live pages of 2026-11-12 reach 8.7 MiB for metformin, 10.4 MiB for rosuvastatin and
/// 15.0 MiB for quetiapine, and one label reaches 574 KiB (aripiprazole), so 50 such labels
/// fit in 28 MiB. Halving the page still left quetiapine at 7.5 MiB under the former 8 MiB
/// body bound and doubled the requests. A larger page still fails as too-large, never trimmed.
const PAGE_BYTES: u64 = 32 * 1024 * 1024;
pub(super) const LABEL: Endpoint = SPEC
    .get("")
    .fresh(Freshness::Days(1))
    .bytes(PAGE_BYTES)
    .json_absence();
/// A source candidate page, preserving native order and source total.
#[derive(Debug)]
pub struct Page {
    /// Source revisions and native positions before name filtering.
    pub window: crate::NativeWindow<Record>,
    updated: Option<biodata::PartialDate>,
    /// Rejected native source fields.
    pub problems: Vec<biomcp_types::Problem>,
    /// This reply's actual original retrieval metadata.
    pub metadata: ReplyMetadata,
}
use biomcp_types::openfda_phrase as literal;
mod search;
pub use search::{
    ApplicationTypeCounts, NameGroup, NameStep, Search, scope, search, search_expanded,
    search_names, search_names_carrying, search_product, search_scoped, search_untagged,
    untagged_scope,
};
impl RawRecord {
    /// Compare complete publisher names under the one drug name identity rule.
    pub(super) fn name_match(&self, input: &Text) -> Option<biomcp_types::DrugNameMatch> {
        let matches = |names: &Option<Vec<crate::native_text::NativeText>>| {
            names
                .iter()
                .flatten()
                .any(|name| DrugNameMatch::same_identity(name.as_str(), input.as_str()))
        };
        use biomcp_types::DrugNameMatch;
        DrugNameMatch::from_fields(
            matches(&self.openfda.brand_name),
            matches(&self.openfda.generic_name),
        )
    }
}
/// Read only the explicitly selected SPL set, refusing a mismatched returned set before caching.
pub fn get(leg: &Leg<'_>, set: &DrugId) -> Result<Page, RequestError> {
    if !biomcp_types::DrugSource::OpenfdaLabel.accepts(set) {
        return Err(biomcp_fetch::bad_reply(Source::OpenfdaLabel, Some(200)));
    }
    let found = page(
        leg,
        &format!("openfda.spl_set_id:{}", literal(&set.to_string())),
        1,
        0,
        Some(set),
    )?;
    if !found.window.rows.is_empty() {
        return Ok(found);
    }
    page(
        leg,
        &format!("set_id:{}", literal(&set.to_string())),
        1,
        0,
        Some(set),
    )
}
fn page(
    leg: &Leg<'_>,
    selector: &str,
    limit: u32,
    offset: u32,
    set: Option<&DrugId>,
) -> Result<Page, RequestError> {
    let mut args = vec![
        ("search", Arg::Text(selector)),
        ("limit", Arg::Num(limit.into())),
        ("sort", Arg::Text("effective_time:desc")),
    ];
    if offset > 0 {
        args.push(("skip", Arg::Num(offset.into())));
    }
    let (reply, metadata) = crate::openfda::page(
        Source::OpenfdaLabel,
        leg,
        &LABEL,
        &args,
        offset,
        limit,
        &|reply| match reply {
            raw::Response::Page { meta, results }
                if meta.results.skip != offset
                    || meta.results.limit != limit
                    || set.is_some_and(|set| results.iter().any(|r| r.set_id != *set)) =>
            {
                Err(BadReply)
            }
            _ => Ok(()),
        },
    )
    .map(|received| (received.value, received.meta))?;
    let (records, total, updated) = match reply {
        raw::Response::Page { meta, results } => (results, meta.results.total, meta.last_updated()),
        raw::Response::Absent { .. } => (Vec::new(), 0, None),
    };
    let problems = records
        .iter()
        .flat_map(|r| r.problems.iter().cloned())
        .collect();
    let received = records.len() as u32;
    Ok(Page {
        window: crate::NativeWindow::new(
            records.into_iter().map(map::Record).collect(),
            offset,
            limit,
            Some(total),
            received,
            crate::Refusal::None,
        ),
        updated,
        problems,
        metadata,
    })
}

pub(super) fn with_empty_date(
    leg: &Leg<'_>,
    page: Result<Page, RequestError>,
) -> Result<Page, RequestError> {
    page.map(|mut page| {
        if page.window.total().unwrap_or(0) == 0 && page.updated.is_none() {
            page.updated = crate::openfda::date::ensure_empty(leg, &LABEL);
        }
        page
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
