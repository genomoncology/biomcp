//! One drug name looked up in each market's own source, one row per market. Each row keeps its
//! source's record, status and date role; no record or date is joined across markets.
use super::market_values::{dated, distinct, kept, row, text};
use crate::drug::{
    cber,
    resolve::{lookup_deadline, within},
};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::drugsfda;
use biomcp_types::{
    DrugGet, DrugHeader, DrugMarket, DrugMarketState, DrugMarkets, DrugMarketsGet, DrugNameMatch,
    DrugSearch, DrugSection, DrugSource, Reason, ReplyBody, ReplyData, Request, Section, Source,
    SourceState, SourceStatus, Status, StepKind,
};

pub(crate) fn get(cx: &Ctx<'_>, query: &DrugMarketsGet) -> Outcome {
    let mut out = status::empty(DrugMarkets::into_reply(query.clone(), None));
    let deadline = lookup_deadline(cx);
    let name = query.input();
    // `--source` reads only that market; its row is the same as in a call that reads them all.
    let mut markets = Vec::new();
    for market in [DrugSource::Drugsfda, DrugSource::Ema, DrugSource::WhoPq] {
        if !query.reads(market) {
            continue;
        }
        let source = market.source();
        if cx.fetch.disabled(source) {
            let mut skipped = row(market);
            skipped.state = DrugMarketState::Failed;
            skipped.reason = Some(Reason::Disabled);
            markets.push(skipped);
            add_source(
                &mut out,
                biomcp_adapters::registry::outcome(
                    source,
                    SourceStatus::Skipped(Some(Reason::Disabled)),
                ),
            );
            continue;
        }
        let cx = within(cx, deadline.remaining());
        markets.push(match market {
            DrugSource::Drugsfda => fda(&cx, name, &mut out),
            DrugSource::Ema => ema(&cx, name, &mut out),
            _ => crate::drug::who::market(&cx, name, &mut out),
        });
    }
    // These rows describe markets for one input. A market with no record still answered.
    let found = markets
        .iter()
        .any(|market| market.state == DrugMarketState::Found);
    status::get(
        &mut out,
        markets.iter().map(|market| match market.state {
            DrugMarketState::Found => Status::Complete,
            DrugMarketState::NoRecord if found => Status::Complete,
            DrugMarketState::NoRecord => Status::Absent,
            DrugMarketState::NotCovered => Status::Partial,
            DrugMarketState::Failed if market.reason == Some(Reason::Disabled) => Status::Partial,
            DrugMarketState::Failed => Status::Failed,
        }),
    );
    crate::drug::aliases::name_evidence::recovery(&mut out, Request::GetDrugMarkets(query.clone()));
    // Recovery first, then list calls, then record calls.
    out.next.sort_by_key(|step| match step.0 {
        StepKind::Sync | StepKind::Fresh => 0,
        StepKind::Disambiguate => 1,
        _ => 2,
    });
    out.body = DrugMarkets {
        markets: markets.into(),
    }
    .with_query(query.clone());
    out
}

fn fda(cx: &Ctx<'_>, name: &Text, out: &mut Outcome) -> DrugMarket {
    let mut row = row(DrugSource::Drugsfda);
    let Some(get) = kept(
        DrugGet::named(name.clone(), DrugSource::Drugsfda),
        Source::Drugsfda,
        "input",
        out,
    ) else {
        return row;
    };
    let product = cber::product(cx, name);
    let sub = if product.is_some() {
        crate::drug::resolve::get(cx, &get)
    } else {
        crate::drug::get(cx, &get)
    };
    absorb(out, &sub);
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &sub.body
    else {
        if let Some(product) = product
            && sub.local.is_none()
            && matches!(sub.body, ReplyData::Usage(_))
        {
            row.state = DrugMarketState::NotCovered;
            row.url = text(&product.url(), Source::PurpleBook, "url", out);
            cber::disclose(cx, product, false, out);
            return row;
        }
        for step in &sub.next {
            if let crate::Action::Run {
                request: Request::GetDrug(get),
                ..
            } = &step.1
                && get.source() == DrugSource::Drugsfda
                && !get.is_name()
                && let Some(approvals) = crate::next::checked(
                    get.for_section(DrugSection::Approvals),
                    Source::Drugsfda,
                    &mut out.problems,
                )
            {
                let next = crate::next::Step::run(
                    StepKind::Disambiguate,
                    &[Source::Drugsfda],
                    Request::GetDrug(approvals),
                    cx.fresh,
                );
                if !out.next.contains(&next) {
                    out.next.push(next);
                }
            }
        }
        let row = unanswered(row, &sub, Source::Drugsfda);
        if row.state == DrugMarketState::NoRecord {
            crate::drug::crl::drugsfda_miss_pivot(cx, Some(name), None, out);
        }
        return row;
    };
    if !requested_name(&mut row, &card.header, name, out, cx.fresh) {
        if row.state == DrugMarketState::NoRecord {
            crate::drug::crl::drugsfda_miss_pivot(cx, Some(name), None, out);
        }
        return row;
    }
    fda_application(cx, name, &card.header, row, out)
}

fn fda_application(
    cx: &Ctx<'_>,
    name: &Text,
    header: &DrugHeader,
    mut row: DrugMarket,
    out: &mut Outcome,
) -> DrugMarket {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&drugsfda::SPEC, deadline).fresh(cx.fresh);
    let result = drugsfda::get(&leg, &header.id);
    let error = result.as_ref().err().copied();
    let read = status::source(Source::Drugsfda, leg.finish(), error);
    command.finish(deadline.remaining());
    let application = match result {
        Ok(page) => page.records.into_iter().next(),
        Err(error) => {
            out.local = out.local.or(status::local(error));
            None
        }
    };
    let Some(application) = application else {
        row.state = DrugMarketState::Failed;
        row.reason = read.reason;
        add_source(out, read);
        return row;
    };
    let candidate = application.candidate();
    row.state = DrugMarketState::Found;
    row.record = text(&candidate.id.to_string(), Source::Drugsfda, "record", out);
    row.name = candidate.application.name;
    row.holder = application.sponsor().cloned();
    row.status = distinct(
        candidate
            .application
            .products
            .iter()
            .filter_map(|p| p.marketing_status.clone()),
    );
    row.first_approval = candidate
        .application
        .original_approval
        .and_then(|first| dated("submission_status_date", first.date, Source::Drugsfda, out));
    row.url = kept(
        drugsfda::application_url(&candidate.id),
        Source::Drugsfda,
        "url",
        out,
    );
    if let Some(get) = crate::next::checked(
        DrugGet::new(candidate.id, DrugSource::Drugsfda)
            .and_then(|get| get.for_section(DrugSection::Approvals)),
        Source::Drugsfda,
        &mut out.problems,
    ) {
        section_step(out, Source::Drugsfda, Request::GetDrug(get), cx.fresh);
    }
    alternatives(out, &row, name, cx.fresh);
    row
}

fn ema(cx: &Ctx<'_>, name: &Text, out: &mut Outcome) -> DrugMarket {
    let mut row = row(DrugSource::Ema);
    let Some(get) = kept(
        DrugGet::named(name.clone(), DrugSource::Ema)
            .and_then(|get| get.for_section(DrugSection::Regulatory)),
        Source::Ema,
        "input",
        out,
    ) else {
        return row;
    };
    let sub = crate::drug::get(cx, &get);
    absorb(out, &sub);
    let ReplyData::DrugRegulatory {
        body: Some(body), ..
    } = &sub.body
    else {
        return unanswered(row, &sub, Source::Ema);
    };
    if !requested_name(&mut row, &body.identity, name, out, cx.fresh) {
        return row;
    }
    row.state = DrugMarketState::Found;
    row.record = text(&body.identity.id.to_string(), Source::Ema, "record", out);
    row.name = body.identity.name.clone();
    row.url = body.identity.url.clone();
    if let Some(Section::Data { data, .. }) = &body.part.regulatory
        && let Some(event) = data.records.first()
    {
        row.holder = event.attribution.submitter.clone();
        row.status = event.status.iter().cloned().collect();
        row.first_approval = event
            .dates
            .iter()
            .find(|date| date.role.as_str() == "marketing_authorisation_date")
            .cloned();
    }
    if let Some(get) = crate::next::checked(
        DrugGet::new(body.identity.id.clone(), DrugSource::Ema)
            .and_then(|get| get.for_section(DrugSection::Regulatory)),
        Source::Ema,
        &mut out.problems,
    ) {
        section_step(out, Source::Ema, Request::GetDrug(get), cx.fresh);
    }
    alternatives(out, &row, name, cx.fresh);
    row
}

/// A source the market could not read, including a stale copy that holds no such name (1087),
/// or one that answered without a record.
fn unanswered(mut row: DrugMarket, sub: &Outcome, source: Source) -> DrugMarket {
    let failed = sub.sources.iter().find(|s| {
        matches!(
            s.state,
            SourceState::Failed | SourceState::Syncing | SourceState::Stale
        )
    });
    if sub.status() == Status::Failed && (failed.is_some() || sub.local.is_some()) {
        row.state = DrugMarketState::Failed;
        row.reason = failed
            .filter(|s| s.source == source)
            .or(failed)
            .and_then(|s| s.reason);
    } else {
        row.matches = Some(0);
    }
    row
}

/// A source-stated retry can return a record for a different name. Keep that lookup runnable
/// and count only matches for the requested name in this row.
fn requested_name(
    row: &mut DrugMarket,
    header: &DrugHeader,
    name: &Text,
    out: &mut Outcome,
    fresh: bool,
) -> bool {
    let Some(resolution) = &header.name_resolution else {
        return true;
    };
    if DrugNameMatch::same_identity(resolution.input.as_str(), name.as_str()) {
        row.matches = Some(resolution.total);
        row.choice = Some(resolution.ranking.clone());
        return true;
    }
    row.matches = Some(0);
    let source = row.source.source();
    if let Some(query) = crate::next::checked(
        DrugMarketsGet::new(resolution.input.clone()).for_source(row.source),
        source,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[source],
            Request::GetDrugMarkets(query),
            fresh,
        ));
    }
    false
}

/// Keep each source read, attribution and problem once, and the sync steps of a market's read.
fn absorb(out: &mut Outcome, sub: &Outcome) {
    for source in &sub.sources {
        add_source(out, source.clone());
    }
    for problem in &sub.problems {
        if !out.problems.contains(problem) {
            out.problems.push(problem.clone());
        }
    }
    out.local = out.local.or(sub.local);
    out.dropped |= sub.dropped;
    for step in sub.next.iter().filter(|step| step.0 == StepKind::Sync) {
        if !out.next.contains(step) {
            out.next.push(step.clone());
        }
    }
}

pub(in crate::drug) fn add_source(out: &mut Outcome, source: biomcp_types::SourceOutcome) {
    if !out
        .sources
        .iter()
        .any(|s| s.source == source.source && s.state == source.state)
    {
        out.sources.push(source);
    }
}

pub(in crate::drug) fn section_step(
    out: &mut Outcome,
    source: Source,
    request: Request,
    fresh: bool,
) {
    out.next.push(crate::next::Step::run(
        StepKind::Section,
        &[source],
        request,
        fresh,
    ));
}

/// When several records match, the call that lists them all.
pub(in crate::drug) fn alternatives(out: &mut Outcome, row: &DrugMarket, name: &Text, fresh: bool) {
    if row.matches.is_some_and(|n| n > 1)
        && let Some(search) = crate::next::checked(
            DrugSearch::named(name.clone(), row.source, 10),
            row.source.source(),
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[row.source.source()],
            Request::SearchDrug(search),
            fresh,
        ));
    }
}
