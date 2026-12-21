//! Bounded PubTator3 native pages; no autocomplete or local score ordering.
use super::SPEC;
use biodata::Pmid;
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, Reply, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::Source;
use serde::Deserialize;
const SEARCH: Endpoint = SPEC.get("/search/").fresh(Freshness::Days(1));
const LIMIT: usize = 100;
/// A retained prefix and any failure that prevented completing its bounded window.
#[derive(Debug)]
pub struct Search {
    /// Native rows before the shared fold removes duplicate papers.
    pub ids: Vec<Pmid>,
    /// Provider's total, separate from our fetched prefix.
    pub count: u64,
    /// The provider did not fill the requested native prefix.
    pub short: bool,
    /// A later-page failure never discards earlier successful pages.
    pub error: Option<RequestError>,
}
/// The native term for one article search, made only from a resolved search (1426).
#[derive(Debug)]
pub struct Term(String);

impl std::ops::Deref for Term {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

/// Fetch until the native-row bound, terminal pagination, repeated page or typed failure.
pub fn search(leg: &Leg<'_>, term: &Term) -> Result<Search, RequestError> {
    let term: &str = term;
    let mut result = Search {
        ids: Vec::new(),
        count: 0,
        short: false,
        error: None,
    };
    let mut previous = Vec::new();
    for page in 1..=LIMIT as u64 {
        let reply = leg
            .call(
                &SEARCH,
                Input::Params(&[("text", Arg::Text(term)), ("page", Arg::Num(page))]),
                Read::<Page>::json()
                    .filter_body(&|body| crate::article_rights::pubtator::search(leg, body)),
            )
            .map(|received| received.value);
        let reply = match reply {
            Ok(reply) => reply,
            Err(error) if page == 1 => return Err(error),
            Err(error) => {
                result.error = Some(error);
                break;
            }
        };
        if page == 1 {
            result.count = reply.count;
        }
        let ids: Vec<_> = reply.results.into_iter().map(|r| r.pmid.0).collect();
        if reply.current != page
            || !ids.is_empty() && ids == previous
            || reply.count != result.count
        {
            result.error = Some(biomcp_fetch::bad_reply(Source::PubTator, None));
            break;
        }
        let limit = reply.page_size.min((LIMIT - result.ids.len()) as u32);
        result.short = crate::native_page_short(
            result.ids.len() as u32,
            limit,
            Some(result.count),
            ids.len() as u32,
        );
        let terminal = ids.is_empty() || page >= reply.total_pages;
        for id in &ids {
            if result.ids.len() < LIMIT {
                result.ids.push(*id);
            }
        }
        previous = ids;
        if terminal {
            result.short |= short_prefix(result.count, result.ids.len() as u32);
        }
        if terminal || result.short || result.ids.len() >= LIMIT {
            break;
        }
        if page == LIMIT as u64 {
            result.error = Some(biomcp_fetch::bad_reply(Source::PubTator, None));
        }
    }
    Ok(result)
}

/// Check source counters against the requested prefix, including in retained search pools.
pub fn short_prefix(count: u64, received: u32) -> bool {
    crate::native_page_short(0, LIMIT as u32, Some(count), received)
}

#[derive(Deserialize)]
struct Page {
    results: Vec<Row>,
    count: u64,
    current: u64,
    total_pages: u64,
    page_size: u32,
}
#[derive(Deserialize)]
struct Row {
    pmid: crate::raw::NumericPmid,
}
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.page_size == 0
            || self.page_size > 100
            || self.results.len() > self.page_size as usize
            || self.current == 0
            || self.results.len() as u64 > self.count
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

/// Compose the native term for checked gene and literal article selectors.
pub fn query_term(
    query: &biomcp_types::ResolvedSearch<biomcp_types::ArticleSearch>,
    entrez: Option<biodata::NcbiGeneId>,
) -> Term {
    Term(
        entrez
            .map(|id| format!("@GENE_{id}"))
            .into_iter()
            .chain([query.words()])
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" AND "),
    )
}

/// Explain the identity required by the native PubTator gene selector.
pub fn gene_scope(outcome: &mut biomcp_types::SourceOutcome) {
    outcome.set_status(biomcp_types::SourceStatus::Skipped(Some(
        biomcp_types::Reason::OutOfScope,
    )));
    outcome.guide("PubTator gene searches require a gene with a checked NCBI Gene ID.");
}
