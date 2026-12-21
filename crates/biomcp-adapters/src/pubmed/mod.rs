//! PubMed native search order and citation metadata, without abstracts.
mod date;
mod efetch;
mod efetch_book;
#[cfg(test)]
mod efetch_book_tests;
mod indexing;
mod map;
#[cfg(all(test, feature = "fetch"))]
mod search_tests;
pub use efetch::FetchedArticle;
pub(crate) use map::publication_type;
#[cfg(feature = "fetch")]
mod raw;
/// Turn a saved PubMed EFetch reply (`efetch.fcgi?db=pubmed&retmode=xml`) into its BioData
/// articles and book chapters, in reply order, with no network. BioMCP's article get decodes the
/// same set the same way.
pub fn to_articles(reply: &[u8]) -> Result<Vec<biodata::Article>, crate::ConvertError> {
    let (articles, _unbound_book) = efetch::records(crate::convert::xml(reply)?)?;
    Ok(articles
        .into_iter()
        .map(|fetched| fetched.article.record)
        .collect())
}
/// Turn a saved PubMed EFetch reply into each citation's BioData indexing record (MeSH headings,
/// keywords, every affiliation and ORCID), in reply order, with no network.
pub fn to_indexing(reply: &[u8]) -> Result<Vec<biodata::ArticleIndexing>, crate::ConvertError> {
    let (articles, _unbound_book) = efetch::records(crate::convert::xml(reply)?)?;
    Ok(articles
        .into_iter()
        .map(|fetched| fetched.indexing)
        .collect())
}
fetch! {
use biomcp_fetch::{Input, Read};
pub use efetch::{FetchedArticles, fetch_articles};
use crate::{Mapped, quotas};
use biodata::Pmid;

use biodata::ArticleCitation;
use biomcp_fetch::{
    Arg, Credential, Endpoint, Freshness, KeyPlace, KeyUse, Leg, RequestError, Secret, SecretName,
    SourceSpec,
};
use biomcp_types::{ArticleSort, Source, SourceNotice};
use std::time::Duration;
/// Shared NCBI E-utilities policy.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NCBI policies; publisher rights in abstracts",
        url: "https://www.ncbi.nlm.nih.gov/home/about/policies/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::PubMed,
    base: "https://eutils.ncbi.nlm.nih.gov/entrez/eutils",
    key: KeyUse::Optional(Credential {
        tier: biomcp_types::KeyTier::Fallback,
        secret: SecretName::NcbiApiKey,
        place: KeyPlace::Query("api_key"),
    }),
    quota: &quotas::NCBI,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const SEARCH: Endpoint = SPEC.get("/esearch.fcgi").fresh(Freshness::Days(1));
// https://www.ncbi.nlm.nih.gov/books/NBK25499/ recommends POST for long ESearch terms.
// Keep conservative GET headroom without reimplementing request percent encoding.
const MAX_GET_TERM_BYTES: usize = 1000;
const SEARCH_POST: Endpoint = SPEC
    .post_form("/esearch.fcgi")
    .idempotent()
    .fresh(Freshness::Days(1));
const SUMMARY: Endpoint = SPEC
    .post_form("/esummary.fcgi")
    .idempotent()
    .fresh(Freshness::Days(1));
/// PubMed's original full requested window and query interpretation.
#[derive(Debug)]
pub struct SearchIds {
    /// Ordered unique checked identities.
    pub ids: Vec<Pmid>,
    /// All matching PubMed records.
    pub count: u64,
    /// PubMed words it could not find.
    pub notices: Vec<SourceNotice>,
    /// Rejected optional notice fields.
    pub problems: Vec<biomcp_types::Problem>,
}
/// Retrieve the application's fixed requested window in the requested native provider order.
pub fn search_ids(
    leg: &Leg<'_>,
    term: &str,
    sort: ArticleSort,
    email: Option<&Secret>,
) -> Result<SearchIds, RequestError> {
    search_ids_with_inputs(leg, term, sort, email, None)
}
/// Preserve the explicit identifier group that built a search term.
pub fn search_ids_with_inputs(
    leg: &Leg<'_>,
    term: &str,
    sort: ArticleSort,
    email: Option<&Secret>,
    inputs: Option<biomcp_fetch::Identities>,
) -> Result<SearchIds, RequestError> {
    let mut params = vec![
        ("db", Arg::Text("pubmed")),
        ("term", Arg::Text(term)),
        ("retmax", Arg::Num(9999)),
        ("retmode", Arg::Text("json")),
        ("tool", Arg::Text("biomcp")),
    ];
    if sort != ArticleSort::Date {
        params.insert(2, ("sort", Arg::Text("relevance")));
    }
    if let Some(email) = email {
        params.push(("email", Arg::Contact(email)));
    }
    let endpoint = if term.len() > MAX_GET_TERM_BYTES {
        &SEARCH_POST
    } else {
        &SEARCH
    };
    let raw = match inputs {
        Some(ids) => leg
            .call(
                endpoint,
                Input::Params(&params),
                Read::<raw::Search>::json().inputs(ids, "term"),
            )
            .map(|received| received.value),
        None => leg
            .call(
                endpoint,
                Input::Params(&params),
                Read::<raw::Search>::json(),
            )
            .map(|received| received.value),
    }?
    .esearchresult;
    Ok(search_result(raw))
}
fn search_result(raw: raw::SearchResult) -> SearchIds {
    let mut problems = crate::mapped::Problems {
        source: Source::PubMed,
        record: None,
        list: Vec::new(),
    };
    let mut notices = Vec::new();
    if let Some(errors) = raw
        .errorlist
        .and_then(|v| problems.required("notices.not_found_words", v.value()))
        && let Some(words) = errors
            .phrasesnotfound
            .and_then(|v| problems.required("notices.not_found_words", v.value()))
    {
        let words: Box<[_]> = words
            .into_iter()
            .filter_map(|v| {
                let s = problems.required("notices.not_found_words", v.value())?;
                problems.text("notices.not_found_words", Some(&s))
            })
            .collect();
        // NCBI sends empty lists on ordinary replies; a notice says something only with words.
        if !words.is_empty() {
            notices.push(SourceNotice::NotFoundWords { words });
        }
    }
    if let Some(warnings) = raw
        .warninglist
        .and_then(|v| problems.required("notices.pubmed_warnings", v.value()))
    {
        for (name, phrases) in warnings {
            if let Some(phrases) =
                problems.required("notices.pubmed_warning.phrases", phrases.value())
            {
                let phrases: Box<[_]> = phrases
                    .into_iter()
                    .filter_map(|v| problems.required("notices.pubmed_warning.phrases", v.value()))
                    .collect();
                if !phrases.is_empty() {
                    notices.push(SourceNotice::PubmedWarning { name, phrases });
                }
            }
        }
    }
    SearchIds {
        ids: raw.idlist,
        count: raw.count,
        notices,
        problems: problems.list,
    }
}
/// Retrieve a selected page's metadata. Each result is joined by checked PMID.
pub fn summaries(
    leg: &Leg<'_>,
    ids: &[Pmid],
    email: Option<&Secret>,
) -> Result<Mapped<Vec<ArticleCitation>>, RequestError> {
    summaries_reply(leg, ids, email).map(|(reply, ids)| map::summaries(reply, &ids))
}
/// Citation author assertions, preserving each paper independently.
pub fn author_summaries(
    leg: &Leg<'_>,
    ids: &[Pmid],
    email: Option<&Secret>,
) -> Result<Mapped<Vec<biomcp_types::AuthorPublication>>, RequestError> {
    let (reply, ids) = summaries_reply(leg, ids, email)?;
    Ok(map::author_summaries(reply, &ids))
}
fn summaries_reply(
    leg: &Leg<'_>,
    ids: &[Pmid],
    email: Option<&Secret>,
) -> Result<(raw::Summary, Vec<Box<str>>), RequestError> {
    let ids: Vec<_> = ids
        .iter()
        .map(|id| id.to_string().into_boxed_str())
        .collect();
    let mut params = vec![
        ("db", Arg::Text("pubmed")),
        ("id", Arg::Ids(&ids)),
        ("retmode", Arg::Text("json")),
        ("tool", Arg::Text("biomcp")),
    ];
    if let Some(email) = email {
        params.push(("email", Arg::Contact(email)));
    }
    let reply = leg
        .call(
            &SUMMARY,
            Input::Params(&params),
            Read::<raw::Summary>::json(),
        )?
        .value;
    Ok((reply, ids))
}

mod query;
pub use query::{has_unmatched_hyphen, open_access, resolve_ids, search_dois, search_query};

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
