use super::sources::ResultLeg;
use crate::{Ctx, status};
use biodata::{NcbiGeneId, Text};

use biomcp_adapters::{litsense, pubtator};
use biomcp_fetch::Deadline;
use biomcp_types::{ArticleItem, ArticleSearch, ArticleSource, ResolvedSearch, Source};
/// Literal gene input and words remain separate from HGNC's resolved entity join.
pub(super) fn litsense<'a>(
    cx: &Ctx<'a>,
    query: &ResolvedSearch<ArticleSearch>,
    deadline: Deadline<'a>,
) -> ResultLeg {
    let leg = cx.fetch.leg(&litsense::SPEC, deadline).fresh(cx.fresh);
    let start = leg.remaining();
    let (result, term) = litsense::search_query(&leg, query);
    let elapsed = start.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    let mut outcome = status::source(Source::LitSense, leg.finish(), error);
    outcome.term = Text::new(&term).ok();
    let dropped = result
        .as_ref()
        .is_ok_and(|r| r.articles.refusals == biomcp_adapters::Refusal::Refused);
    let (items, problems, capped, no_overlap) = result
        .map(|r| {
            (
                r.articles.value,
                r.articles.problems,
                r.capped,
                r.no_overlap,
            )
        })
        .unwrap_or_default();
    if error.is_none() {
        outcome.guide(if no_overlap {
            litsense::no_overlap_notice()
        } else {
            litsense::window_notice(capped)
        });
        outcome.count = (!capped).then_some(items.len() as u64);
        outcome.retrieved_count = Some(items.len() as u32);
    }
    ResultLeg {
        dropped,
        problems,
        source: ArticleSource::Litsense,
        outcome,
        items,
        dois: Vec::new(),
        elapsed,
        error,
    }
}
pub(super) fn pubtator<'a>(
    cx: &Ctx<'a>,
    query: &ResolvedSearch<ArticleSearch>,
    entrez: Option<NcbiGeneId>,
    deadline: Deadline<'a>,
) -> ResultLeg {
    if query.gene().is_some() && entrez.is_none() && !cx.fetch.disabled(Source::PubTator) {
        let mut outcome =
            biomcp_adapters::registry::outcome(Source::PubTator, biomcp_types::SourceStatus::Ok);
        pubtator::gene_scope(&mut outcome);
        return ResultLeg {
            dropped: false,
            problems: Vec::new(),
            source: ArticleSource::Pubtator,
            outcome,
            items: Vec::new(),
            dois: Vec::new(),
            elapsed: Default::default(),
            error: None,
        };
    }
    let leg = cx.fetch.leg(&pubtator::SPEC, deadline).fresh(cx.fresh);
    let start = leg.remaining();
    let term = pubtator::query_term(query, entrez);
    let result = pubtator::search(&leg, &term);
    let elapsed = start.saturating_sub(leg.remaining());
    let error = result
        .as_ref()
        .err()
        .copied()
        .or_else(|| result.as_ref().ok().and_then(|r| r.error));
    let mut outcome = status::source(Source::PubTator, leg.finish(), error);
    outcome.term = Text::new(&term).ok();
    let dropped = result.as_ref().is_ok_and(|reply| reply.short);
    let items = match result {
        Ok(reply) => {
            outcome.count = Some(reply.count);
            outcome.retrieved_count = Some(reply.ids.len() as u32);
            if reply.short {
                outcome.guide(format!(
                    "PubTator supplied {} rows before the requested search window was filled.",
                    reply.ids.len(),
                ));
            }
            reply
                .ids
                .into_iter()
                .map(|id| ArticleItem {
                    text_withheld: None,
                    context_license: None,
                    key: biomcp_types::pubmed_key(id),
                    pmid: Some(id),
                    found_by: Default::default(),
                    counts: None,
                    open_access_source: None,
                    open_access_not_checked: false,
                    license_not_checked: false,
                    access: Default::default(),
                    citation: Default::default(),
                    contexts: None,
                    header: None,
                    sentence: None,
                })
                .collect()
        }
        Err(_) => Vec::new(),
    };
    ResultLeg {
        dropped,
        problems: Vec::new(),
        source: ArticleSource::Pubtator,
        outcome,
        items,
        dois: Vec::new(),
        elapsed,
        error,
    }
}
