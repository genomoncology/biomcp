//! Native registry discovery; no local clinical interpretation or reordering.
pub mod detail;
pub use detail::{to_trial, to_trial_results};
mod refusals;
/// Reviewed document download origin.
pub(crate) const DOCUMENT_ORIGIN: &str = "https://cdn.clinicaltrials.gov";
fetch! {
use biomcp_fetch::Input;
mod alias;
mod criteria_headings;
pub use alias::alias_notice;
pub mod criteria;
pub mod document;
mod filters;
mod gene;
mod raw;
mod version;
use biodata::Text;
use biomcp_fetch::{Arg, Endpoint, Freshness, KeyUse, Leg, RequestError, SourceSpec};
use biomcp_types::TrialHeader;
use biomcp_types::TrialSearch;
pub use gene::{GeneContext, GeneMention};
use raw::{FirstPage, RawPage};
use std::{collections::BTreeMap, time::Duration};
pub use version::version;
/// Publisher terms apply to this registry; individual records are not a blanket CC0 grant.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Additional(&[DOCUMENT_ORIGIN]),
    user_agent: None,
    source: biomcp_types::Source::ClinicalTrialsGov,
    base: "https://clinicaltrials.gov/api/v2",
    key: KeyUse::None,
    quota: &crate::quotas::CTGOV,
    deadline: Duration::from_secs(15),
    command_budget: None,
    terms: biomcp_fetch::Terms {
        name: "ClinicalTrials.gov attribution and source processing date; publisher terms",
        url: "https://clinicaltrials.gov/about-site/terms-conditions",
        usage: biomcp_types::Use::Attribution,
    },
};
const SEARCH: Endpoint = SPEC.get("/studies").fresh(Freshness::Days(1));
/// Small source processing version endpoint, also the bounded health probe.
pub const VERSION: Endpoint = SPEC.get("/version").fresh(Freshness::Days(1));
/// A native search page with opaque source cursor.
#[derive(Debug)]
pub struct SearchPage {
    /// Actual refused studies or native child records, independent of field problems.
    pub refusals: crate::Refusal,
    /// Native studies consumed before refused identities are filtered.
    pub received: u32,
    /// Source order, untouched.
    pub items: Vec<TrialHeader>,
    /// Rejected nonidentity fields from retained studies.
    pub problems: Vec<biomcp_types::Problem>,
    /// At least one complete native condition list lacks the searched words.
    pub condition_word_mismatch: bool,
    /// Literal gene context in retained source records, without an eligibility assessment.
    pub gene_contexts: Vec<GeneContext>,
    /// Rows whose returned text writes no exact spelling of a widened change, only its codon.
    pub codon_only: Vec<biodata::NctId>,
    /// Codon check failure; `codon_only` then holds the unconfirmed local candidates.
    pub codon_error: Option<RequestError>,
    /// Exact native total.
    pub total: Option<u64>,
    /// Native count lookup failure while page rows remain usable.
    pub count_error: Option<RequestError>,
    /// Exact fallback count parameters, only when the source omitted continuation totals.
    pub count_request: Option<BTreeMap<String, String>>,
    /// Opaque next page.
    pub next: Option<Text>,
}
impl SearchPage {
    /// A count or codon check failure while the page rows remain usable.
    pub fn side_error(&self) -> Option<RequestError> {
        self.count_error.or(self.codon_error)
    }
}
/// Exact parameters; resolved gene text is explicit and attributed to HGNC by the caller.
pub fn parameters(query: &TrialSearch, gene: Option<&str>) -> BTreeMap<String, String> {
    name_parameters(query, gene, query.broader_names(), query.id().copied())
}
fn name_parameters(
    query: &TrialSearch,
    gene: Option<&str>,
    broader_names: bool,
    id: Option<biodata::NctId>,
) -> BTreeMap<String, String> {
    let mut p = filters::base_parameters(query);
    for (name, values) in [
        ("query.cond", query.condition()),
        ("query.intr", query.intervention()),
    ] {
        if !values.is_empty() {
            p.insert(name.into(), alternatives(values));
        }
    }
    filters::name_parameters(query, broader_names, &mut p);
    if let Some(term) = filters::search_term(query, gene) {
        p.insert("query.term".into(), term);
    }
    if let Some(status) = query.status() {
        p.insert("filter.overallStatus".into(), status.as_str().to_owned());
    }
    let advanced = filters::advanced(query, broader_names, id, query.sponsor().map(Text::as_str));
    if !advanced.is_empty() {
        p.insert("filter.advanced".into(), advanced);
    }
    let mut facets = Vec::new();
    if let Some(sex) = query.sex() {
        facets.push(format!(
            "sex:{}",
            match sex {
                biodata::TrialSex::Female => "f",
                biodata::TrialSex::Male => "m",
                biodata::TrialSex::All => "a",
            }
        ));
    }
    if let Some(sponsor) = query.sponsor_type() {
        facets.push(format!("funderType:{}", sponsor.as_str()));
    }
    if !facets.is_empty() {
        p.insert("aggFilters".into(), facets.join(","));
    }
    if let (Some(lat), Some(lon), Some(distance)) = (query.lat(), query.lon(), query.distance()) {
        p.insert(
            "filter.geo".into(),
            format!(
                "distance({},{},{})",
                lat.as_str(),
                lon.as_str(),
                distance.as_str()
            ),
        );
    }
    p
}
/// Read and validate native discovery results before shared cache admission.
pub fn search(
    leg: &Leg<'_>,
    params: &BTreeMap<String, String>,
    conditions: &[Text],
    countries: &[Box<str>],
) -> Result<SearchPage, RequestError> {
    search_page(leg, params, conditions, countries, None, &[], None)
}

pub(super) fn search_page(
    leg: &Leg<'_>,
    params: &BTreeMap<String, String>,
    conditions: &[Text],
    countries: &[Box<str>],
    gene: Option<&str>,
    exact: &[String],
    arms_for: Option<&Text>,
) -> Result<SearchPage, RequestError> {
    let raw = fetch_page(leg, params)?;
    if !countries.is_empty()
        && raw
            .studies
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(crate::raw::Field::as_ref)
            .any(|row| !row.protocol_section.has_country(countries))
    {
        return Err(biomcp_fetch::bad_reply(
            biomcp_types::Source::ClinicalTrialsGov,
            Some(200),
        ));
    }
    let mut total = raw.total_count;
    let mut count_error = None;
    let mut count_request = None;
    if total.is_none() {
        let mut count = params.clone();
        count.remove("pageToken");
        count.insert("pageSize".into(), "1".into());
        match fetch_page(leg, &count) {
            Ok(page) => total = page.total_count,
            Err(error) => count_error = Some(error),
        }
        count_request = Some(count);
    }
    let (condition_word_mismatch, gene_contexts) = raw.search_contexts(conditions, gene);
    // Without the gene's protocol text in the reply, no row can be checked.
    let (codon_only, codon_error) = if gene.is_some() && !exact.is_empty() {
        let candidates = raw.codon_only(exact);
        match search_query::confirm_codon_only(leg, exact, candidates.clone()) {
            Ok(rows) => (rows, None),
            Err(error) => (candidates, Some(error)),
        }
    } else {
        (Vec::new(), None)
    };
    let received = raw.studies.as_ref().map_or(0, |rows| rows.len() as u32);
    let mut rejected = Vec::new();
    let mut refusals = crate::Refusal::None;
    let mapped = raw
        .studies
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| match row.value() {
            Some(row) => Some(row.header(arms_for)),
            None => {
                refusals = crate::Refusal::Refused;
                rejected.push(crate::mapped::problem(SPEC.source, None, "nctId"));
                None
            }
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::ClinicalTrialsGov, Some(200)))?;
    let (items, problems): (Vec<_>, Vec<_>) = mapped
        .into_iter()
        .map(|row| {
            refusals.include(row.refusals);
            (row.value, row.problems)
        })
        .unzip();
    rejected.extend(problems.into_iter().flatten());
    Ok(SearchPage {
        received,
        refusals,
        problems: rejected,
        condition_word_mismatch,
        gene_contexts,
        codon_only,
        codon_error,
        items,
        total,
        count_error,
        count_request,
        next: raw.next_page_token,
    })
}
fn fetch_page(leg: &Leg<'_>, params: &BTreeMap<String, String>) -> Result<RawPage, RequestError> {
    let args: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), Arg::Text(v)))
        .collect();
    if params.contains_key("pageToken") {
        leg.call(
            &SEARCH,
            Input::Params(&args),
            biomcp_fetch::Read::<RawPage>::json(),
        )
        .map(|received| received.value)
    } else {
        leg.call(
            &SEARCH,
            Input::Params(&args),
            biomcp_fetch::Read::<FirstPage>::json(),
        )
        .map(|received| received.value)
        .map(|page| page.0)
    }
}

fn alternatives(values: &[Text]) -> String {
    values
        .iter()
        .map(|value| format!("({})", value.as_str()))
        .collect::<Vec<_>>()
        .join(" OR ")
}

mod search_query;
pub use search_query::{name_fits, search_query, text_search_notice};
mod sponsor_names;
pub use sponsor_names::sponsor_notice;
mod site_count;
pub use site_count::{SiteCounts, site_count};
mod skip;

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
