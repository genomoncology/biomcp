use crate::{Ctx, Outcome, drug::search_names, fan_out, status};
use biodata::Text;
use biomcp_adapters::{europepmc, litvar, pubmed};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{ArticleItem, ArticleSearch, ArticleSource, Source, SourceOutcome, SourceState};
use biomcp_types::{ReplyBody, ResolvedSearch, SearchName};
use std::time::Duration;
pub(super) struct ResultLeg {
    pub(super) dropped: bool,
    pub(super) source: ArticleSource,
    pub(super) outcome: SourceOutcome,
    pub(super) items: Vec<ArticleItem>,
    pub(super) problems: Vec<biomcp_types::Problem>,
    pub(super) dois: Vec<Option<biodata::Doi>>,
    pub(super) elapsed: Duration,
    pub(super) error: Option<RequestError>,
}
pub(super) enum SearchResult {
    Answer,
    Unavailable,
    Items(Vec<ArticleItem>),
}
enum Preparation<'a> {
    Ready(Option<PreparedLitvar<'a>>),
    Answer,
}
pub(super) fn search<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    resolved: &super::term::Resolved,
    drug_names: &[SearchName],
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<SearchResult, RequestError> {
    let mut prepared = match prepare_litvar(cx, query, resolved.symbol.as_deref(), deadline, out) {
        Preparation::Ready(prepared) => prepared,
        Preparation::Answer => return Ok(SearchResult::Answer),
    };
    let queries = drug_queries(query, drug_names);
    let mut results = Vec::new();
    // Keep the worker count bounded by the existing source list, even for many aliases.
    for batch in queries.chunks(query.sources().len()) {
        let start = *deadline;
        let mut batch_results = fetch_batch(cx, batch, resolved, start, &mut prepared);
        let elapsed = batch_results
            .iter()
            .map(|r| r.elapsed)
            .max()
            .unwrap_or_default();
        *deadline = deadline.after_stage(elapsed);
        results.append(&mut batch_results);
    }
    let retried = retry_typed(
        cx,
        query,
        resolved,
        drug_names,
        &mut results,
        deadline,
        &mut prepared,
    );
    if retried && query.sources().iter().all(|source| grouped(*source)) {
        search_names::retract(out);
    }
    resolve_rows(cx, query, &mut results, deadline, out)?;
    let answered = out.status() == biomcp_types::Status::Partial
        || results
            .iter()
            .any(|r| r.error.is_none() || !r.items.is_empty());
    let error = results
        .iter()
        .filter_map(|r| r.error)
        .find(|e| status::local(*e).is_some());
    append_results(out, &results);
    note_request_limit(query, drug_names, out);
    if let Some(error) = error {
        return Err(error);
    }
    if !answered {
        crate::status::item(out, false, true, false);
        return Ok(SearchResult::Unavailable);
    }
    Ok(SearchResult::Items(super::fold::fold(
        results.into_iter().map(|r| (r.source, r.items)).collect(),
        query.sources().len() > 1,
    )))
}
/// Search the typed term where a provider refused the name group, and say so on that provider.
/// True only when every provider taking the group fell back, so none searched the names.
fn retry_typed<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    resolved: &super::term::Resolved,
    names: &[SearchName],
    results: &mut [ResultLeg],
    deadline: &mut Deadline<'a>,
    prepared: &mut Option<PreparedLitvar<'a>>,
) -> bool {
    let Some(input) = query.drug_name_input().filter(|_| names.len() > 1) else {
        return false;
    };
    let mut retried = false;
    let mut all = true;
    for result in results.iter_mut().filter(|r| grouped(r.source)) {
        if !search_names::rejected(result.error.as_ref()) {
            all = false;
            continue;
        }
        // The provider refused the resolver's names, so the typed term alone is sent.
        let batch = [(result.source, search_names::typed_search(query.clone()))];
        if let Some(mut typed) = fetch_batch(cx, &batch, resolved, *deadline, prepared).pop() {
            *deadline = deadline.after_stage(typed.elapsed);
            typed
                .outcome
                .notices
                .push(search_names::typed_only(input, typed.outcome.source));
            *result = typed;
            retried = true;
        } else {
            all = false;
        }
    }
    retried && all
}
/// A provider taking one request per name reports which names it had time for.
fn note_request_limit(query: &ArticleSearch, names: &[SearchName], out: &mut Outcome) {
    let Some(input) = query.drug_name_input() else {
        return;
    };
    let picked = search_names::one_request_each(Some(input), names);
    let terms = search_names::ranked_terms(Some(input), names).len();
    if picked.len() == terms {
        return;
    }
    for source in out
        .sources
        .iter_mut()
        .filter(|s| matches!(s.source, Source::SemanticScholar | Source::LitSense))
        .filter(|s| matches!(s.state, SourceState::Ok | SourceState::Stale))
    {
        source
            .notices
            .push(biomcp_types::SourceNotice::DrugNameSearch {
                input: input.clone(),
                names: SearchName::texts(&picked).into(),
                message: format!(
                    "{} takes one request per name, so it searched {} of {} names.",
                    source.source,
                    picked.len(),
                    terms
                )
                .into(),
            });
    }
}
fn grouped(source: ArticleSource) -> bool {
    matches!(
        source,
        ArticleSource::Pubmed | ArticleSource::Europepmc | ArticleSource::Pubtator
    )
}
fn fetch_batch<'a>(
    cx: &Ctx<'a>,
    batch: &[(ArticleSource, ResolvedSearch<ArticleSearch>)],
    resolved: &super::term::Resolved,
    start: Deadline<'a>,
    prepared: &mut Option<PreparedLitvar<'a>>,
) -> Vec<ResultLeg> {
    let jobs: Vec<Box<dyn FnOnce() -> ResultLeg + Send + '_>> = batch
        .iter()
        .filter_map(|(selector, query)| {
            let job: Box<dyn FnOnce() -> ResultLeg + Send + '_> = match selector {
                ArticleSource::Pubmed => {
                    Box::new(move || pubmed_search(cx, query, &resolved.names, start))
                }
                ArticleSource::Europepmc => Box::new(move || europe_search(cx, query, start)),
                ArticleSource::Litsense => {
                    Box::new(move || super::named::litsense(cx, query, start))
                }
                ArticleSource::Pubtator => {
                    Box::new(move || super::named::pubtator(cx, query, resolved.entrez, start))
                }
                ArticleSource::SemanticScholar => {
                    Box::new(move || super::semantic_scholar::search(cx, query, start))
                }
                ArticleSource::Litvar => {
                    let prepared = prepared.take()?;
                    Box::new(move || litvar_search(prepared))
                }
            };
            Some(job)
        })
        .collect();
    fan_out::run(jobs)
}
fn append_results(out: &mut Outcome, results: &[ResultLeg]) {
    for result in results {
        let repeated = results
            .iter()
            .filter(|other| other.source == result.source)
            .count()
            > 1;
        out.dropped |= result.dropped;
        if repeated
            && let Some(existing) = out
                .sources
                .iter_mut()
                .find(|s| s.source == result.outcome.source)
        {
            status::retain_source_state(existing, &result.outcome);
            existing.count = None;
            existing.retrieved_count = None;
            existing.term = None;
            existing.notices.extend(result.outcome.notices.clone());
        } else {
            out.sources.push(result.outcome.clone());
        }
        status::append(&mut out.problems, result.problems.clone());
    }
    note_overlapping_counts(out, results);
}
pub(super) const NAME_WINDOW: &str =
    "Some drug names matched more articles than BioMCP read. Narrow the search to reach them.";

/// A source searched once per drug name states one count per name. One article can match
/// several names, so those counts overlap; they are never added, and the page total counts
/// the distinct articles read (0979).
fn note_overlapping_counts(out: &mut Outcome, results: &[ResultLeg]) {
    for source in &mut out.sources {
        if source.state == SourceState::Skipped {
            continue;
        }
        let legs: Vec<_> = results
            .iter()
            .filter(|r| r.outcome.source == source.source)
            .collect();
        if legs.len() < 2 {
            continue;
        }
        let counts: Vec<_> = legs
            .iter()
            .filter_map(|r| {
                let count = r.outcome.count?;
                Some(
                    r.outcome
                        .term
                        .as_ref()
                        .map_or_else(|| count.to_string(), |term| format!("\"{term}\" {count}")),
                )
            })
            .collect();
        let counts = if counts.is_empty() {
            String::new()
        } else {
            format!(" ({})", counts.join(", "))
        };
        let name = biomcp_adapters::registry::display_name(source.source);
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: format!(
                    "{name} was searched once per drug name. Its counts per name{counts} \
                     overlap, so BioMCP does not add them; the page total counts the distinct \
                     articles read."
                )
                .into(),
                retry_after_seconds: None,
            });
        // The merged row has no single pair of counters. Keep the shortfall in the
        // stored source notices so every page of this pool reports the same limit.
        if legs
            .iter()
            .any(|leg| super::page::short_window(&leg.outcome))
        {
            source.guide(NAME_WINDOW);
        }
    }
}
// Boolean providers receive one literal OR group. Sentence/ranked providers run each
// source-stated name separately, then the existing pool fold removes duplicate identities.
fn drug_queries(
    query: &ArticleSearch,
    names: &[SearchName],
) -> Vec<(ArticleSource, ResolvedSearch<ArticleSearch>)> {
    // The resolver left the term as typed (fewer than two names), or LitVar, which searches a
    // variant and takes no drug term, is asked: the term is sent as typed.
    let typed = || search_names::typed_search(query.clone());
    query
        .sources()
        .iter()
        .flat_map(|source| {
            if names.len() < 2 {
                return vec![(*source, typed())];
            }
            match source {
                ArticleSource::Pubmed | ArticleSource::Europepmc | ArticleSource::Pubtator => {
                    let group = if *source == ArticleSource::Pubmed {
                        search_names::pubmed_alternatives
                    } else {
                        search_names::alternatives
                    };
                    let expanded = query
                        .drug_name_input()
                        .map_or_else(typed, |input| query.with_drug_term(&group(names, input)));
                    vec![(*source, expanded)]
                }
                ArticleSource::Litvar => vec![(*source, typed())],
                ArticleSource::SemanticScholar | ArticleSource::Litsense => {
                    search_names::one_request_each(query.drug_name_input(), names)
                        .into_iter()
                        .map(|name| (*source, query.with_drug_term(&name)))
                        .collect()
                }
            }
        })
        .collect()
}
fn resolve_rows<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    results: &mut [ResultLeg],
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let mut join_failures = Vec::new();
    for result in results.iter_mut() {
        if result.source == ArticleSource::SemanticScholar
            && result.items.iter().enumerate().any(|(index, item)| {
                item.pmid.is_none()
                    && (result.dois.get(index).is_some_and(Option::is_some)
                        || super::semantic_scholar::doi(item).is_some())
            })
        {
            let resolved = super::semantic_scholar::resolve_dois_with(
                cx,
                &mut result.items,
                deadline,
                &result.dois,
            );
            status::append(&mut out.problems, resolved.problems);
            if let Some(error) = resolved.error {
                if status::local(error).is_some() {
                    return Err(error);
                }
                join_failures.push(resolved.source);
            } else if resolved.source.state != SourceState::Ok {
                join_failures.push(resolved.source);
            } else if !results_have_pubmed(query) {
                out.sources.push(resolved.source);
            }
        }
    }
    for failure in join_failures {
        if let Some(existing) = results
            .iter_mut()
            .find(|r| r.outcome.source == failure.source)
        {
            status::retain_source_state(&mut existing.outcome, &failure);
        } else {
            out.sources.push(failure);
        }
    }
    Ok(())
}
fn pubmed_search<'a>(
    cx: &Ctx<'a>,
    query: &ResolvedSearch<ArticleSearch>,
    names: &[String],
    deadline: Deadline<'a>,
) -> ResultLeg {
    let leg = cx.fetch.leg(&pubmed::SPEC, deadline).fresh(cx.fresh);
    let start = leg.remaining();
    let (result, term) = pubmed::search_query(&leg, query, names, cx.ncbi_email.as_ref());
    let elapsed = start.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    let mut outcome = status::source(Source::PubMed, leg.finish(), error);
    outcome.term = Text::new(&term).ok();
    let dropped = false;
    let mut problems = Vec::new();
    let items = match result {
        Ok(ids) => {
            outcome.count = Some(ids.count);
            outcome.retrieved_count = Some(ids.ids.len() as u32);
            outcome.notices.extend(ids.notices);
            problems.extend(ids.problems);
            ids.ids
                .into_iter()
                .map(|id| ArticleItem {
                    text_withheld: None,
                    context_license: None,
                    key: biomcp_types::pubmed_key(id),
                    pmid: Some(id),
                    header: None,
                    counts: None,
                    open_access_source: None,
                    open_access_not_checked: false,
                    license_not_checked: false,
                    access: Default::default(),
                    citation: Default::default(),
                    contexts: None,
                    found_by: Default::default(),
                    sentence: None,
                })
                .collect()
        }
        Err(_) => Vec::new(),
    };
    ResultLeg {
        dropped,
        problems,
        source: ArticleSource::Pubmed,
        outcome,
        items,
        dois: Vec::new(),
        elapsed,
        error,
    }
}
fn europe_search<'a>(
    cx: &Ctx<'a>,
    query: &ResolvedSearch<ArticleSearch>,
    deadline: Deadline<'a>,
) -> ResultLeg {
    let leg = cx.fetch.leg(&europepmc::SPEC, deadline).fresh(cx.fresh);
    let start = leg.remaining();
    let (result, term, notices) = europepmc::search_query(&leg, query);
    let elapsed = start.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    let mut outcome = status::source(Source::EuropePmc, leg.finish(), error);
    outcome.term = Text::new(&term).ok();
    outcome.notices.extend(notices);
    let mut dropped = false;
    let mut problems = Vec::new();
    let items = match result {
        Ok(reply) => {
            dropped |= reply.refusals == biomcp_adapters::Refusal::Refused;
            outcome.count = Some(reply.count);
            outcome.retrieved_count = Some(reply.items.len() as u32);
            problems = reply.problems;
            reply.items
        }
        Err(_) => Vec::new(),
    };
    ResultLeg {
        dropped,
        problems,
        source: ArticleSource::Europepmc,
        outcome,
        items,
        dois: Vec::new(),
        elapsed,
        error,
    }
}
pub(super) fn failed(sources: &[SourceOutcome]) -> bool {
    sources.iter().any(|s| s.state == SourceState::Failed)
}

type PreparedLitvar<'a> = (biomcp_fetch::Leg<'a>, Result<litvar::Variant, RequestError>);
fn prepare_litvar<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    gene: Option<&str>,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Preparation<'a> {
    if !query.sources().contains(&ArticleSource::Litvar) {
        return Preparation::Ready(None);
    }
    let leg = cx.fetch.leg(&litvar::SPEC, *deadline).fresh(cx.fresh);
    let start = leg.remaining();
    let result =
        litvar::select(&leg, gene, query.variant().map_or("", Text::as_str)).map(|mapped| {
            out.include_refusals(mapped.refusals);
            out.problems.extend(mapped.problems);
            mapped.value
        });
    *deadline = super::consume(*deadline, start, leg.remaining());
    match result {
        Ok(litvar::Selection::Exact(selected)) => Preparation::Ready(Some((leg, Ok(selected)))),
        Err(error) => Preparation::Ready(Some((leg, Err(error)))),
        Ok(litvar::Selection::Candidates(candidates)) => {
            out.sources
                .push(status::source(Source::LitVar, leg.finish(), None));
            status::item(out, true, false, true);
            if candidates.is_empty() {
                super::empty_litvar::recover(query, out);
            }
            if let Some(source) = out.sources.last_mut() {
                let message = if candidates.is_empty() {
                    "LitVar autocomplete found no selectable variant."
                } else {
                    "LitVar autocomplete could not identify a single variant. Select a candidate to search its publications."
                };
                source.guide(format!(
                    "LitVar searches publications for one exact variant at a time and shows at most {} candidates for selection.",
                    litvar::CANDIDATE_LIMIT
                ));
                source.guide(message);
            }
            let candidates = candidates
                .into_iter()
                .map(|candidate| {
                    // A LitVar ID is checked text, so this always offers the step.
                    if let Some(variant) = crate::next::checked(
                        Text::new(candidate.id.as_str()),
                        Source::LitVar,
                        &mut out.problems,
                    ) {
                        let selected = query
                            .with_source(ArticleSource::Litvar)
                            .with_variant(variant);
                        out.next.push(crate::next::Step::run(
                            biomcp_types::StepKind::Disambiguate,
                            &[Source::LitVar],
                            biomcp_types::Request::SearchArticle(selected),
                            cx.fresh,
                        ));
                    }
                    candidate.details
                })
                .collect();
            out.body = (biomcp_types::ArticlePage {
                items: Box::default(),
                candidates,
            })
            .with_query(query.clone());
            if query.sources() == [ArticleSource::Litvar] {
                Preparation::Answer
            } else {
                Preparation::Ready(None)
            }
        }
    }
}
fn litvar_search((leg, selected): PreparedLitvar<'_>) -> ResultLeg {
    let start = leg.remaining();
    let term = selected
        .as_ref()
        .ok()
        .map(|selected| selected.term().clone());
    let result = selected.and_then(|selected| litvar::publications(&leg, selected));
    let elapsed = start.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    let mut outcome = status::source(Source::LitVar, leg.finish(), error);
    outcome.term = term;
    let mut dropped = false;
    let mut problems = Vec::new();
    let items = match result {
        Ok(litvar::Search {
            term,
            count,
            ids,
            problems: rejected,
            refusals,
        }) => {
            dropped |= refusals == biomcp_adapters::Refusal::Refused;
            problems = rejected;
            outcome.term = Some(term);
            outcome.guide(format!(
                "LitVar searches one exact variant. BioMCP keeps at most {} publication IDs in source order.",
                litvar::PUBLICATION_LIMIT
            ));
            outcome.count = count;
            outcome.retrieved_count = Some(ids.len() as u32);
            ids.into_iter()
                .map(|id| ArticleItem {
                    text_withheld: None,
                    context_license: None,
                    key: biomcp_types::pubmed_key(id),
                    pmid: Some(id),
                    header: None,
                    counts: None,
                    open_access_source: None,
                    open_access_not_checked: false,
                    license_not_checked: false,
                    access: Default::default(),
                    citation: Default::default(),
                    contexts: None,
                    found_by: Default::default(),
                    sentence: None,
                })
                .collect()
        }
        Err(_) => Vec::new(),
    };
    ResultLeg {
        dropped,
        problems,
        source: ArticleSource::Litvar,
        outcome,
        items,
        dois: Vec::new(),
        elapsed,
        error,
    }
}

fn results_have_pubmed(query: &ArticleSearch) -> bool {
    query.sources().contains(&ArticleSource::Pubmed)
}
