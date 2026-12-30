use super::consume;
use super::sources;
use crate::{
    Ctx, Outcome, status,
    store::{Pool, Store, StoredItem},
};
use biodata::Text;
use biomcp_adapters::pubmed;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::ReplyBody;
use biomcp_types::{
    ArticleEdgePage, ArticleEdges, ArticlePage, ArticleSearch, ArticleSort, PageInfo, ReplyData,
    Request, Source, StepKind,
};
use std::time::Duration;
#[derive(Clone, Copy)]
pub(super) enum Cursor<'a> {
    Search(&'a ArticleSearch),
    Recommend(&'a biomcp_types::ArticleRecommend),
    Edges(&'a ArticleEdges, bool),
}
impl Cursor<'_> {
    fn sources(self) -> Vec<Source> {
        match self {
            Self::Search(query) => super::next::search_sources(query),
            Self::Recommend(_) => vec![Source::SemanticScholar],
            Self::Edges(query, _) => vec![super::next::edge_source(query)],
        }
    }

    fn offset(self) -> u32 {
        match self {
            Self::Search(q) => q.offset(),
            Self::Recommend(q) => q.offset(),
            Self::Edges(q, _) => q.offset(),
        }
    }
    fn limit(self) -> u32 {
        match self {
            Self::Search(q) => q.limit(),
            Self::Recommend(q) => q.limit(),
            Self::Edges(q, _) => q.limit(),
        }
    }
    fn request(self, offset: u32, pool: Option<Text>) -> Request {
        match self {
            Self::Search(q) => Request::SearchArticle(q.page(offset, pool)),
            Self::Recommend(q) => Request::ArticleRecommend(q.page(offset, pool)),
            Self::Edges(q, true) => Request::ArticleReferences(q.page(offset, pool)),
            Self::Edges(q, false) => Request::ArticleCitations(q.page(offset, pool)),
        }
    }
    fn retry(self, pool: Option<Text>, out: &mut Outcome) {
        let (kind, fresh) = match self {
            Self::Search(_) if pool.is_none() && super::live_search_failure(out) => {
                (StepKind::Restart, false)
            }
            _ => (StepKind::Fresh, true),
        };
        out.next.push(crate::next::Step::run(
            kind,
            &self.sources(),
            self.request(self.offset(), pool),
            fresh,
        ));
    }
}
pub(super) fn read<'a>(
    cx: &Ctx<'a>,
    query: Cursor<'_>,
    store: &mut Store<'a>,
    pool: &Pool,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    if pool
        .sources
        .iter()
        .any(|s| cx.fetch.disabled(s.source) && s.reason != Some(biomcp_types::Reason::Disabled))
    {
        out.sources = withheld_sources(cx, pool);
        crate::status::item(out, false, true, false);
        return Ok(());
    }
    out.dropped |= pool.dropped || pubtator_short(&pool.sources);
    status::append(&mut out.problems, pool.problems.clone());
    let id = pool.info.id.as_str();
    let mut rows = store.page(id, query.offset(), query.limit())?;
    let missing: Vec<_> = rows
        .iter()
        .filter(|r| r.item.header.is_none() && (!r.checked || cx.fresh))
        .filter_map(|r| r.item.pmid)
        .collect();
    // Titles and the access lookup need only the page's PMIDs, so they run together (1046).
    let wanted = super::access::wanted(cx, query, &rows);
    let reads = super::access::read(cx, store.deadline(), &missing, &wanted);
    store.set_deadline(consume(store.deadline(), reads.elapsed, Duration::ZERO));
    if let Some((result, mut report)) = reads.summaries {
        match result {
            Ok(mapped) => {
                out.include_refusals(mapped.refusals);
                // Hosted callers share the stored page, so only this reply names this caller's key.
                let rejected_key = report.rejected_key.take();
                let source = status::source(Source::PubMed, report, None);
                let mut own = source.clone();
                own.notices
                    .extend(rejected_key.and_then(biomcp_adapters::guidance::rejected_key));
                keep_source(out, &own);
                // A refused summary belongs to this page's hydration, not the original pool.
                let saved = crate::publish::keep(
                    store
                        .hydrate(
                            id,
                            &missing,
                            &mapped.value,
                            &mapped.problems,
                            Some(&source),
                            false,
                        )
                        .map_err(Into::into),
                    out,
                )?;
                if saved.is_some() {
                    rows = store.page(id, query.offset(), query.limit())?;
                } else {
                    for row in &mut rows {
                        give_title(&mut row.item, &mapped.value);
                    }
                    status::append(&mut out.problems, mapped.problems);
                }
            }
            Err(error) => hydration_failed(query, pool, report, error, out)?,
        }
    }
    let (failed_lookups, answered) =
        super::access::settle(store, id, &mut rows, (reads.open, reads.access), out)?;
    filter_stored_text(cx, store, id, &mut rows, out)?;
    super::access::mark_licenses(query, &mut rows, &answered);
    finish(query, pool, rows, out);
    sort_step(query, pool, store, out);
    for source in failed_lookups {
        super::access::failed(source, out);
        if !out.next.iter().any(|step| step.0 == StepKind::Fresh) {
            query.retry(Some(pool.info.id.clone()), out);
        }
    }
    Ok(())
}
const HYDRATION_FAILED_NOTICE: &str =
    "Matched articles were kept; PubMed title hydration failed, so untitled rows omit headers.";

fn disabled(error: RequestError) -> bool {
    matches!(error, RequestError::Source(e) if e.reason == biomcp_types::Reason::Disabled)
}

/// Whether at least one primary searched source other than PubMed answered this pool.
fn has_answered_non_pubmed_source(
    query: Cursor<'_>,
    searched: &[biomcp_types::SourceOutcome],
) -> bool {
    let asked = query.sources();
    searched.iter().any(|s| {
        s.source != Source::PubMed
            && asked.contains(&s.source)
            && matches!(
                s.state,
                biomcp_types::SourceState::Ok | biomcp_types::SourceState::Stale
            )
    })
}

/// Record a failed PubMed title read; return `Err(error)` only when no other asked source answered.
fn hydration_failed(
    query: Cursor<'_>,
    pool: &Pool,
    report: biomcp_fetch::LegReport,
    error: RequestError,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let mut source = status::source(Source::PubMed, report, Some(error));
    let preserve = !disabled(error)
        && status::local(error).is_none()
        && has_answered_non_pubmed_source(query, &pool.sources);
    if preserve {
        source.guide(HYDRATION_FAILED_NOTICE);
    }
    replace_source(out, source, &pool.sources);
    if disabled(error) || preserve {
        Ok(())
    } else {
        crate::status::item(out, false, true, false);
        query.retry(Some(pool.info.id.clone()), out);
        Err(error)
    }
}
fn keep_source(out: &mut Outcome, source: &biomcp_types::SourceOutcome) {
    if let Some(current) = out.sources.iter_mut().find(|s| s.source == Source::PubMed) {
        status::retain_source_state(current, source);
    } else {
        out.sources.push(source.clone());
    }
}
/// A failed title read replaces PubMed's row and keeps what its search reported.
fn replace_source(
    out: &mut Outcome,
    mut source: biomcp_types::SourceOutcome,
    searched: &[biomcp_types::SourceOutcome],
) {
    if let Some(original) = searched.iter().find(|s| s.source == Source::PubMed) {
        source.term = original.term.clone();
        source.count = original.count;
        source.retrieved_count = original.retrieved_count;
        source.notices.extend(original.notices.clone());
    }
    out.sources.retain(|s| s.source != Source::PubMed);
    out.sources.push(source);
}
fn give_title(item: &mut biomcp_types::ArticleItem, headers: &[biodata::ArticleCitation]) {
    if item.header.is_none() {
        item.header = headers.iter().find(|h| h.pmid == item.pmid).cloned();
    }
}
/// Recheck and rewrite retained article text before returning a stored page.
fn filter_stored_text<'a>(
    cx: &Ctx<'a>,
    store: &mut Store<'a>,
    id: &str,
    rows: &mut [StoredItem],
    out: &mut Outcome,
) -> Result<(), RequestError> {
    if cx.fetch.disabled_use(biomcp_types::Use::PerRecord) {
        let leg = cx.fetch.leg(&pubmed::SPEC, store.deadline());
        let started = leg.remaining();
        let mut items: Vec<_> = rows.iter().map(|row| row.item.clone()).collect();
        out.dropped |= biomcp_adapters::article_rights::items(&leg, &mut items);
        let mut changed = Vec::new();
        for (row, item) in rows.iter_mut().zip(items) {
            // An unfinished lookup settles nothing, so its row stays as stored.
            if row.item != item && !biomcp_adapters::article_rights::item_unchecked(&item) {
                changed.push(item.clone());
            }
            row.item = item;
        }
        store.set_deadline(consume(store.deadline(), started, leg.remaining()));
        // Unsaved, the stored text is checked again by the next read of this page.
        super::access::keep(store, id, &changed, out)?;
    }
    Ok(())
}

fn withheld_sources(cx: &Ctx<'_>, pool: &Pool) -> Vec<biomcp_types::SourceOutcome> {
    // Expansion terms and provider warnings can repeat names from a disabled component.
    let expanded = pool
        .sources
        .iter()
        .flat_map(|source| &source.notices)
        .any(|notice| matches!(notice, biomcp_types::SourceNotice::DrugNameSearch { .. }));
    pool.sources
        .iter()
        .cloned()
        .map(|mut s| {
            if expanded {
                s.term = None;
                s.notices.clear();
            }
            if cx.fetch.disabled(s.source) {
                s.set_status(biomcp_types::SourceStatus::Skipped(Some(
                    biomcp_types::Reason::Disabled,
                )));
                s.count = None;
                s.retrieved_count = None;
            }
            s
        })
        .collect()
}
fn finish(query: Cursor<'_>, pool: &Pool, rows: Vec<StoredItem>, out: &mut Outcome) {
    for source in rows.iter().filter_map(|r| r.outcome.as_ref()) {
        if let Some(original) = out.sources.iter_mut().find(|s| s.source == source.source) {
            status::retain_source_state(original, source);
        } else {
            out.sources.push(source.clone());
        }
    }
    let stale = out
        .sources
        .iter()
        .any(|s| s.state == biomcp_types::SourceState::Stale);
    let failed = sources::failed(&out.sources);
    let partial = stale || failed || rows.iter().any(|r| r.item.header.is_none());
    let unresolved = out.status() == biomcp_types::Status::Partial;
    for row in &rows {
        status::append(&mut out.problems, row.problems.clone());
    }
    crate::status::item(out, true, false, partial || unresolved);
    let missing_external = rows
        .iter()
        .any(|r| r.item.pmid.is_none() && r.item.header.is_none());
    let returned = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    let held = u64::from(pool.info.size);
    let total = source_total(query, &pool.sources).unwrap_or(held);
    out.page = Some(PageInfo {
        offset: query.offset(),
        returned,
        total,
        pool: Some(pool.info.clone()),
        truncated: Some(truncated(&pool.sources)),
    });
    let search = matches!(query, Cursor::Search(_));
    let items = rows
        .into_iter()
        .map(|mut r| {
            r.item.open_access_not_checked = search && r.item.access.open_access.is_none();
            r.item.license_not_checked &= search;
            r.item
        })
        .collect();
    out.body = match query {
        Cursor::Search(q) => (ArticlePage {
            items,
            candidates: candidates(out),
        })
        .with_query(q.clone()),
        Cursor::Edges(q, _) => edge_page(q, items),
        Cursor::Recommend(q) => (super::recommend::body(items, held == 0)).with_query(q.clone()),
    };
    actions(query, pool, returned, held, out);
    if let Cursor::Search(search) = query {
        if u64::from(query.offset().saturating_add(returned)) >= held {
            window_end(out);
        }
        super::next::search(search, total, partial, out);
    }
    if partial {
        let asked_failed = out.sources.iter().any(|s| {
            query.sources().contains(&s.source) && s.state == biomcp_types::SourceState::Failed
        });
        query.retry(
            if stale || asked_failed || missing_external {
                None
            } else {
                Some(pool.info.id.clone())
            },
            out,
        );
    }
}

fn sort_step(query: Cursor<'_>, pool: &Pool, store: &Store<'_>, out: &mut Outcome) {
    let Cursor::Search(search) = query else {
        return;
    };
    if search.sort() == ArticleSort::Citations || !super::order::can_suggest(pool, store) {
        return;
    }
    let mut sources = super::next::search_sources(search);
    sources.push(Source::Icite);
    out.next.push(crate::next::Step::run(
        StepKind::Sort,
        &sources,
        Request::SearchArticle(search.ordered(ArticleSort::Citations)),
        false,
    ));
}

// Older named PubTator pools can still show the shortfall in their native source counters.
fn pubtator_short(sources: &[biomcp_types::SourceOutcome]) -> bool {
    sources.iter().any(|source| {
        source.source == Source::PubTator
            && source
                .count
                .zip(source.retrieved_count)
                .is_some_and(|(count, received)| {
                    biomcp_adapters::pubtator::short_prefix(count, received)
                })
    })
}

/// One searched source's own count when it matched more than the retrieved window holds.
/// Several sources' counts are never summed; their union keeps the held size. Only the
/// query's own sources count as searched, so name and title lookups stay out, and a source
/// searched once per name stays in with no single count, so the total is the held size.
fn source_total(query: Cursor<'_>, sources: &[biomcp_types::SourceOutcome]) -> Option<u64> {
    let asked = query.sources();
    let searched: Vec<_> = sources
        .iter()
        .filter(|s| asked.contains(&s.source))
        .collect();
    let [source] = searched.as_slice() else {
        return None;
    };
    source
        .count
        .zip(source.retrieved_count)
        .and_then(|(count, fetched)| (count > u64::from(fetched)).then_some(count))
}
pub(super) fn short_window(source: &biomcp_types::SourceOutcome) -> bool {
    source
        .count
        .zip(source.retrieved_count)
        .is_some_and(|(count, fetched)| count > u64::from(fetched))
}

/// Some source matched more than it returned, or still had graph pages.
fn truncated(sources: &[biomcp_types::SourceOutcome]) -> bool {
    sources.iter().any(|s| {
        short_window(s)
            || s.notices.iter().any(|n| match n {
                biomcp_types::SourceNotice::GraphTruncated { .. } => true,
                biomcp_types::SourceNotice::RequestGuidance { message, .. }
                    if message.as_ref() == sources::NAME_WINDOW =>
                {
                    true
                }
                biomcp_types::SourceNotice::RequestGuidance { message, .. }
                    if s.source == Source::LitSense =>
                {
                    message.as_ref() == biomcp_adapters::litsense::window_notice(true)
                }
                _ => false,
            })
    })
}
/// At the end of the read window, say why rows a source matched past it have no page step.
fn window_end(out: &mut Outcome) {
    for source in &mut out.sources {
        let Some((count, read)) = source
            .count
            .zip(source.retrieved_count)
            .filter(|(count, read)| *count > u64::from(*read))
        else {
            continue;
        };
        let name = biomcp_adapters::registry::display_name(source.source);
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: format!(
                    "{name} matched {count}, but BioMCP reads only its first {read}, so rows past \
                     those can't be paged. Narrow the search to reach them."
                )
                .into(),
                retry_after_seconds: None,
            });
    }
}
/// Page steps stay inside the held window, even when the source matched more.
fn actions(query: Cursor<'_>, pool: &Pool, returned: u32, held: u64, out: &mut Outcome) {
    if let Some(offset) = query
        .offset()
        .checked_add(returned)
        .filter(|offset| u64::from(*offset) < held && returned > 0)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &query.sources(),
            query.request(offset, Some(pool.info.id.clone())),
            false,
        ));
    }
    let items = match &out.body {
        ReplyData::ArticlePage {
            body: Some(page), ..
        } => page.items.as_ref(),
        ReplyData::ArticleEdgePage {
            body: Some(page), ..
        } => page.items.as_ref(),
        _ => &[],
    };
    if let Cursor::Edges(parent, references) = query
        && let Some(item) = items
            .iter()
            .find(|item| item.contexts.as_ref().is_some_and(|c| c.total > 1))
    {
        let input = item.pmid.map(biomcp_types::ArticleInput::Pmid).or_else(|| {
            let key = item.key.as_ref()?;
            key.doi()
                .map(|id| biomcp_types::ArticleInput::Doi(id.clone()))
                .or_else(|| key.pmcid().map(biomcp_types::ArticleInput::Pmcid))
        });
        if let Some(input) = input {
            let (citing, cited) = if references {
                (parent.input().clone(), input)
            } else {
                (input, parent.input().clone())
            };
            let evidence = biomcp_types::ArticleEvidence::new(citing, cited);
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &super::next::evidence_sources(&evidence),
                Request::ArticleEvidence(evidence),
                false,
            ));
        }
    }
    if let Some(first) = items.first()
        && let Some(id) = first.pmid
        && let Some(query) = crate::next::checked(
            biomcp_types::ArticleGet::new(vec![biomcp_types::ArticleInput::Pmid(id)].into()),
            biomcp_types::Source::PubMed,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &super::next::get_sources(&query),
            Request::GetArticle(query),
            false,
        ));
    }
    super::next::authors(out);
}

/// Read the titles a live window lacks, as `read` does for a stored page.
fn live_titles<'a>(
    cx: &Ctx<'a>,
    deadline: &mut Deadline<'a>,
    items: &mut [biomcp_types::ArticleItem],
    out: &mut Outcome,
) {
    let missing: Vec<_> = items
        .iter()
        .filter(|item| item.header.is_none())
        .filter_map(|item| item.pmid)
        .collect();
    if missing.is_empty() || cx.fetch.disabled(Source::PubMed) {
        return;
    }
    let leg = cx.fetch.leg(&pubmed::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let result = pubmed::summaries(&leg, &missing, cx.ncbi_email.as_ref());
    *deadline = consume(*deadline, started, leg.remaining());
    match result {
        Ok(mapped) => {
            out.include_refusals(mapped.refusals);
            keep_source(out, &status::source(Source::PubMed, leg.finish(), None));
            for item in items.iter_mut() {
                give_title(item, &mapped.value);
            }
            status::append(&mut out.problems, mapped.problems);
        }
        Err(error) => {
            let mut source = status::source(Source::PubMed, leg.finish(), Some(error));
            if !disabled(error) {
                source.guide(HYDRATION_FAILED_NOTICE);
            }
            let searched = out.sources.clone();
            replace_source(out, source, &searched);
        }
    }
}

/// Return the checked live window when no retained collection could be written.
pub(super) fn fetched<'a>(
    cx: &Ctx<'a>,
    deadline: &mut Deadline<'a>,
    query: Cursor<'_>,
    items: Vec<biomcp_types::ArticleItem>,
    out: &mut Outcome,
) {
    let held = items.len() as u64;
    let total = source_total(query, &out.sources).unwrap_or(held);
    let cut = truncated(&out.sources);
    let mut items: Box<[_]> = items
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect();
    live_titles(cx, deadline, &mut items, out);
    let untitled = items.iter().any(|item| item.header.is_none());
    if matches!(query, Cursor::Search(_))
        && u64::from(query.offset()).saturating_add(items.len() as u64) >= held
    {
        window_end(out);
    }
    out.page = Some(PageInfo {
        offset: query.offset(),
        returned: items.len() as u32,
        total,
        pool: None,
        truncated: cut.then_some(true),
    });
    out.body = match query {
        Cursor::Search(q) => ArticlePage {
            items,
            candidates: candidates(out),
        }
        .with_query(q.clone()),
        Cursor::Edges(q, _) => edge_page(q, items),
        Cursor::Recommend(q) => super::recommend::body(items, held == 0).with_query(q.clone()),
    };
    status::item(
        out,
        true,
        false,
        untitled || out.status() == biomcp_types::Status::Partial,
    );
}

fn candidates(out: &mut Outcome) -> Vec<biomcp_types::LitVarCandidate> {
    match &mut out.body {
        ReplyData::ArticlePage {
            body: Some(page), ..
        } => std::mem::take(&mut page.candidates),
        _ => Vec::new(),
    }
}

/// iCite pools are sorted by `counts.cited_by` when created; Semantic Scholar pools keep source order.
/// An empty page states no order.
fn edge_page(
    query: &ArticleEdges,
    items: impl Into<Box<[biomcp_types::ArticleItem]>>,
) -> ReplyData {
    let order = match query.source() {
        biomcp_types::EdgeSource::Icite => biomcp_types::EdgeOrder::MostCitedFirst,
        biomcp_types::EdgeSource::SemanticScholar => biomcp_types::EdgeOrder::SourceOrder,
    };
    let items = items.into();
    ArticleEdgePage {
        order: (!items.is_empty()).then_some(order),
        items,
    }
    .with_query(query.clone())
}
