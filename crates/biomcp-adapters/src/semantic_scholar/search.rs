use crate::native_text::NativeText;
use crate::{
    mapped::{Problems, record},
    raw::Field,
};
use biodata::{ArticleIdentity, AuthorByline, Doi, Pmcid, Pmid, SemanticScholarId};
use biomcp_fetch::{Input, Read};

use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, Reply, RequestError};
use serde::Deserialize;
mod paper;
mod receive;
const SEARCH: Endpoint = super::SPEC.get("/paper/search").fresh(Freshness::Days(1));
/// A native search window, before duplicate suppression or DOI resolution.
#[derive(Debug, Deserialize)]
#[serde(from = "RawSearch")]
pub struct Search {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Whole source-reported result count.
    pub total: u64,
    /// Native result order.
    pub data: Vec<Paper>,
    /// Rejected paper identities without invented fallback IDs.
    pub problems: Vec<biomcp_types::Problem>,
    received: usize,
}
#[derive(Deserialize)]
struct RawSearch {
    total: u64,
    data: Vec<Field<Paper>>,
}
/// Common paper metadata shared by search and graph expansion.
#[derive(Debug, Deserialize)]
#[serde(from = "RawPaper")]
pub struct Paper {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Stable source identity, never a title-derived fallback.
    pub paper_id: Option<SemanticScholarId>,
    /// The PMID, PMCID and DOI the source reports, when it reports any.
    pub external_ids: Option<ArticleIdentity>,
    /// The paper's title, venue, publication date and byline as BioData's citation record;
    /// absent when the row has no title.
    pub citation: Option<biodata::ArticleCitation>,
    problems: Vec<biomcp_types::Problem>,
    // Reported with the row it becomes, never in the identities the page discovers.
    citation_problems: Vec<biomcp_types::Problem>,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPaper {
    paper_id: Option<SemanticScholarId>,
    external_ids: Option<Field<RawIds>>,
    title: Option<Field<NativeText>>,
    venue: Option<Field<String>>,
    year: Option<Field<u16>>,
    publication_date: Option<Field<crate::source_date::InputDate>>,
    authors: Option<Field<Vec<Field<RawAuthor>>>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct RawIds {
    #[serde(rename = "PubMed")]
    pub(super) pubmed: Option<Field<Pmid>>,
    #[serde(rename = "PubMedCentral")]
    pub(super) pmc: Option<Field<String>>,
    #[serde(rename = "DOI")]
    pub(super) doi: Option<Field<Doi>>,
}
pub(super) fn parse_pmcid(value: &str) -> Result<Pmcid, biodata::Error> {
    if value.starts_with("PMC") {
        value.parse()
    } else {
        format!("PMC{value}").parse()
    }
}

#[derive(Debug, Deserialize)]
struct RawAuthor {
    #[serde(rename = "authorId")]
    id: Option<Field<biodata::SemanticScholarAuthorId>>,
    name: Option<Field<NativeText>>,
}
impl From<RawPaper> for Paper {
    fn from(raw: RawPaper) -> Self {
        let mut p = Problems {
            source: biomcp_types::Source::SemanticScholar,
            record: raw.paper_id.as_ref().and_then(record),
            list: Vec::new(),
        };
        let mut refusals = crate::Refusal::None;
        let external_ids = p.field("external_ids", raw.external_ids).and_then(|ids| {
            let pmc = p
                .field("pmcid", ids.pmc)
                .and_then(|id| p.optional("pmcid", Some(parse_pmcid(&id))));
            let pmid: Option<Pmid> = p.field("pmid", ids.pubmed);
            let doi: Option<Doi> = p.field("doi", ids.doi);
            // A paper with none of these identifiers has no identity beyond its paper ID.
            if pmid.is_none() && doi.is_none() && pmc.is_none() {
                return None;
            }
            p.optional(
                "external_ids",
                Some(ArticleIdentity::new(None, pmid, doi, pmc, None)),
            )
        });
        let authors = p.field("authors", raw.authors).map(|rows| {
            rows.into_iter()
                .filter_map(|r| {
                    let r = p.record("authors", r, &mut refusals)?;
                    Some({
                        let mut record = AuthorByline::default();
                        record.id = p.field("authors.id", r.id);
                        record.name = p.source_field("authors.name", r.name);
                        record
                    })
                })
                .collect()
        });
        let stated = paper::Stated {
            title: p.field("title", raw.title),
            venue: p.field("venue", raw.venue),
            year: p.field("year", raw.year),
            date: p.field("date", raw.publication_date).map(Into::into),
            authors,
        };
        let mut read = Problems {
            source: p.source,
            record: p.record.clone(),
            list: Vec::new(),
        };
        let citation = stated.citation(external_ids.as_ref(), &mut read);
        Self {
            refusals,
            paper_id: raw.paper_id,
            external_ids,
            citation,
            problems: p.list,
            citation_problems: read.list,
        }
    }
}
impl Reply for Search {
    fn discoveries(&self) -> Option<Vec<biomcp_fetch::Identities>> {
        if self.refusals != crate::Refusal::None {
            return None;
        }
        paper_discoveries(self.data.iter())
    }
    fn check(&self) -> Result<(), BadReply> {
        if self.received > 100 || self.received as u64 > self.total {
            return Err(BadReply);
        }
        Ok(())
    }
}
/// Fetch the first relevance-ordered page using only checked mappings.
pub fn search(
    leg: &Leg<'_>,
    term: &str,
    year: Option<&str>,
    open_access: bool,
) -> Result<Search, RequestError> {
    let mut args = vec![
        ("query", Arg::Text(term)),
        ("limit", Arg::Num(100)),
        (
            "fields",
            Arg::Text("externalIds,title,venue,year,publicationDate,authors"),
        ),
    ];
    if let Some(year) = year {
        args.push(("year", Arg::Text(year)));
    }
    if open_access {
        args.push(("openAccessPdf", Arg::Text("")));
    }
    leg.call(
        &SEARCH,
        Input::Params(&args),
        Read::json().filter_body(&|body| crate::article_rights::semantic::filter(leg, body, None)),
    )
    .map(|received| received.value)
}
pub(super) fn paper_discoveries<'a>(
    papers: impl Iterator<Item = &'a Paper>,
) -> Option<Vec<biomcp_fetch::Identities>> {
    let mut pmids = Vec::new();
    let mut dois = Vec::new();
    for paper in papers {
        if paper.refusals != crate::Refusal::None || !paper.problems.is_empty() {
            return None;
        }
        if let Some(ids) = &paper.external_ids {
            if let Some(pmid) = ids.pmid() {
                pmids.push(pmid.to_string());
            } else if let Some(doi) = ids.doi() {
                dois.push(doi.to_string());
            }
        }
    }
    Some(vec![
        biomcp_fetch::Identities::bounded("pmid", pmids)?,
        biomcp_fetch::Identities::bounded("doi", dois)?,
    ])
}
