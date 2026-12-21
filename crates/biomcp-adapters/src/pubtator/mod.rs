//! PubTator3 abstract annotation export, joined by each document's own PMID.
mod map;
mod raw;
/// Turn a saved PubTator3 BioC JSON export into each document's BioData concepts, one list per
/// document in reply order, most mentioned first, with no network. The article section shows the
/// first twenty of a list.
pub fn to_annotations(
    reply: &[u8],
) -> Result<Vec<Vec<biodata::AnnotatedEntity>>, crate::ConvertError> {
    let export: raw::Export = crate::convert::json(reply)?;
    export.saved()?;
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    Ok(export
        .documents()
        .into_iter()
        .filter_map(crate::raw::Field::value)
        .map(|document| map::entities(document.id, &document, &mut problems, &mut refusals))
        .collect())
}
/// Conservative application batch bound; DOI expansions are batched by the caller.
pub const BATCH_LIMIT: usize = 20;
fetch! {
use biomcp_fetch::{Input, Read};
mod search;
pub use search::{Search, Term, gene_scope, query_term, search, short_prefix};
use crate::{Mapped, quotas};
use biodata::Pmid;
use biomcp_fetch::{Arg, Endpoint, Freshness, KeyUse, Leg, RequestError, SourceSpec};
use biomcp_types::{Annotations, Section, Source};
use std::time::Duration;
/// Public export policy; its quota is local policy, not a claimed provider limit.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NCBI policies; publisher rights in input text",
        url: "https://www.ncbi.nlm.nih.gov/home/about/policies/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::PubTator,
    base: "https://www.ncbi.nlm.nih.gov/research/pubtator3-api",
    key: KeyUse::None,
    quota: &quotas::PUBTATOR,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const EXPORT: Endpoint = SPEC
    .get("/publications/export/biocjson")
    .json_rejections()
    .fresh(Freshness::Days(7));
/// One PMID's independently mapped export section.
#[derive(Debug)]
pub struct ArticleAnnotations {
    /// Requested document identity.
    pub id: Pmid,
    /// Mapped section and optional field problems.
    pub annotations: Mapped<Section<Annotations>>,
}
/// Export unique PMIDs in one bounded request and identify articles outside the index.
pub fn annotations(leg: &Leg<'_>, ids: &[Pmid]) -> Result<Vec<ArticleAnnotations>, RequestError> {
    if ids.is_empty() || ids.len() > BATCH_LIMIT {
        return Err(biomcp_fetch::SourceError {
            source: Source::PubTator,
            reason: biomcp_types::Reason::BadReply,
            status: None,
            tls_cause: None,
            retry_after: None,
        }
        .into());
    }
    let names: Vec<_> = ids
        .iter()
        .map(|id| id.to_string().into_boxed_str())
        .collect();
    let documents = leg
        .call(
            &EXPORT,
            Input::Params(&[("pmids", Arg::Ids(&names))]),
            Read::<raw::Export>::json().filter_body(&|body| {
                crate::article_rights::pubtator::filter(leg, body).or_else(|error| {
                    if raw::Export::missing(body) {
                        Ok(body.to_vec())
                    } else {
                        Err(error)
                    }
                })
            }),
        )?
        .value
        .documents();
    let malformed_identity = documents.iter().any(|v| v.as_ref().is_none());
    let mut results: Vec<_> = ids
        .iter()
        .map(|id| {
            let document = documents
                .iter()
                .filter_map(crate::raw::Field::as_ref)
                .find(|doc| doc.id == *id);
            ArticleAnnotations {
                id: *id,
                annotations: map::document(*id, document),
            }
        })
        .collect();
    if malformed_identity && let Some(first) = results.first_mut() {
        first.annotations.refusals = crate::Refusal::Refused;
        crate::mapped::push_problem(
            &mut first.annotations.problems,
            Source::PubTator,
            None,
            "pmid",
        );
    }
    Ok(results)
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
