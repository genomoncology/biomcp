//! Europe PMC's bounded metadata-only search window.
use crate::native_text::NativeText;
use biomcp_fetch::{Input, Read};
mod access;
mod core;
mod fragment;
use crate::{
    mapped::{Problems, record},
    quotas,
    raw::Field,
};
pub use access::{Access, access};
use biodata::{Doi, EuropePmcId, Pmcid, Pmid};

use biodata::ArticleCitation;
use biomcp_fetch::{
    Arg, BadReply, Endpoint, Freshness, KeyUse, Leg, Reply, RequestError, SourceSpec,
};
use biomcp_types::{ArticleItem, ArticleSort, Source};
pub use core::{core, read};
mod doi;
pub use doi::{by_doi, by_pmcid};
use serde::Deserialize;
use std::time::Duration;
/// Public search policy with a conservative local quota.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "Europe PMC copyright; record-specific licenses",
        url: "https://europepmc.org/help#copyright",
        usage: biomcp_types::Use::PerRecord,
    },
    source: Source::EuropePmc,
    base: "https://www.ebi.ac.uk/europepmc/webservices/rest",
    key: KeyUse::None,
    quota: &quotas::EUROPEPMC,
    // Raised from 15 s for issue 297 to the default command budget, the most a default
    // command allows (1516).
    deadline: Duration::from_secs(20),
    command_budget: None,
};
const SEARCH: Endpoint = SPEC.get("/search").fresh(Freshness::Days(1));
/// Original row positions and metadata, before any duplicate suppression.
#[derive(Debug)]
pub struct Search {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Source-reported whole result count.
    pub count: u64,
    /// The actual fetched rows, including duplicates in their original positions.
    pub items: Vec<ArticleItem>,
    /// Rejected source metadata retained beside the page.
    pub problems: Vec<biomcp_types::Problem>,
}
/// Fetch one metadata page in the requested provider order.
pub fn search(leg: &Leg<'_>, term: &str, sort: ArticleSort) -> Result<Search, RequestError> {
    let raw = search_rows(leg, term, sort)?;
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let items = raw
        .result_list
        .result
        .into_iter()
        .filter_map(|row| {
            if let Some(row) = row.value() {
                row.item(&mut problems, &mut refusals)
            } else {
                refusals = crate::Refusal::Refused;
                crate::mapped::push_problem(&mut problems, Source::EuropePmc, None, "id");
                None
            }
        })
        .collect();
    Ok(Search {
        refusals,
        count: raw.hit_count,
        items,
        problems,
    })
}
fn search_rows(leg: &Leg<'_>, term: &str, sort: ArticleSort) -> Result<Raw, RequestError> {
    let mut args = vec![
        ("query", Arg::Text(term)),
        ("format", Arg::Text("json")),
        ("resultType", Arg::Text("lite")),
        ("pageSize", Arg::Num(100)),
    ];
    if sort == ArticleSort::Date {
        args.push(("sort", Arg::Text("FIRST_PDATE_D desc")));
    }
    Ok(leg
        .call(&SEARCH, Input::Params(&args), Read::<Raw>::json())?
        .value)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    hit_count: u64,
    result_list: Rows,
}
#[derive(Deserialize)]
struct Rows {
    result: Vec<Field<Row>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    id: String,
    source: String,
    pmid: Option<Field<Pmid>>,
    pmcid: Option<Field<Pmcid>>,
    doi: Option<Field<Doi>>,
    title: Option<Field<NativeText>>,
    journal_title: Option<Field<NativeText>>,
    first_publication_date: Option<Field<crate::source_date::InputDate>>,
    author_string: Option<Field<NativeText>>,
    is_open_access: Option<Field<String>>,
}
impl Reply for Raw {
    fn check(&self) -> Result<(), BadReply> {
        if self.result_list.result.len() > 100
            || self.result_list.result.len() as u64 > self.hit_count
        {
            return Err(BadReply);
        }
        Ok(())
    }
}
impl Row {
    fn local_id(&self) -> Result<EuropePmcId, biodata::Error> {
        let id = if self.id.starts_with(&self.source) {
            self.id.clone()
        } else {
            format!("{}{}", self.source, self.id)
        };
        id.parse()
    }
    fn item(
        self,
        problems: &mut Vec<biomcp_types::Problem>,
        refusals: &mut crate::Refusal,
    ) -> Option<ArticleItem> {
        let mut p = Problems {
            source: Source::EuropePmc,
            record: record(&self.id),
            list: Vec::new(),
        };
        let local = p.optional("id", Some(self.local_id()));
        let Some(local) = local else {
            *refusals = crate::Refusal::Refused;
            problems.extend(p.list);
            return None;
        };
        let pmid = p.field("pmid", self.pmid).or_else(|| {
            (self.source == "MED")
                .then(|| p.optional("pmid", Some(self.id.parse())))
                .flatten()
        });
        let pmcid = p.field("pmcid", self.pmcid);
        let doi = p.field("doi", self.doi);
        let key = biomcp_types::row_key(pmid, pmcid, doi.clone(), Some(local.clone()), None);
        let title = p.source_field("title", self.title);
        let journal = p.source_field("journal", self.journal_title);
        let date = p.field("date", self.first_publication_date);
        let authors = p.source_field("authors", self.author_string);
        let open_access = p.field("open_access", self.is_open_access);
        let open_access = match open_access {
            Some(flag) => p.required("open_access", yes_no(&flag)),
            None => None,
        };
        let header = if pmid.is_none() {
            title.map(|title| {
                let mut record = ArticleCitation::new(
                    authors
                        .as_ref()
                        .map_or(0, |s| s.as_str().split(',').count() as u32),
                );
                record.europepmc_id = Some(local);
                record.doi = doi;
                record.pmcid = pmcid;
                record.title = Some(title);
                record.journal = journal;
                record.date = date.map(Into::into);

                record.types_unknown = true;
                record.first_author = authors
                    .as_ref()
                    .and_then(|s| s.as_str().split(',').next())
                    .and_then(|s| p.checked_text("first_author", Some(s.trim())));
                record
            })
        } else {
            None
        };
        problems.extend(p.list);
        Some(ArticleItem {
            text_withheld: None,
            context_license: None,
            key,
            pmid,
            header,
            counts: None,
            open_access_source: open_access.map(|_| Source::EuropePmc),
            access: {
                let mut record = biodata::ArticleAccess::default();
                record.open_access = open_access;
                record
            },
            open_access_not_checked: false,
            license_not_checked: false,
            citation: Default::default(),
            contexts: None,
            found_by: Default::default(),
            sentence: None,
        })
    }
}

// Europe PMC states its open-access flag as Y or N; anything else is a field problem.
fn yes_no(flag: &str) -> Option<bool> {
    match flag {
        "Y" => Some(true),
        "N" => Some(false),
        _ => None,
    }
}

mod query;
pub use query::search_query;

/// Complete source policy and command declaration.
pub(crate) mod decl;
