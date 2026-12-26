//! Facilities counted over every page of a registry match, each name exactly as registered.
use biodata::{NctId, Text, TrialLocation};
use biomcp_fetch::{Arg, BadReply, Input, Leg, Reply, RequestError};
use biomcp_types::{Source, SourceNotice, TrialSearch, TrialSiteCount, TrialSiteCounts};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// Rows per request; the registry served all sites of 1,000 trials in one reply (live 2026-11-17).
const PAGE_SIZE: usize = 1000;
const FIELDS: &str = "NCTId,LocationFacility,LocationCity,LocationCountry";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SitePage {
    total_count: Option<u64>,
    studies: Option<Vec<Study>>,
    next_page_token: Option<Text>,
}
impl Reply for SitePage {
    fn check(&self) -> Result<(), BadReply> {
        // Only an explicit zero total may leave out the study list.
        let studies = self.studies.as_deref().unwrap_or_default();
        if (self.studies.is_none() && self.total_count != Some(0)) || studies.len() > PAGE_SIZE {
            return Err(BadReply);
        }
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Study {
    protocol_section: Protocol,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol {
    identification_module: Identification,
    contacts_locations_module: Option<Locations>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Identification {
    nct_id: NctId,
}
#[derive(Deserialize)]
struct Locations {
    locations: Option<Vec<Site>>,
}
#[derive(Deserialize)]
struct Site {
    facility: Option<Box<str>>,
    city: Option<Box<str>>,
    country: Option<Box<str>>,
}
type Key = (Box<str>, Option<Box<str>>, Option<Box<str>>);
impl Study {
    /// Each named site once per trial, however often the trial lists it.
    fn sites(self) -> BTreeSet<Key> {
        self.protocol_section
            .contacts_locations_module
            .and_then(|module| module.locations)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|site| site.facility.map(|name| (name, site.city, site.country)))
            .collect()
    }
}

/// The sites of the trials read, and why a later page of the match was not.
#[derive(Debug)]
pub struct SiteCounts {
    /// The counts of the pages read.
    pub counts: TrialSiteCounts,
    /// The failure of a page after the first. The registry had accepted the search by then, so
    /// this is never a refusal of the search itself.
    pub unread: Option<RequestError>,
}

/// Count the facilities of every matched trial and keep the `limit` most.
pub fn site_count(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[Text],
) -> (Result<SiteCounts, RequestError>, Vec<SourceNotice>) {
    let mut notices = Vec::new();
    let mut count = |id| {
        let mut params = super::search_query::resolved_parameters(query, gene, conditions, id);
        params.insert("fields".into(), FIELDS.into());
        params.insert("pageSize".into(), PAGE_SIZE.to_string());
        let found = collect(leg, &params, query.limit())?;
        // Only a successful exact zero permits the registry's broader name search.
        if !super::search_query::broadens_names(query, Some(found.counts.trials_matched)) {
            return Ok(found);
        }
        let mut broader = params.clone();
        super::filters::name_parameters(query, true, &mut broader);
        let advanced = super::filters::advanced(query, true, id, None);
        if advanced.is_empty() {
            broader.remove("filter.advanced");
        } else {
            broader.insert("filter.advanced".into(), advanced);
        }
        notices.push(super::search_query::guidance(format!(
            "ClinicalTrials.gov exact phrase request {params:?} returned zero trials. \
             BioMCP tried the registry's broader name request {broader:?} once."
        )));
        collect(leg, &broader, query.limit())
    };
    let id = query.id().copied();
    let mut result = count(id);
    if let Some(id) = id
        && result
            .as_ref()
            .is_ok_and(|found| found.counts.trials_matched == 0)
    {
        match super::alias::resolve(leg, id) {
            Ok(Some(canonical)) => {
                result = count(Some(canonical));
                if result.is_ok() {
                    notices.push(super::alias_notice(id, canonical));
                }
            }
            Ok(None) => {}
            Err(error) => result = Err(error),
        }
    }
    (result, notices)
}

fn collect(
    leg: &Leg<'_>,
    params: &BTreeMap<String, String>,
    limit: u32,
) -> Result<SiteCounts, RequestError> {
    let pages = read_pages(leg, params.clone())?;
    let facilities_total = pages.sites.len() as u64;
    let mut rows: Vec<_> = pages.sites.into_iter().collect();
    // The key order already sorts by name, city and country; a stable sort keeps it within a count.
    rows.sort_by_key(|(_, trials)| std::cmp::Reverse(*trials));
    rows.truncate(limit as usize);
    let counts = TrialSiteCounts {
        trials_matched: pages.matched,
        trials_read: pages.read,
        facilities_total,
        facilities: rows
            .into_iter()
            .map(|((facility, city, country), trials)| TrialSiteCount {
                site: {
                    let mut record = TrialLocation::default();
                    record.facility = Some(facility);
                    record.city = city;
                    record.country = country;

                    record
                },
                trials,
            })
            .collect(),
    };
    Ok(SiteCounts {
        counts,
        unread: pages.unread,
    })
}

/// What the registry's pages held, up to the first later page that failed.
struct Pages {
    /// Each site's trial count.
    sites: BTreeMap<Key, u64>,
    /// The registry's total for the search.
    matched: u64,
    /// The trials read.
    read: u64,
    unread: Option<RequestError>,
}

/// Read page by page. Only the first page can refuse the search. A part that can't state how many
/// trials it leaves out is a bad reply, not an answer.
fn read_pages(
    leg: &Leg<'_>,
    mut params: BTreeMap<String, String>,
) -> Result<Pages, RequestError> {
    let mut counts = BTreeMap::<Key, u64>::new();
    let mut matched = None;
    let mut seen_trials = BTreeSet::new();
    let mut seen_tokens = BTreeSet::new();
    let mut unread = None;
    loop {
        let page = match fetch(leg, &params) {
            Ok(page) => page,
            Err(error) if !seen_tokens.is_empty() => {
                unread = Some(error);
                break;
            }
            Err(error) => return Err(error),
        };
        if let Some(total) = page.total_count {
            if matched.is_some_and(|earlier| earlier != total) {
                return Err(bad_page());
            }
            matched = Some(total);
        }
        for study in page.studies.unwrap_or_default() {
            if !seen_trials.insert(study.protocol_section.identification_module.nct_id) {
                return Err(bad_page());
            }
            for site in study.sites() {
                *counts.entry(site).or_default() += 1;
            }
        }
        let Some(token) = page.next_page_token else {
            break;
        };
        if !seen_tokens.insert(token.as_str().to_owned()) {
            return Err(bad_page());
        }
        params.insert("pageToken".into(), token.as_str().into());
    }
    let read = seen_trials.len() as u64;
    let matched = matched
        .filter(|&total| total == read || (unread.is_some() && total > read))
        .ok_or_else(bad_page)?;
    // A failed page after an empty match contradicts it, and zero is never a part.
    if unread.is_some() && read == 0 {
        return Err(bad_page());
    }
    Ok(Pages {
        sites: counts,
        matched,
        read,
        unread,
    })
}

fn bad_page() -> RequestError {
    biomcp_fetch::bad_reply(Source::ClinicalTrialsGov, Some(200))
}

fn fetch(leg: &Leg<'_>, params: &BTreeMap<String, String>) -> Result<SitePage, RequestError> {
    let args: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), Arg::Text(v)))
        .collect();
    leg.call(
        &super::SEARCH,
        Input::Params(&args),
        biomcp_fetch::Read::<SitePage>::json(),
    )
    .map(|received| received.value)
}
