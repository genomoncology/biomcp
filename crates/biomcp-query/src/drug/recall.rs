//! Source-native drug recall search and exact retrieval.
use super::empty;
use crate::{Ctx, Outcome, count_text::grouped, status};
use biodata::Text;
use biomcp_adapters::fda_drug_recall as source;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugGet, DrugRecallPage, DrugSearch, DrugSource, PageInfo, Request, Source, SourceState,
    Status, StepKind,
};

/// The order every page of a widened search follows, settled by its first page.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Order {
    /// The records that carry the typed name, then the rest, each part newest first.
    NamedFirst { named: u64, total: u64 },
    /// Newest first: which records carry the typed name could not be read.
    Newest,
}

/// Search recalls. A search a person asked for puts the records that carry the typed name first
/// (1666); `named_first` is false for a get, which reads these rows only to find a record.
pub(super) fn search(cx: &Ctx<'_>, q: &DrugSearch, named_first: bool) -> Outcome {
    let mut out = empty(
        (DrugRecallPage {
            count_unit: biomcp_types::DrugRecallCountUnit::RecallRecords,
            items: Box::default(),
            total: 0,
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
        Some(saved) => widened_page(&leg, q, saved, named_first),
        None => source::search_names(&leg, q, &typed(q)),
    };
    let error = result.as_ref().err().copied();
    if let Ok(page) = result {
        let returned = page.items.len() as u32;
        // Later pages keep this page's names, so the snapshot is kept only for an answer.
        let sent = super::widen::retain(cx, q, widened.as_ref(), deadline, true, &mut out);
        let q = &sent;
        {
            // A page whose matched records were all declined still matched records.
            let found = returned != 0 || page.refusals == biomcp_adapters::Refusal::Refused;
            crate::status::item(&mut out, found, false, false);
        };
        out.problems = page.problems;
        out.include_refusals(page.refusals);
        record_steps(cx.fresh, &page.items, &mut out);
        // The next page starts after every native record, declined ones included.
        if let Some(offset) = q
            .offset()
            .checked_add(page.consumed)
            .filter(|n| page.consumed > 0 && u64::from(*n) < page.total)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[biomcp_types::Source::FdaDrugRecall],
                Request::SearchDrug(q.at_offset(offset)),
                cx.fresh,
            ));
        }
        out.page = Some(PageInfo {
            offset: q.offset(),
            returned,
            total: page.total,
            pool: None,
            truncated: None,
        });
        out.body = (DrugRecallPage {
            count_unit: biomcp_types::DrugRecallCountUnit::RecallRecords,
            items: page.items,
            total: page.total,
        })
        .with_query(q.clone());
    }
    finish(&mut out, leg, error);
    status::search(&mut out);
    let order = widened.as_ref().and_then(|saved| saved.step);
    if let Some(saved) = widened {
        super::widen::finish(query, saved, SEARCHED, &mut out);
    }
    if out.page.is_some()
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|report| report.source == Source::FdaDrugRecall)
    {
        report.guide(order_note(order, query.query().map_or("", Text::as_str)));
    }
    command.finish(deadline.remaining());
    out
}

/// One exact read per returned recall record.
fn record_steps(fresh: bool, items: &[biomcp_types::DrugRecallHeader], out: &mut Outcome) {
    for item in items {
        if let Some(id) = crate::next::checked(
            item.recall_number.to_string().parse(),
            biomcp_types::Source::FdaDrugRecall,
            &mut out.problems,
        ) && let Some(get) = crate::next::checked(
            DrugGet::new(id, DrugSource::FdaDrugRecall),
            biomcp_types::Source::FdaDrugRecall,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[biomcp_types::Source::FdaDrugRecall],
                Request::GetDrug(get),
                fresh,
            ));
        }
    }
}

/// How the names were searched, for the one notice.
const SEARCHED: &str = "one recall query";

/// Search the name group in the order its first page settled; after a refusal, search the typed
/// name alone and keep it.
fn widened_page(
    leg: &Leg<'_>,
    q: &DrugSearch,
    saved: &mut super::widen::Saved<Order>,
    named_first: bool,
) -> Result<source::Page, RequestError> {
    let typed = q.query().filter(|typed| {
        named_first
            && saved.names.len() > 1
            && saved
                .names
                .iter()
                .any(|name| name.as_str().eq_ignore_ascii_case(typed.as_str()))
    });
    let result = match (typed, saved.step) {
        (None, _) | (_, Some(Order::Newest)) => source::search_names(leg, q, &saved.names),
        (Some(typed), _) if q.offset() == 0 => source::first_page(leg, q, &saved.names, typed),
        (Some(typed), step) => {
            let known = match step {
                Some(Order::NamedFirst { named, total }) => Some((named, total)),
                _ => None,
            };
            source::later_page(leg, q, &saved.names, typed, known)
        }
    };
    match result {
        Ok(page) => {
            if typed.is_some() && page.total > 0 {
                saved.step = Some(page.named.map_or(Order::Newest, |named| Order::NamedFirst {
                    named,
                    total: page.total,
                }));
            }
            Ok(page)
        }
        // A page after an answered first one keeps its names: the typed name alone has another
        // total.
        Err(error)
            if saved.names.len() > 1
                && !matches!(saved.step, Some(Order::NamedFirst { .. }))
                && super::search_names::rejected(Some(&error)) =>
        {
            saved.reject(q);
            source::search_names(leg, q, &saved.names)
        }
        Err(error) => Err(error),
    }
}

/// Say how the records are ordered and how many mention `name` when not all of them do. The name
/// is quoted because a search that found nothing is tried again with a name nobody typed.
fn order_note(order: Option<Order>, name: &str) -> String {
    const NEWEST: &str = "Newest drug recall initiation date first.";
    match order {
        Some(Order::NamedFirst { named: 0, total }) => {
            format!("0 of {} recalls mention {name:?}. {NEWEST}", grouped(total))
        }
        Some(Order::NamedFirst { named, total }) if named < total => format!(
            "{} of {} recalls mention {name:?}, alone or in a longer name, and come first, so newer ones may follow. Each part is newest initiation date first.",
            grouped(named),
            grouped(total)
        ),
        Some(Order::Newest) => {
            format!("How many recalls mention {name:?} couldn't be read. {NEWEST}")
        }
        _ => NEWEST.into(),
    }
}
pub(super) fn get(cx: &Ctx<'_>, q: &DrugGet) -> Outcome {
    let mut out = empty(biomcp_types::DrugRecallCard::into_reply(q.clone(), None));
    let Some(id) = q.recall_number() else {
        return out;
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let mut error = None;
    match source::get(&leg, id) {
        Ok(Some(row)) => {
            crate::status::item(&mut out, true, false, false);
            out.include_refusals(row.refusals);
            out.problems = row.problems;
            out.body = (row.value).with_query(q.clone());
        }
        Ok(None) => crate::status::item(&mut out, false, false, false),
        Err(failure) => {
            error = Some(failure.error);
            if let Some(field) = failure.identity_field {
                out.problems.push(biomcp_types::Problem {
                    source: Source::FdaDrugRecall,
                    record: q.input().to_string().parse().ok(),
                    field: field.into(),
                    code: biomcp_types::ProblemCode::IdentityConflict,
                });
            }
        }
    }
    finish(&mut out, leg, error);
    command.finish(deadline.remaining());
    out
}
fn finish(out: &mut Outcome, leg: Leg<'_>, error: Option<RequestError>) {
    out.local = error.and_then(status::local);
    let source = status::source(Source::FdaDrugRecall, leg.finish(), error);
    if out.status() == Status::Complete && (source.state == SourceState::Stale || out.dropped) {
        crate::status::item(out, true, false, true);
    }
    out.sources.push(source);
}

/// The typed name, or none, sent as typed: no other names were looked up.
fn typed(q: &biomcp_types::DrugSearch) -> Vec<biomcp_types::SearchName> {
    q.query()
        .map(super::search_names::as_typed)
        .into_iter()
        .collect()
}
