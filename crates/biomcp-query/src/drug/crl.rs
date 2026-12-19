//! openFDA published Complete Response Letters: search by drug name, company or application
//! number, read one letter in bounded text fragments, and link from Drugs@FDA misses.
use super::empty;
use crate::{Ctx, Outcome, status};
use biodata::{PublisherDate, Text};
use biomcp_adapters::fda_crl as source;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    DrugCrlCard, DrugCrlHeader, DrugCrlPage, DrugGet, DrugSearch, DrugSource, PageInfo, Paged,
    ReplyBody, Request, Source, SourceState, Status, StepKind, in_decision_window,
    parse_crl_application,
};
use std::collections::BTreeMap;

/// Static notice on every CRL reply: FDA publishes only a subset of complete response letters.
fn partial_publication_hint() -> Text {
    biodata::text!(
        "FDA publishes only some complete response letters in openFDA; zero matches does not establish that FDA issued no letter."
    )
}

const PARTIAL_PUBLICATION_NOTICE: &str = "FDA publishes only some complete response letters in openFDA; zero matches does not establish that FDA issued no letter.";
const ADDRESS_OMITTED_NOTICE: &str = "The address block is left out; FDA's PDF has it.";
const DRUGSFDA_MISS_NOTICE: &str = "Drugs@FDA lists approved applications; check fda-crl for published FDA complete response letters (FDA publishes only some).";
const SEARCHED: &str = "one complete response letter query";

/// Search openFDA Complete Response Letters by drug name, company or application number, newest
/// letter date first.
pub(super) fn search(cx: &Ctx<'_>, q: &DrugSearch) -> Outcome {
    let mut out = empty(
        (DrugCrlPage {
            total: 0,
            items: Box::default(),
            source_updated: None,
            hint: None,
        })
        .with_query(q.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let query = q;
    let fits = |names: &[biomcp_types::SearchName]| source::names_fit(q, names);
    let mut widened = match super::widen::begin(cx, q, &mut deadline, fits, &mut out) {
        super::widen::Start::Typed => None,
        super::widen::Start::Widened(saved) => Some(saved),
        super::widen::Start::Answered => return out,
    };
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let result = match widened.as_mut() {
        Some(saved) => widened_page(&leg, q, saved),
        None => source::search_names(&leg, q, &typed(q)),
    };
    let error = match result {
        Ok(page) => {
            let sent = super::widen::retain(cx, q, widened.as_ref(), deadline, true, &mut out);
            reply_page(cx.fresh, &sent, page, &mut out);
            None
        }
        Err(error) => Some(error),
    };
    finish(&mut out, leg, error);
    status::search(&mut out);
    if let Some(saved) = widened {
        super::widen::finish(query, saved, SEARCHED, &mut out);
    }
    if out.page.is_some()
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|report| report.source == Source::FdaCrl)
    {
        report.guide("Newest complete response letter date first.");
    }
    command.finish(deadline.remaining());
    out
}

fn reply_page(fresh: bool, q: &DrugSearch, page: source::Page, out: &mut Outcome) {
    let returned = page.items.len() as u32;
    let found = returned != 0 || page.refusals == biomcp_adapters::Refusal::Refused;
    crate::status::item(out, found, false, false);
    out.problems = page.problems;
    out.include_refusals(page.refusals);
    record_steps(fresh, &page.items, out);
    if let Some(offset) = q
        .offset()
        .checked_add(page.consumed)
        .filter(|n| page.consumed > 0 && u64::from(*n) < page.total)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::FdaCrl],
            Request::SearchDrug(q.at_offset(offset)),
            fresh,
        ));
    }
    out.page = Some(PageInfo {
        offset: q.offset(),
        returned,
        total: page.total,
        pool: None,
        truncated: None,
    });
    out.body = (DrugCrlPage {
        total: page.total,
        items: page.items,
        source_updated: page.updated.map(Into::into),
        hint: Some(partial_publication_hint()),
    })
    .with_query(q.clone());
}

/// Read one published Complete Response Letter by application number (with or without space),
/// PDF file name, or drug name, returning one bounded 6,144-byte text fragment at a time.
pub(super) fn get(cx: &Ctx<'_>, q: &DrugGet) -> Outcome {
    let mut out = empty(DrugCrlCard::into_reply(q.clone(), None));
    if !q.sections().is_empty() {
        return super::rejected_input(DrugSource::FdaCrl, "section", out);
    }
    let (selector, lookup) = lookup_selector(q.input().as_str());
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let result = source::fetch_letters(&leg, &selector);
    let mut later_mentions = None;
    let error = match result {
        Ok(fetched) => {
            later_mentions = populate_card(cx.fresh, q, fetched, lookup, &mut out);
            None
        }
        Err(error) => Some(error),
    };
    finish(&mut out, leg, error);
    if out.status() == Status::Absent
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|report| report.source == Source::FdaCrl)
    {
        if let Some(count) = later_mentions {
            report.guide(later_mentions_notice(q.input().as_str(), count));
        }
        report.guide(PARTIAL_PUBLICATION_NOTICE);
    }
    command.finish(deadline.remaining());
    out
}

#[derive(Clone, Copy)]
enum Lookup<'a> {
    Application,
    FileName(&'a str),
    Name(&'a str),
}

fn later_mentions_notice(name: &str, count: u64) -> String {
    if count == 1 {
        format!(
            "No published FDA complete response letter names {name:?} in its opening. 1 letter mentions it further on and may be about another drug; follow next to search fda-crl."
        )
    } else {
        format!(
            "No published FDA complete response letter names {name:?} in its opening. {count} letters mention it further on and may be about another drug; follow next to search fda-crl."
        )
    }
}

fn filter_letters(items: &mut Vec<source::Letter>, q: &DrugGet, lookup: Lookup<'_>) -> bool {
    if let Lookup::FileName(file_name) = lookup {
        items.retain(|letter| {
            letter
                .header
                .file_name
                .as_ref()
                .is_some_and(|name| name.as_str().eq_ignore_ascii_case(file_name))
        });
    }
    let window = q.decision_window();
    let has_window = window.0.is_some() || window.1.is_some();
    if has_window {
        items.retain(|letter| {
            in_decision_window(
                letter
                    .header
                    .letter_date
                    .as_ref()
                    .and_then(PublisherDate::date),
                window,
            )
        });
    }
    has_window
}

fn populate_card(
    fresh: bool,
    q: &DrugGet,
    mut fetched: source::Letters,
    lookup: Lookup<'_>,
    out: &mut Outcome,
) -> Option<u64> {
    out.include_refusals(fetched.refusals);
    out.problems = fetched.problems;
    let has_window = filter_letters(&mut fetched.items, q, lookup);
    if let Lookup::Name(name) = lookup {
        let before_opening = fetched.items.len();
        fetched
            .items
            .retain(|letter| source::opening_matches(letter.text.as_ref(), &[name]));
        if fetched.items.is_empty() && before_opening > 0 {
            let count = if has_window {
                before_opening as u64
            } else {
                fetched.total.max(before_opening as u64)
            };
            push_crl_search_step(fresh, q, out);
            crate::status::item(out, false, false, false);
            return Some(count);
        }
    }
    let matched = fetched.items.len();
    let mut iter = fetched.items.into_iter();
    let Some(selected) = iter.next() else {
        crate::status::item(out, false, false, false);
        return None;
    };
    let others: Vec<_> = iter.collect();
    let offset = q.section_offset().unwrap_or(0);
    let text = source::fragment(selected.text.as_ref(), offset);
    let returned = u32::from(text.text.is_some());
    if returned > 0
        && offset + 1 < text.total
        && let Some(next_page) = crate::next::checked(
            q.at_section_offset(offset + 1),
            Source::FdaCrl,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::FdaCrl],
            Request::GetDrug(next_page),
            fresh,
        ));
    }
    if !others.is_empty() {
        other_letter_steps(fresh, q, &others, out);
    }
    out.page = Some(PageInfo {
        offset,
        returned,
        total: u64::from(text.total),
        pool: None,
        truncated: None,
    });
    crate::status::item(out, true, false, false);
    let hint = card_hint(matched, selected.address_omitted);
    out.body = (DrugCrlCard {
        header: selected.header,
        text,
        source_updated: fetched.updated.map(Into::into),
        hint,
    })
    .with_query(q.clone());
    None
}

fn card_hint(matched: usize, address_omitted: bool) -> Option<Text> {
    if matched <= 1 && !address_omitted {
        return Some(partial_publication_hint());
    }
    let mut parts = Vec::new();
    if matched > 1 {
        parts.push(format!(
            "Matched {matched} published complete response letters; showing the newest. Follow next for earlier letters."
        ));
    }
    if address_omitted {
        parts.push(ADDRESS_OMITTED_NOTICE.to_owned());
    }
    parts.push(PARTIAL_PUBLICATION_NOTICE.to_owned());
    let combined = parts.join(" ");
    match Text::new(&combined) {
        Ok(text) => Some(text),
        Err(_) => Some(partial_publication_hint()),
    }
}

/// Add a `fda-crl` search pivot and scope note when Drugs@FDA has no record for an input or
/// applicant. Skipped when `fda-crl` is disabled.
pub(super) fn drugsfda_miss_pivot(
    cx: &Ctx<'_>,
    input: Option<&Text>,
    applicant: Option<&Text>,
    out: &mut Outcome,
) {
    if cx.fetch.disabled(Source::FdaCrl) {
        return;
    }
    let search = if let Some(input) = input {
        crate::next::checked(
            DrugSearch::named(input.clone(), DrugSource::FdaCrl, 10),
            Source::FdaCrl,
            &mut out.problems,
        )
    } else if let Some(applicant) = applicant {
        crate::next::checked(
            DrugSearch::with_company(applicant.clone(), DrugSource::FdaCrl, 10),
            Source::FdaCrl,
            &mut out.problems,
        )
    } else {
        None
    };
    let Some(search) = search else {
        return;
    };
    let step = crate::next::Step::run(
        StepKind::Disambiguate,
        &[Source::FdaCrl],
        Request::SearchDrug(search),
        cx.fresh,
    );
    if !out.next.contains(&step) {
        out.next.push(step);
    }
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Drugsfda)
        && !report.notices.iter().any(|notice| {
            matches!(
                notice,
                biomcp_types::SourceNotice::RequestGuidance { message, .. }
                    if message.as_ref() == DRUGSFDA_MISS_NOTICE
            )
        })
    {
        report.guide(DRUGSFDA_MISS_NOTICE);
    }
}

fn lookup_selector(input: &str) -> (String, Lookup<'_>) {
    if let Some((prefix, digits)) = parse_crl_application(input) {
        return (
            source::application_selector(prefix, digits),
            Lookup::Application,
        );
    }
    if input.len() > 4
        && input
            .as_bytes()
            .get(input.len() - 4..)
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(b".pdf"))
    {
        return (source::file_name_selector(input), Lookup::FileName(input));
    }
    (source::names_selector(&[input]), Lookup::Name(input))
}

fn header_lookup_input(item: &DrugCrlHeader) -> Option<String> {
    for raw in &item.application_numbers {
        let base = raw.as_str().split('/').next().unwrap_or("");
        if let Some((prefix, digits)) = parse_crl_application(base) {
            let normalized = if prefix == "BL" { "BLA" } else { prefix };
            return Some(format!("{normalized}{digits}"));
        }
    }
    item.file_name.as_ref().map(|name| name.as_str().to_owned())
}

fn record_steps(fresh: bool, items: &[DrugCrlHeader], out: &mut Outcome) {
    let mut counts = BTreeMap::<String, usize>::new();
    for item in items {
        if let Some(key) = header_lookup_input(item) {
            *counts.entry(key).or_default() += 1;
        }
    }
    for item in items {
        let Some(input) = header_lookup_input(item) else {
            continue;
        };
        let shared = counts.get(&input).copied().unwrap_or(0) > 1;
        push_letter_step(fresh, &input, shared, item, out);
    }
}

fn other_letter_steps(fresh: bool, q: &DrugGet, others: &[source::Letter], out: &mut Outcome) {
    for letter in others.iter().take(5) {
        let Some(input) = header_lookup_input(&letter.header) else {
            continue;
        };
        push_letter_step(fresh, &input, true, &letter.header, out);
    }
    push_crl_search_step(fresh, q, out);
}

fn push_crl_search_step(fresh: bool, q: &DrugGet, out: &mut Outcome) {
    if let Some(search) = crate::next::checked(
        DrugSearch::named(q.input().clone(), DrugSource::FdaCrl, 10),
        Source::FdaCrl,
        &mut out.problems,
    ) {
        let step = crate::next::Step::run(
            StepKind::Disambiguate,
            &[Source::FdaCrl],
            Request::SearchDrug(search),
            fresh,
        );
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
}

fn push_letter_step(
    fresh: bool,
    input: &str,
    with_date: bool,
    item: &DrugCrlHeader,
    out: &mut Outcome,
) {
    let Some(text) = crate::next::checked(Text::new(input), Source::FdaCrl, &mut out.problems)
    else {
        return;
    };
    let Some(mut get) = crate::next::checked(
        DrugGet::named(text, DrugSource::FdaCrl),
        Source::FdaCrl,
        &mut out.problems,
    ) else {
        return;
    };
    if with_date
        && let Some(date) = item.letter_date.as_ref().and_then(PublisherDate::date)
        && let Some(dated) = crate::next::checked(
            get.on_decision_date(date),
            Source::FdaCrl,
            &mut out.problems,
        )
    {
        get = dated;
    }
    let step = crate::next::Step::run(
        StepKind::Disambiguate,
        &[Source::FdaCrl],
        Request::GetDrug(get),
        fresh,
    );
    if !out.next.contains(&step) {
        out.next.push(step);
    }
}

fn widened_page(
    leg: &Leg<'_>,
    q: &DrugSearch,
    saved: &mut super::widen::Saved<()>,
) -> Result<source::Page, RequestError> {
    let result = source::search_names(leg, q, &saved.names);
    if saved.names.len() < 2 || !super::search_names::rejected(result.as_ref().err()) {
        return result;
    }
    saved.reject(q);
    source::search_names(leg, q, &saved.names)
}

fn finish(out: &mut Outcome, leg: Leg<'_>, error: Option<RequestError>) {
    out.local = error.and_then(status::local);
    let source = status::source(Source::FdaCrl, leg.finish(), error);
    if out.status() == Status::Complete && (source.state == SourceState::Stale || out.dropped) {
        crate::status::item(out, true, false, true);
    }
    out.sources.push(source);
}

fn typed(q: &DrugSearch) -> Vec<biomcp_types::SearchName> {
    q.query()
        .map(super::search_names::as_typed)
        .into_iter()
        .collect()
}
