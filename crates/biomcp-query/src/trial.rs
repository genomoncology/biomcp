//! Trial discovery delegates filters, totals and ranking to the named registry.
use biomcp_types::ReplyBody;
mod condition;
mod continuation;
pub mod document;
mod drug_names;
mod gene_notice;
pub(crate) mod get;
mod nci;
#[cfg(test)]
mod page_tests;
mod portable_continuation;
mod site_count;
mod variant_spellings;
use crate::{Action, Ctx, Outcome, status};

use biomcp_adapters::{ctgov, hgnc};
use biomcp_types::GeneResolution;
use biomcp_types::ResolvedSearch;
use biomcp_types::{
    ReplyData, Request, Source, SourceState, Status, StepKind, TrialPage, TrialSearch,
};
/// Every trial search source, in help order.
pub const SOURCES: [biomcp_types::TrialSource; 2] = [
    biomcp_types::TrialSource::Ctgov,
    biomcp_types::TrialSource::Nci,
];
/// The reply schema whose rows a trial search from this source returns.
pub fn reply_schema(source: biomcp_types::TrialSource) -> &'static str {
    use biomcp_types::ResponseBody;
    match source {
        biomcp_types::TrialSource::Ctgov => TrialPage::SCHEMA,
        biomcp_types::TrialSource::Nci => biomcp_types::NciTrialPage::SCHEMA,
    }
}
/// Execute a checked native search without locally screening returned studies.
pub(crate) fn search_bound(cx: &Ctx<'_>, query: &TrialSearch) -> Outcome {
    if query.source() == biomcp_types::TrialSource::Nci {
        return nci::search(cx, query);
    }
    let mut outcome = empty(query);
    if query.offset_too_deep() {
        outcome.body = ReplyData::Usage(biomcp_types::UsageError::offset_too_deep());
        return outcome;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    match continuation::restore(cx, query, deadline) {
        Ok(Some(saved)) => {
            outcome = search(cx, &saved.query, outcome, &mut deadline);
            if let Err(error) = continuation::retain(cx, saved, &mut outcome, deadline) {
                outcome.local = status::local(error);
                status::item(&mut outcome, false, true, false);
            }
        }
        Ok(None) => continuation::unavailable(query, &mut outcome),
        Err(error) => {
            outcome.local = status::local(error);
            status::item(&mut outcome, false, true, false);
        }
    }
    command.finish(deadline.remaining());
    outcome
}
fn search<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    mut outcome: Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Outcome {
    let Some(condition) = condition::resolve(cx, query, &mut outcome, deadline) else {
        return outcome;
    };
    let Some(gene) = gene(cx, query, &mut outcome, deadline) else {
        return outcome;
    };
    let earlier = earlier(&outcome);
    let expanded = drug_names::expand(cx, query, &mut outcome, deadline);
    let widened = variant_spellings::widen(&expanded.query, gene.is_some());
    let leg = cx.fetch.leg(&ctgov::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let conditions = condition
        .as_ref()
        .map_or(query.condition(), std::slice::from_ref);
    if query.site_count() {
        let (q, gene) = (&widened.query, gene.as_deref());
        let mut source =
            site_count::count(leg, q, gene, conditions, earlier, deadline, &mut outcome);
        source.notices.extend(widened.notices);
        outcome.sources.push(source);
        return outcome;
    }
    let changed = !expanded.inputs.is_empty() || !widened.notices.is_empty();
    let call = (gene.as_deref(), conditions, changed);
    let sent = send(&leg, &expanded.typed, &widened.query, call);
    let (result, mut search_notices) = (sent.result, sent.notices);
    let (searched, typed_only) = (&sent.searched, sent.typed_only);
    let rejected = request_rejected(result.as_ref().err());
    let generic_rejected = search_notices.is_empty() && rejected;
    let version = version_and_sponsor_notice(
        &leg,
        searched,
        gene.as_deref(),
        conditions,
        &result,
        &mut search_notices,
    );
    let error = result
        .as_ref()
        .err()
        .or(version.as_ref().err())
        .copied()
        .or_else(|| result.as_ref().ok().and_then(|page| page.side_error()));
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let mut source = status::source(Source::ClinicalTrialsGov, leg.finish(), error);
    source.notices.extend(search_notices);
    source.notices.extend(widened.notices);
    if typed_only {
        retract(&expanded.inputs, &mut source, &mut outcome);
    }
    {
        let stale = source.state == SourceState::Stale;
        let missing = version.is_err() || error.is_some() || stale || sent.unread;
        let (found, identity_failed, unavailable) = item_state(earlier, result.is_ok(), missing);
        crate::status::item(&mut outcome, found, identity_failed, unavailable);
    };
    if let Ok(page) = result {
        if page.condition_word_mismatch {
            condition::word_notice(query, &page, cx.fresh, &mut source, &mut outcome);
        }
        page_notices(searched, gene.as_deref(), &page, &mut source);
        // The registry's token belongs to the request that was sent, so the next page repeats it.
        let repeat = sent.next.as_ref().unwrap_or(query);
        apply_page(query, repeat, cx.fresh, gene.as_deref(), &mut outcome, page);
    }
    if rejected && query.next_page().is_some() {
        continuation::rejected(query, &mut outcome);
    } else if generic_rejected {
        outcome.body = ReplyData::Usage(biomcp_types::UsageError::TextPositionError("query"));
    }
    outcome.local = finish_version(&mut outcome, version, error);
    condition::text_notice(query, &mut source);
    outcome.sources.push(source);
    // A drug-name lookup that did not finish may have left records out (1420).
    crate::drug::search_names::unfinished_lookup(&mut outcome, expanded.failed);
    outcome
}
/// What `send` sent and what came back.
struct Sent {
    result: Result<ctgov::SearchPage, biomcp_fetch::RequestError>,
    notices: Vec<biomcp_types::SourceNotice>,
    /// The registry refused the widened names, so the typed search was sent.
    typed_only: bool,
    /// The search sent.
    searched: ResolvedSearch<TrialSearch>,
    /// What later pages repeat, when it is not the caller's query.
    next: Option<TrialSearch>,
    /// The spellings trials register could not be read, so the reply is partial.
    unread: bool,
}

/// Send the widened search, or the typed one when the registry refused the widened names, each
/// over every letter case trials register for an exact condition (1416).
fn send(
    leg: &biomcp_fetch::Leg<'_>,
    typed: &ResolvedSearch<TrialSearch>,
    widened: &ResolvedSearch<TrialSearch>,
    (gene, conditions, changed): (Option<&str>, &[biodata::Text], bool),
) -> Sent {
    let registered = condition::registered_case(leg, widened, (gene, conditions));
    let spell = |q: &ResolvedSearch<TrialSearch>| {
        (registered.spellings.clone()).and_then(|spellings| q.with_exact_spellings(spellings))
    };
    let mut respelled = spell(widened);
    let first = respelled.as_ref().unwrap_or(widened);
    let (mut result, mut notices) = ctgov::search_query(leg, first, gene, conditions);
    let typed_only = changed && crate::drug::search_names::rejected(result.as_ref().err());
    if typed_only {
        respelled = spell(typed);
        let typed = respelled.as_ref().unwrap_or(typed);
        (result, notices) = ctgov::search_query(leg, typed, gene, conditions);
    }
    if result.is_ok() {
        notices.extend(registered.notice);
    }
    let searched =
        (respelled.clone()).unwrap_or_else(|| if typed_only { typed } else { widened }.clone());
    let next = if changed && !typed_only {
        Some(searched.exact())
    } else {
        respelled.map(|respelled| (*respelled).clone())
    };
    Sent {
        result,
        notices,
        typed_only,
        searched,
        next,
        unread: registered.unread,
    }
}
fn version_and_sponsor_notice(
    leg: &biomcp_fetch::Leg<'_>,
    searched: &biomcp_types::ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[biodata::Text],
    result: &Result<ctgov::SearchPage, biomcp_fetch::RequestError>,
    search_notices: &mut Vec<biomcp_types::SourceNotice>,
) -> Result<
    biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
    biomcp_fetch::RequestError,
> {
    match result {
        Ok(page) => ctgov::version(leg).inspect(|_| {
            if search_notices.is_empty() {
                let notice = ctgov::sponsor_notice(leg, searched, gene, conditions, page);
                search_notices.extend(notice);
            }
        }),
        Err(error) => Err(*error),
    }
}

fn finish_version(
    outcome: &mut Outcome,
    version: Result<
        biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
        biomcp_fetch::RequestError,
    >,
    error: Option<biomcp_fetch::RequestError>,
) -> Option<biomcp_fetch::RequestError> {
    match version {
        Ok(version) => {
            apply_version(outcome, version);
            error.and_then(status::local)
        }
        Err(version_error) => status::local(version_error),
    }
}
fn apply_version(
    outcome: &mut Outcome,
    version: biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
) {
    outcome.problems.extend(version.problems);
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.source_updated = version.value.map(Into::into);
    }
}
/// Whether an earlier source did not answer: a name lookup that did not finish leaves skipped
/// sources, which cost the reply nothing.
fn earlier(outcome: &Outcome) -> bool {
    outcome
        .sources
        .iter()
        .any(|source| source.state != SourceState::Ok)
}
/// The found, identity-failed and unavailable states, counting earlier source outcomes.
fn item_state(earlier: bool, answered: bool, missing: bool) -> (bool, bool, bool) {
    (answered, !answered, answered && (missing || earlier))
}
/// Say the registry searched only the typed terms after refusing the widened request.
fn retract(
    inputs: &[biodata::Text],
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    if !inputs.is_empty() {
        retract_names(inputs, source, outcome);
    }
    variant_spellings::retract(source);
}
/// Say the registry searched only the typed terms after refusing the expanded names.
fn retract_names(
    inputs: &[biodata::Text],
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    crate::drug::search_names::retract(outcome);
    source.notices.extend(
        inputs
            .iter()
            .map(|input| crate::drug::search_names::typed_only(input, Source::ClinicalTrialsGov)),
    );
}
fn page_notices(
    query: &TrialSearch,
    gene: Option<&str>,
    page: &ctgov::SearchPage,
    source: &mut biomcp_types::SourceOutcome,
) {
    if let Some(gene) = gene {
        gene_notice::append(gene, &page.gene_contexts, source);
    }
    intervention_notices(query, &page.items, source);
    source.count = page.total;
    source.retrieved_count = Some(page.items.len() as u32);
    variant_spellings::codon_notice(query, &page.codon_only, page.codon_error.is_some(), source);
    condition::empty_exact(query, page, source);
    empty_acronym_notice(query, page, source);
    source
        .notices
        .extend(ctgov::text_search_notice(query, gene));
}
fn empty_acronym_notice(
    query: &TrialSearch,
    page: &ctgov::SearchPage,
    source: &mut biomcp_types::SourceOutcome,
) {
    if query.acronym().is_some()
        && query.next_page().is_none()
        && (page.total == Some(0) || (page.total.is_none() && page.items.is_empty()))
    {
        source.guide(
            "--acronym searches only ClinicalTrials.gov's registry acronym field. Many trial \
             acronyms appear only in the study title; try general text search with --query \
             (or positional text) instead.",
        );
    }
}
fn request_rejected(error: Option<&biomcp_fetch::RequestError>) -> bool {
    matches!(error, Some(biomcp_fetch::RequestError::Source(error)) if error.status == Some(400))
}

fn intervention_notices(
    query: &TrialSearch,
    rows: &[biomcp_types::TrialHeader],
    source: &mut biomcp_types::SourceOutcome,
) {
    if query.count_only() {
        return;
    }
    for row in rows {
        let omitted = row.interventions.total - row.interventions.items.len() as u64;
        if omitted > 0 {
            source
                .notices
                .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: format!(
                    "Trial {}: interventions omitted: {omitted}; read all registered interventions \
                     with biomcp get trial {} arms.",
                    row.nct_id, row.nct_id,
                )
                .into(),
                retry_after_seconds: None,
            });
        }
    }
}

fn apply_page(
    query: &TrialSearch,
    sent: &TrialSearch,
    fresh: bool,
    symbol: Option<&str>,
    outcome: &mut Outcome,
    mut page: ctgov::SearchPage,
) {
    let refused = page.refusals == biomcp_adapters::Refusal::Refused;
    // A refusal from an earlier stage must survive a clean page.
    outcome.dropped |= refused;
    if refused {
        crate::status::item(outcome, true, false, false);
    }
    if !query.count_only() {
        status::native_page(
            outcome,
            Source::ClinicalTrialsGov,
            query.offset(),
            query.limit(),
            page.total,
            page.received,
        );
    }
    outcome.problems.append(&mut page.problems);
    let short = page.items.len() < query.limit() as usize
        && page
            .total
            .is_some_and(|total| total < u64::from(query.limit()));
    if query.count_only() {
        page.items.clear();
    }
    if short && outcome.status() == Status::Complete {
        outcome.next.extend(
            query
                .wider_searches(symbol.and_then(|value| biodata::Text::new(value).ok()))
                .into_iter()
                .map(|query| {
                    crate::next::Step::run(
                        StepKind::Disambiguate,
                        &[query.source().source()],
                        Request::SearchTrial(query),
                        fresh,
                    )
                }),
        );
    }
    outcome.page = page.total.map(|total| biomcp_types::PageInfo {
        offset: query.offset(),
        returned: page.items.len() as u32,
        total,
        pool: None,
        truncated: None,
    });
    // The registry sends a token on a full last page; only a known total can show that.
    let read = query.offset().saturating_add(page.received);
    let more = page.total.is_none_or(|total| u64::from(read) < total);
    if let Some(token) = page.next.filter(|_| more && !query.count_only()) {
        outcome.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::SearchTrial(sent.at_page(token, read)),
            fresh,
        ));
    }
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.items = (!query.count_only()).then(|| page.items.into());
    }
}
fn empty(query: &TrialSearch) -> Outcome {
    crate::status::finish(
        [crate::status::item_status(false, true, false)],
        crate::status::Parts {
            dropped: false,
            body: (TrialPage {
                items: (!(query.count_only() || query.site_count())).then(Box::default),
                source_updated: None,
                attribution:
                    "ClinicalTrials.gov; source-native discovery, no eligibility assessment".into(),
                gene_resolution: None,
                condition_resolution: None,
                site_counts: None,
            })
            .with_query(query.clone()),
            page: None,
            sources: Vec::new(),
            problems: Vec::new(),
            next: Vec::new(),
            local: None,
        },
    )
}
fn gene<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    outcome: &mut Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Option<Option<String>> {
    let Some(input) = query.gene() else {
        return Some(None);
    };
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let result = crate::gene::resolve(&leg, input);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let error = result.as_ref().err().copied();
    outcome
        .sources
        .push(status::source(Source::Hgnc, leg.finish(), error));
    match result {
        Ok(mapped) => {
            outcome.problems.extend(mapped.problems);
            match mapped.value {
                GeneResolution::Resolved { gene, .. } => Some(Some(gene.symbol.to_string())),
                resolution => {
                    crate::status::item(outcome, true, false, true);
                    if let ReplyData::TrialPage {
                        body: Some(body), ..
                    } = &mut outcome.body
                    {
                        body.gene_resolution = Some(resolution);
                    }
                    None
                }
            }
        }
        Err(error) => {
            outcome.local = status::local(error);
            None
        }
    }
}
