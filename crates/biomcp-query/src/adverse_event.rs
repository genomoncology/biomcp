//! Explicit adverse-event sources; FAERS widens drug names by default, MAUDE and VAERS stay literal.
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
mod counts;
mod get;
mod names;
mod oversize;
mod reported;
mod suspect;
mod vaers;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{faers, maude};
use biomcp_types::{
    AdverseEventPage, AdverseEventSearch, ReplyData, ReportUnit, Request, Source, StepKind,
};
/// Search report headers through the declared source and its reviewed component admission.
pub(crate) fn search_command(cx: &Ctx<'_>, query: &AdverseEventSearch) -> Outcome {
    if query.source() == biomcp_types::AdverseEventSource::Vaers {
        return vaers::search(cx, query);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let out = if query.widens_drug_names()
        && !cx.fetch.disabled(Source::Faers)
        && !(cx.fetch.disabled(Source::Meddra)
            && (query.reaction().is_some()
                || query
                    .aggregate()
                    .is_some_and(|aggregate| aggregate.required_component().is_some())))
    {
        names::search(cx, query, &mut deadline)
    } else {
        // MAUDE stays literal, and an exact-term FAERS search or one whose names cannot be
        // looked up sends its terms as typed.
        let typed = crate::drug::search_names::typed_search(query.clone());
        search(cx, &typed, query, deadline)
    };
    let mut out = disclose(out, query);
    reported::ask(cx, query, deadline, &mut out);
    command.finish(deadline.remaining());
    out
}
/// Name each typed openFDA value sent as other words (0841), and whether it was searched in an
/// OR group: FAERS ORs the search text with every --drug, MAUDE ORs every --product-code (0976).
fn disclose(mut out: Outcome, query: &AdverseEventSearch) -> Outcome {
    let faers = query.source() == biomcp_types::AdverseEventSource::Faers;
    let source = if faers { Source::Faers } else { Source::Maude };
    let names = usize::from(query.text().is_some()) + query.drug().len();
    let codes = query.product_code().len() > 1;
    let named = [
        ("The search text", query.text(), faers && names > 1),
        ("--manufacturer", query.manufacturer(), false),
        ("--problem", query.problem(), false),
        ("--reaction", query.reaction(), false),
    ];
    let listed = (query.drug().iter().map(|v| ("--drug", Some(v), names > 1))).chain(
        query
            .product_code()
            .iter()
            .map(|v| ("--product-code", Some(v), codes)),
    );
    crate::openfda_text::disclose(&mut out, source, named.into_iter().chain(listed));
    counts_notes(&mut out, query, names);
    if source == Source::Maude
        && query.text().is_some()
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|report| report.source == source)
    {
        report.guide("MAUDE matches generic device names only. Brand searches may miss reports.");
    }
    out
}

/// What a FAERS count counts (1012): every name goes in one query, so a report naming several
/// counts once; seriousnessdeath marks the report, not a reaction, so a death count with
/// --reaction is reports flagged death that list that reaction. Said only when FAERS answered.
fn counts_notes(out: &mut Outcome, query: &AdverseEventSearch, typed: usize) {
    if query.source() != biomcp_types::AdverseEventSource::Faers {
        return;
    }
    let Some(report) = out.sources.iter_mut().find(|report| {
        report.source == Source::Faers
            && matches!(
                report.state,
                biomcp_types::SourceState::Ok | biomcp_types::SourceState::Stale
            )
    }) else {
        return;
    };
    let said = report.notices.iter().any(|notice| {
        matches!(notice, biomcp_types::SourceNotice::DrugNameSearch { message, .. }
            if message.contains(names::COUNTS_ONCE))
    });
    let mut notes = Vec::new();
    if typed > 1 && !said {
        notes.push(format!("The {typed} names went in {}.", names::COUNTS_ONCE));
    }
    if query.serious() == Some(biomcp_types::AdverseEventSerious::Death)
        && query.reaction().is_some()
    {
        notes.push(
            "Counts reports flagged death that list this reaction, not deaths caused by it.".into(),
        );
    }
    for message in notes {
        guidance(report, message);
    }
}

fn guidance(report: &mut biomcp_types::SourceOutcome, message: String) {
    report
        .notices
        .push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
}

fn search<'a>(
    cx: &Ctx<'a>,
    query: &biomcp_types::ResolvedSearch<AdverseEventSearch>,
    navigation_query: &AdverseEventSearch,
    deadline: biomcp_fetch::Deadline<'a>,
) -> Outcome {
    if query
        .aggregate()
        .is_some_and(|aggregate| aggregate.is_received())
    {
        return counts::received(cx, query, navigation_query, deadline);
    }
    if query.aggregate().is_some() {
        return counts::search(cx, query, navigation_query, deadline);
    }
    let source = query.source().source();
    let (selector, report, reply, error) =
        match fetch_reports(cx, source, (query, navigation_query), deadline) {
            ReportFetch::Ready(ready) => *ready,
            ReportFetch::Capped(report, cap) => {
                return suspect::capped(navigation_query, report, cap);
            }
        };
    let mut out = crate::status::finish(
        [crate::status::item_status(false, true, false)],
        crate::status::Parts {
            dropped: false,
            body: report_body(query, selector)
                .with_query(navigation_query.with_reported_drug_role()),
            page: None,
            sources: vec![report],
            problems: Vec::new(),
            next: Vec::new(),
            local: error.and_then(status::local),
        },
    );
    if let Ok(page) = reply {
        let returned = page.items.len() as u32;
        navigation(navigation_query, &page, &mut out);
        unmatched_reaction(
            cx,
            source,
            &page,
            query,
            navigation_query,
            deadline,
            &mut out,
        );
        out.include_refusals(page.refusals);
        out.problems.extend(page.problems);
        oversize::unread(&page.unread, &mut out);
        if let Some(count) = page.reported {
            let count = reported::Reported::Count(count);
            reported::say(navigation_query, page.total, count, &mut out);
        }
        out.page = Some(status::page_info(query.offset(), returned, page.total));
        crate::status::search(&mut out);
        if let ReplyData::AdverseEventPage {
            body: Some(body), ..
        } = &mut out.body
        {
            body.items = Some(page.items.into());
            body.components = page.components;
            body.source_updated = page.updated.map(Into::into);
            body.fetched = page
                .metadata
                .fetched
                .and_then(|value| u64::try_from(value).ok());
        }
    }
    oversize::explain(navigation_query, error, &mut out);
    out
}

type ReadyReports = (
    String,
    biomcp_types::SourceOutcome,
    Result<faers::Page, biomcp_fetch::RequestError>,
    Option<biomcp_fetch::RequestError>,
);

enum ReportFetch {
    Ready(Box<ReadyReports>),
    Capped(biomcp_types::SourceOutcome, faers::CandidateCap),
}

fn fetch_reports<'a>(
    cx: &Ctx<'a>,
    source: Source,
    (query, typed): (
        &biomcp_types::ResolvedSearch<AdverseEventSearch>,
        &AdverseEventSearch,
    ),
    deadline: biomcp_fetch::Deadline<'a>,
) -> ReportFetch {
    let spec = if source == Source::Faers {
        &faers::SPEC
    } else {
        &maude::SPEC
    };
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let (selector, reply) = if source == Source::Faers {
        (faers::expression(query), faers::search(&leg, query, typed))
    } else {
        (
            maude::expression(query),
            maude::search(&leg, query).map(faers::SearchResult::Page),
        )
    };
    let error = reply.as_ref().err().copied();
    let mut report = status::source(source, leg.finish(), error);
    match reply {
        Ok(faers::SearchResult::Page(page)) => {
            if source == Source::Faers {
                empty_faers_search(&mut report, query, &page);
            }
            ReportFetch::Ready(Box::new((selector, report, Ok(page), error)))
        }
        Ok(faers::SearchResult::CandidateCap(cap)) => ReportFetch::Capped(report, cap),
        Err(err) => ReportFetch::Ready(Box::new((selector, report, Err(err), error))),
    }
}

fn report_body(query: &AdverseEventSearch, selector: String) -> AdverseEventPage {
    AdverseEventPage {
        reaction_counts: None,
        received_counts: None,
        reaction_match: query
            .reaction()
            .map(|_| biomcp_types::AdverseEventReactionMatch::PhraseMatch),
        sort: (query.source().source() == Source::Faers)
            .then_some(biomcp_types::AdverseEventReportSort::ReceiptDesc),
        source_query: selector.into_boxed_str(),
        source_updated: None,
        fetched: None,
        items: Some(Box::default()),
        unit: ReportUnit::Reports,
        components: Box::default(),
    }
}

fn empty_faers_search(
    report: &mut biomcp_types::SourceOutcome,
    query: &AdverseEventSearch,
    page: &faers::Page,
) {
    // An unread candidate may be a match, so a zero here is not the source's zero (1479).
    if page.total != 0 || !page.unread.is_empty() {
        return;
    }
    // The suspect role applies a local same-entry filter to the provider's matches.
    if query.drug_role() == biomcp_types::AdverseEventDrugRole::Any {
        report.count = Some(0);
    }
    if query.received_from().is_none() && query.received_to().is_none() {
        return;
    }
    // When the requested range starts after the publisher dataset date, the shared
    // range-after-dataset-date notice explains why the search found nothing (1581).
    if let Some((updated, start)) = page.updated.zip(query.received_from())
        && crate::status::range_starts_after(&updated.to_string(), start).is_some()
    {
        return;
    }
    // openFDA's last_updated is an endpoint update, not the last date covered by its reports.
    // A search ending after that update cannot establish a zero through its requested end.
    if let Some((updated, end)) = page.updated.zip(query.received_to()) {
        let updated = updated.to_string();
        let end = end.to_string();
        // Compare only to the precision the publisher supplied.
        if end
            .get(..updated.len())
            .is_some_and(|end| updated.as_str() < end)
        {
            report.guide(format!(
                "Zero matching reports in the available FAERS data. openFDA last updated FAERS \
                 on {updated}, before the requested end date {end}."
            ));
            return;
        }
    }
    report.guide(
        "Zero matching reports in the available FAERS data. Coverage of the full requested \
         receipt-date range is unknown.",
    );
}

fn unmatched_reaction<'a>(
    cx: &Ctx<'a>,
    source: Source,
    page: &faers::Page,
    query: &biomcp_types::ResolvedSearch<AdverseEventSearch>,
    navigation_query: &AdverseEventSearch,
    deadline: biomcp_fetch::Deadline<'a>,
    out: &mut Outcome,
) {
    if source != Source::Faers
        || page.total != 0
        || !page.unread.is_empty()
        || query.reaction().is_none()
    {
        return;
    }
    let Some(probe) =
        crate::next::checked(query.without_reaction(), Source::Faers, &mut out.problems)
    else {
        return;
    };
    // `query` already holds the resolved literal drug names, so probe those same names.
    let probe = crate::drug::search_names::typed_search(probe);
    let leg = cx.fetch.leg(&faers::SPEC, deadline).fresh(cx.fresh);
    let has_reports = faers::has_reports(&leg, &probe);
    let _ = leg.finish();
    if !matches!(has_reports, Ok(true)) {
        return;
    }
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Faers)
    {
        report.guide(
            "Zero reports matched this reaction, though FAERS has reports for this drug. FAERS \
             uses MedDRA terms in British spelling; list this drug's reported reactions to find \
             the source term.",
        );
    }
    if let Some(reactions) = crate::next::checked(
        navigation_query.reported_reactions(),
        Source::Faers,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Configure,
            &[Source::Faers, Source::Meddra],
            Request::SearchAdverseEvent(reactions),
            false,
        ));
    }
}

/// An unimplemented report get has no source effects until its owning slice lands.
pub(crate) fn unsupported() -> Outcome {
    crate::status::empty(ReplyData::Usage(
        biomcp_types::UsageError::UnsupportedAdverseEvent,
    ))
}

fn navigation(query: &AdverseEventSearch, page: &faers::Page, out: &mut Outcome) {
    let returned = page.items.len() as u32;
    for row in &page.items {
        if let Some(get) = crate::next::checked(
            biomcp_types::AdverseEventGet::new(row.summary.id.clone(), query.source()),
            query.source().source(),
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[query.source().source()],
                Request::GetAdverseEvent(get),
                false,
            ));
        }
    }
    let offset = query.offset().saturating_add(returned);
    if returned > 0 && u64::from(offset) < page.total {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::SearchAdverseEvent(query.at_offset(offset)),
            false,
        ));
    }
}

/// Read an exact FAERS report and its independent retained sections.
pub(crate) fn get(cx: &Ctx<'_>, query: &biomcp_types::AdverseEventGet) -> Outcome {
    if query.source() != biomcp_types::AdverseEventSource::Faers {
        return unsupported();
    }
    get::get(cx, query)
}
