use super::{empty, searched, unsupported};
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::ema;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugGet, DrugPage, DrugSearch, DrugSection, PageInfo, Reason, Request, Section, Source,
    SourceNotice, SourceStatus, StepKind,
};

pub(super) fn scope_get(query: &DrugGet, mut out: Outcome) -> Outcome {
    out.body = get_body(query);
    status::item(&mut out, false, false, false);
    out
}

pub(super) fn scope_only(out: &Outcome) -> bool {
    out.sources
        .iter()
        .any(|source| source.source == Source::Ema && source.reason == Some(Reason::OutOfScope))
}

pub(super) fn scope_notice(out: &mut Outcome, only_veterinary: bool) {
    let skipped = SourceStatus::Skipped(Some(Reason::OutOfScope));
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == Source::Ema)
    {
        if only_veterinary {
            source.set_status(skipped);
        }
        source.notices.push(ema::veterinary_notice());
    } else {
        let mut source = biomcp_adapters::registry::outcome(Source::Ema, skipped);
        source.notices.push(ema::veterinary_notice());
        out.sources.push(source);
    }
}

pub(super) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let mut out = empty(
        (DrugPage {
            items: Box::default(),
            total: None,
            application_type_matched: None,
            application_type_not_stated: None,
        })
        .with_query(query.clone()),
    );
    let Some(name) = query.query() else {
        return super::unsupported(query.source(), out);
    };
    if ema::is_veterinary(name.as_str()) {
        scope_notice(&mut out, true);
        status::item(&mut out, false, false, false);
        return out;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    // Each EMA name is its own local lookup, so no request bound limits the group.
    let widened = match super::widen::begin::<()>(cx, query, &mut deadline, |_| true, &mut out) {
        super::widen::Start::Typed => None,
        super::widen::Start::Widened(saved) => Some(saved),
        super::widen::Start::Answered => return out,
    };
    let leg = cx.fetch.leg(&ema::SPEC, deadline).fresh(cx.fresh);
    let result = match &widened {
        Some(saved) => union(&leg, &saved.names),
        // No other names were looked up, so the typed name is sent as typed.
        None => ema::search(&leg, &super::search_names::as_typed(name)),
    };
    let (matches, error) = match result {
        Ok(matches) => (Some(matches), None),
        Err(error) => (None, Some(error)),
    };
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::Ema, leg.finish(), error));
    if let Some(ema::NameMatches { rows, veterinary }) = matches {
        out.include_refusals(rows.refusals);
        // Later pages keep this page's names, so the snapshot is kept only for an answer.
        let sent = super::widen::retain(cx, query, widened.as_ref(), deadline, true, &mut out);
        out.problems.extend(rows.problems);
        let rows = rows.value;
        let total = rows.len() as u64;
        let page = DrugPage {
            items: rows
                .into_iter()
                .skip(query.offset() as usize)
                .take(query.limit() as usize)
                .collect(),
            total: Some(total),
            application_type_matched: None,
            application_type_not_stated: None,
        };
        searched(&sent, cx.fresh, page, &mut out);
        if veterinary {
            scope_notice(&mut out, total == 0);
            if total == 0 {
                status::item(&mut out, false, false, false);
            }
        }
    }
    if let Some(saved) = widened {
        super::widen::finish(query, saved, SEARCHED, &mut out);
    }
    sync_step(&mut out);
    command.finish(deadline.remaining());
    out
}

/// How the names were searched, for the one notice.
const SEARCHED: &str = "each name; medicines once";

/// Each name's medicines in turn, the typed name's first, each medicine once by its EMA ID.
fn union(
    leg: &biomcp_fetch::Leg<'_>,
    names: &[biomcp_types::SearchName],
) -> Result<ema::NameMatches<biomcp_types::DrugHeader>, biomcp_fetch::RequestError> {
    let mut seen = std::collections::BTreeSet::new();
    let mut veterinary = false;
    let mut all = biomcp_adapters::Mapped {
        refusals: biomcp_adapters::Refusal::None,
        value: Vec::new(),
        problems: Vec::new(),
    };
    for name in names {
        let ema::NameMatches {
            rows: found,
            veterinary: excluded,
        } = ema::search(leg, name)?;
        veterinary |= excluded;
        all.refusals.include(found.refusals);
        for problem in found.problems {
            if !all.problems.contains(&problem) {
                all.problems.push(problem);
            }
        }
        all.value.extend(
            found
                .value
                .into_iter()
                .filter(|row| seen.insert(row.id.to_string())),
        );
    }
    Ok(ema::NameMatches {
        rows: all,
        veterinary,
    })
}

fn get_body(query: &DrugGet) -> biomcp_types::ReplyData {
    if query.sections() == [DrugSection::Regulatory] {
        biomcp_types::DrugRegulatory::into_reply(query.clone(), None)
    } else {
        biomcp_types::DrugCard::into_reply(query.clone(), None)
    }
}

pub(super) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    let regulatory = query.sections() == [DrugSection::Regulatory];
    let mut out = empty(get_body(query));
    if !query.supports_sections() {
        return unsupported(query.source(), out);
    }
    let id = match query.native_input() {
        Ok(id) => id,
        Err(_) => return super::rejected_input(query.source(), "input", out),
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&ema::SPEC, deadline).fresh(cx.fresh);
    let mut notice = None;
    let mut referral_error = None;
    let mut referral_dated = false;
    let result = if regulatory {
        ema::regulatory(&leg, &id).map(|mapped| {
            out.include_refusals(mapped.refusals);
            out.problems.extend(mapped.problems);
            let ema::RegulatoryRead {
                body,
                referral_error: error,
            } = mapped.value;
            referral_error = error;
            notice = if error.is_some() {
                Some("EMA's referrals file could not be read. The European Commission decision date is unknown.".into())
            } else {
                body.as_ref().and_then(ema::decision_date_notice)
            };
            referral_dated = error.is_none() && notice.is_some();
            let found = body.is_some();
            out.body = biomcp_types::DrugRegulatory::into_reply(
                query.clone(),
                body.map(|body| regulatory_page(query, body, &mut out)),
            );
            found
        })
    } else {
        ema::card(&leg, &id).map(|card| {
            out.include_refusals(card.refusals);
            out.problems.extend(card.problems);
            let card = card.value;
            if card.is_some()
                && let Some(get) = crate::next::checked(
                    query.for_section(DrugSection::Regulatory),
                    biomcp_types::Source::Ema,
                    &mut out.problems,
                )
            {
                out.next.push(crate::next::Step::run(
                    StepKind::Section,
                    &[biomcp_types::Source::Ema],
                    Request::GetDrug(get),
                    cx.fresh,
                ));
            }
            let found = card.is_some();
            out.body = biomcp_types::DrugCard::into_reply(query.clone(), card);
            found
        })
    };
    let (found, error) = match result {
        Ok(found) => (Some(found), referral_error),
        Err(error) => (None, Some(error)),
    };
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::Ema, leg.finish(), error));
    if let Some(found) = found {
        status::item(&mut out, found, false, referral_error.is_some());
    }
    add_notice(&mut out, notice);
    if referral_dated && let Some(source) = out.sources.iter_mut().find(|s| s.source == Source::Ema)
    {
        source.guide(crate::route_scope::EMA_REFERRALS);
    }
    sync_step(&mut out);
    command.finish(deadline.remaining());
    out
}

fn regulatory_page(
    query: &DrugGet,
    mut body: biomcp_types::DrugRegulatory,
    out: &mut Outcome,
) -> biomcp_types::DrugRegulatory {
    if let Some(Section::Data { data, .. }) = &mut body.part.regulatory {
        let offset = query.section_offset().unwrap_or(0);
        let total = data.records.len() as u64;
        data.records = data
            .records
            .iter()
            .skip(offset as usize)
            .take(query.section_limit().unwrap_or(10) as usize)
            .cloned()
            .collect();
        data.offset = offset;
        out.page = Some(PageInfo {
            offset,
            returned: data.records.len() as u32,
            total,
            pool: None,
            truncated: None,
        });
    }
    body
}
/// Attach the adapter's source observation, when it has one, to the EMA outcome.
fn add_notice(out: &mut Outcome, notice: Option<Box<str>>) {
    if let (Some(source), Some(message)) = (out.sources.last_mut(), notice) {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message,
            retry_after_seconds: None,
        });
    }
}
fn sync_step(out: &mut Outcome) {
    if out.sources.iter().any(crate::next::wants_sync) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::Ema],
            Action::Sync {
                bundle: Bundle::EMA,
            },
        ));
    }
}
