//! Canonical DRUGSFDA source declaration.
use biomcp_fetch::{SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Drugsfda,
    base: "https://api.fda.gov/drug/drugsfda.json",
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
mod map;
mod parts;
mod rank;
mod raw;
mod record;
pub use parts::SubmissionRecord;
pub use record::to_approvals;
mod search;
mod whole;
mod wire;
use biodata::{DrugId, Text};
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, ReplyMetadata, RequestError};
use biomcp_types::{DrugFdaSort, DrugSource};
pub use map::{Application, Approval};
pub use rank::SALT_OR_ESTER_RANK;
pub(crate) use raw::date;
pub use search::{NameStep, names_fit, search, search_openfda_names, search_widened};
pub use whole::{Kinds, MOST as WHOLE_MOST, NamePages};
/// The native sort that orders applications by their latest submission status date. The source
/// sorts a many-valued field by its largest value; the application number breaks ties so pages
/// stay stable.
const NEWEST: &str = "submissions.submission_status_date:desc,application_number:asc";
/// How a search orders and windows applications; the default keeps the source's own order.
#[derive(Clone, Copy, Debug, Default)]
pub struct Order<'a> {
    /// Requested order.
    pub sort: Option<DrugFdaSort>,
    /// Inclusive lower bound on the original approval date.
    pub approved_from: Option<biodata::PartialDate>,
    /// Inclusive upper bound on the original approval date.
    pub approved_to: Option<biodata::PartialDate>,
    /// Application types to keep; empty keeps every type.
    pub application_types: &'a [biomcp_types::LabelApplicationType],
    /// No name or applicant selects applications, so the window's submission dates do.
    pub by_date: bool,
}
impl Order<'_> {
    /// Whether BioMCP must read the whole match set: openFDA cannot sort or filter on one
    /// submission of an application.
    fn whole(&self) -> bool {
        self.sort == Some(DrugFdaSort::OriginalApproval)
            || self.approved_from.is_some()
            || self.approved_to.is_some()
    }
}
pub(super) const APPLICATION: Endpoint = SPEC.get("").fresh(Freshness::Days(1)).json_absence();
/// One native application candidate page and its original retrieval metadata.
#[derive(Debug)]
pub struct Page {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Rejected optional source metadata.
    pub problems: Vec<biomcp_types::Problem>,
    /// Native applications, without selecting a first product.
    pub records: Vec<Application>,
    /// Application total, independent of product count: the source's total, or the window's
    /// count when BioMCP read the whole set.
    pub total: u64,
    /// The source's total when BioMCP read the whole match set to order or window it; past
    /// `WHOLE_MOST` nothing beyond the first read is fetched and no rows are returned.
    pub matched: Option<u64>,
    /// How many distinct applications BioMCP read for the whole-set order or window.
    pub read: Option<u64>,
    /// What the window's applications are, when an approval window was asked for.
    pub kinds: Option<Kinds>,
    /// Why the whole set cannot be claimed when pages disagree or repeat IDs.
    pub read_gap: Option<&'static str>,
    /// Actual transport retrieval metadata.
    pub metadata: ReplyMetadata,
    /// Native dataset last_updated date; distinct from record events and retrieval.
    pub updated: Option<biodata::PartialDate>,
}
impl Page {
    /// Whether the source matched any application, before any original approval window.
    pub(crate) fn found(&self) -> bool {
        self.matched.unwrap_or(self.total) > 0
    }
}
use biomcp_types::openfda_phrase as literal;
/// The sponsor-name prefix an applicant selects: the source stores sponsor names in upper case,
/// spelled as openFDA accepts them (Nestlé, NESTLE).
pub fn applicant_prefix(applicant: &Text) -> String {
    biomcp_types::openfda_words(applicant.as_str()).to_uppercase()
}
/// Name resolution uses the existing word selector to retain all exact and approved single-term generic forms.
pub fn search_names(
    leg: &Leg<'_>,
    text: &Text,
    limit: u32,
    offset: u32,
) -> Result<Page, RequestError> {
    let name = literal(text.as_str());
    page(
        leg,
        &format!("products.brand_name:{name} OR products.active_ingredients.name:{name}"),
        Order::default(),
        limit,
        offset,
        None,
    )
}
/// How many applications one reference-drug request names, well inside openFDA's query bound.
const REFERENCE_GROUP: usize = 40;
/// The applications among `applications` that Drugs@FDA marks as a Reference Listed Drug: one
/// with a product whose `reference_drug` is "Yes", the Orange Book designation. Each group of
/// numbers is one search, paged whole; a refused record fails the read, since it may be one.
pub fn reference_listed(leg: &Leg<'_>, applications: &[Text]) -> Result<Vec<String>, RequestError> {
    let mut found = Vec::new();
    for group in applications.chunks(REFERENCE_GROUP) {
        let numbers: Vec<String> = group.iter().map(|a| literal(a.as_str())).collect();
        let selector = format!(
            "application_number:({}) AND products.reference_drug:\"Yes\"",
            numbers.join(" OR ")
        );
        let mut offset = 0;
        loop {
            let page = page(leg, &selector, Order::default(), 50, offset, None)?;
            if page.refusals != crate::Refusal::None {
                return Err(biomcp_fetch::bad_reply(Source::Drugsfda, Some(200)));
            }
            for record in &page.records {
                let listed = record.products().iter().any(|product| {
                    product
                        .reference_drug
                        .as_ref()
                        .is_some_and(|value| value.as_str().eq_ignore_ascii_case("yes"))
                });
                if listed {
                    found.push(record.header().id.to_string());
                }
            }
            offset += page.records.len() as u32;
            if page.records.is_empty() || u64::from(offset) >= page.total {
                break;
            }
        }
    }
    Ok(found)
}
/// The application's Drugs@FDA overview page, which FDA keys by the number without its NDA, ANDA
/// or BLA prefix.
pub fn application_url(id: &DrugId) -> Result<Text, RequestError> {
    let id = id.to_string();
    let number = ["NDA", "ANDA", "BLA"]
        .iter()
        .find_map(|prefix| id.strip_prefix(prefix))
        .ok_or_else(|| biomcp_fetch::bad_reply(Source::Drugsfda, None))?;
    Text::new(&format!(
        "https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&ApplNo={number}"
    ))
    .map_err(|_| biomcp_fetch::bad_reply(Source::Drugsfda, None))
}
/// Read exactly the named native application; reject a wrong identity before caching it.
pub fn get(leg: &Leg<'_>, id: &DrugId) -> Result<Page, RequestError> {
    if !DrugSource::Drugsfda.accepts(id) {
        return Err(biomcp_fetch::bad_reply(Source::Drugsfda, Some(200)));
    }
    page(
        leg,
        &format!("application_number:{}", literal(&id.to_string())),
        Order::default(),
        1,
        0,
        Some(id),
    )
}
fn page(
    leg: &Leg<'_>,
    selector: &str,
    order: Order<'_>,
    limit: u32,
    offset: u32,
    id: Option<&DrugId>,
) -> Result<Page, RequestError> {
    if !(1..=50).contains(&limit) {
        return Err(biomcp_fetch::bad_reply(Source::Drugsfda, Some(200)));
    }
    if order.whole() {
        return whole::page(leg, selector, order, limit, offset);
    }
    let sort = (order.sort == Some(DrugFdaSort::Newest)).then_some(NEWEST);
    read(leg, selector, sort, limit, offset, id)
}
/// One native request, in the source's order or the given native sort.
fn read(
    leg: &Leg<'_>,
    selector: &str,
    sort: Option<&str>,
    limit: u32,
    offset: u32,
    id: Option<&DrugId>,
) -> Result<Page, RequestError> {
    let mut args = vec![
        ("search", Arg::Text(selector)),
        ("limit", Arg::Num(limit.into())),
    ];
    if let Some(sort) = sort {
        args.push(("sort", Arg::Text(sort)));
    }
    if offset > 0 {
        args.push(("skip", Arg::Num(offset.into())));
    }
    let (response, metadata) = crate::openfda::page(
        Source::Drugsfda,
        leg,
        &APPLICATION,
        &args,
        offset,
        limit,
        &|r: &raw::Response| match r {
            raw::Response::Page { meta, results }
                if meta.results.skip != offset
                    || meta.results.limit != limit
                    || id.is_some_and(|id| {
                        meta.results.total != 1
                            || results.iter().any(|r| r.application_number != *id)
                    }) =>
            {
                Err(BadReply)
            }
            _ => Ok(()),
        },
    )
    .map(|received| (received.value, received.meta))?;
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Drugsfda,
        record: None,
        list: Vec::new(),
    };
    let (records, total, updated) = match response {
        raw::Response::Page { meta, results } => (results, meta.results.total, meta.last_updated()),
        raw::Response::Absent { .. } => (Vec::new(), 0, None),
    };
    problems
        .list
        .extend(records.iter().flat_map(|r| r.problems.iter().cloned()));
    let mut refusals = crate::Refusal::None;
    for record in &records {
        refusals.include(record.refusals);
    }
    Ok(Page {
        refusals,
        problems: problems.list,
        records: records.into_iter().map(map::Application).collect(),
        total,
        matched: None,
        read: None,
        kinds: None,
        read_gap: None,
        metadata,
        updated,
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;

/// FDA document downloads retain their API source identity and never send its key.
pub static DOCUMENTS: biomcp_fetch::SourceSpec = biomcp_fetch::SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Drugsfda,
    base: "https://www.accessdata.fda.gov",
    terms: SPEC.terms,
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::OPENFDA,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};
