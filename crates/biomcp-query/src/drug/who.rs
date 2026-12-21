//! Read-only local WHO prequalification records; no authorization joins or aliases.
use super::{empty, markets};
use crate::{Action, Bundle, Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::who_pq;
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugMarket, DrugMarketState, DrugSearch, DrugSource, DrugWhoGet, DrugWhoPage, DrugWhoRow,
    PageInfo, Request, Source, SourceState, StepKind,
};
pub(super) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let mut out = empty(
        (DrugWhoPage {
            items: Box::default(),
            total: 0,
        })
        .with_query(query.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&who_pq::SPEC, deadline).fresh(cx.fresh);
    let result = who_pq::search(&leg, query);
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::WhoPq, leg.finish(), error));
    if let Ok(rows) = result {
        let total = rows.len() as u64;
        let items: Box<[_]> = rows
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .collect();
        let returned = items.len() as u32;
        crate::status::item(&mut out, !items.is_empty(), false, false);
        out.page = Some(PageInfo {
            offset: query.offset(),
            returned,
            total,
            pool: None,
            truncated: None,
        });
        for source in &mut out.sources {
            source.count = Some(total);
            source.retrieved_count = Some(returned);
        }
        for row in &items {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[biomcp_types::Source::WhoPq],
                Request::GetWhoMedicine(DrugWhoGet::new(row.reference.clone())),
                cx.fresh,
            ));
        }
        if let Some(offset) = query
            .offset()
            .checked_add(returned)
            .filter(|next| returned > 0 && u64::from(*next) < total)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[biomcp_types::Source::WhoPq],
                Request::SearchDrug(query.at_offset(offset)),
                cx.fresh,
            ));
        }
        out.body = (DrugWhoPage { items, total }).with_query(query.clone());
    }
    scope(&mut out);
    sync_step(&mut out);
    status::search(&mut out);
    command.finish(deadline.remaining());
    out
}
pub(crate) fn get(cx: &Ctx<'_>, query: &DrugWhoGet) -> Outcome {
    let mut out = empty(biomcp_types::DrugWhoCard::into_reply(query.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&who_pq::SPEC, deadline).fresh(cx.fresh);
    let result = who_pq::get(&leg, query.input());
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::WhoPq, leg.finish(), error));
    if let Ok((card, _)) = result {
        crate::status::item(&mut out, card.is_some(), false, false);
        out.body = biomcp_types::DrugWhoCard::into_reply(query.clone(), card);
    }
    scope(&mut out);
    sync_step(&mut out);
    command.finish(deadline.remaining());
    out
}

/// The WHO PQ sync call when the WHO bundle is missing or stale; once, beside other markets' reads.
fn sync_step(out: &mut Outcome) {
    let stale = out
        .sources
        .iter()
        .any(|s| s.source == Source::WhoPq && crate::next::wants_sync(s));
    let listed = out
        .next
        .iter()
        .any(|step| step.0 == StepKind::Sync && step.2.contains(&Source::WhoPq));
    if stale && !listed {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::WhoPq],
            Action::Sync {
                bundle: Bundle::WHO_PQ,
            },
        ));
    }
}

/// How the WHO row is chosen among the products WHO lists under the name.
const WHO_CHOICE: &str = "earliest Date of Prequalification among WHO rows whose INN, dosage form and strength \
    cell names the input; export order on a tie; undated rows last";

/// The WHO market row for a name: the earliest prequalified product WHO lists under it.
pub(super) fn market(cx: &Ctx<'_>, name: &Text, out: &mut Outcome) -> DrugMarket {
    let mut row = markets::row(DrugSource::WhoPq);
    let Some(search) = markets::kept(
        DrugSearch::named(name.clone(), DrugSource::WhoPq, 10),
        Source::WhoPq,
        "input",
        out,
    ) else {
        return row;
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&who_pq::SPEC, deadline).fresh(cx.fresh);
    let result = who_pq::search(&leg, &search);
    let error = result.as_ref().err().copied();
    let mut read = status::source(Source::WhoPq, leg.finish(), error);
    guide_scope(&mut read);
    command.finish(deadline.remaining());
    let reason = read.reason;
    let stale = read.state == SourceState::Stale;
    markets::add_source(out, read);
    sync_step(out);
    let rows = match result {
        Ok(rows) => rows,
        Err(_) => {
            row.state = DrugMarketState::Failed;
            row.reason = reason;
            out.local = out.local.or(error.and_then(status::local));
            return row;
        }
    };
    row.matches = Some(rows.len() as u64);
    let Some(chosen) = earliest(&rows) else {
        if stale {
            row.state = DrugMarketState::Failed;
            row.reason = reason;
        }
        return row;
    };
    row.state = DrugMarketState::Found;
    row.record = Some(chosen.reference.clone());
    row.name = markets::text(&chosen.inn_dosage_form_strength, Source::WhoPq, "name", out);
    row.holder = markets::text(&chosen.applicant, Source::WhoPq, "holder", out);
    row.first_approval = chosen
        .prequalified_on
        .clone()
        .and_then(|date| markets::dated("date_of_prequalification", date, Source::WhoPq, out));
    row.url = markets::kept(
        who_pq::product_url(&chosen.reference),
        Source::WhoPq,
        "url",
        out,
    );
    row.choice = Some(WHO_CHOICE.into());
    markets::section_step(
        out,
        Source::WhoPq,
        Request::GetWhoMedicine(DrugWhoGet::new(chosen.reference.clone())),
        cx.fresh,
    );
    markets::alternatives(out, &row, name, cx.fresh);
    row
}

/// The first row with the earliest prequalification date; undated rows only when none is dated.
fn earliest(rows: &[DrugWhoRow]) -> Option<&DrugWhoRow> {
    rows.iter()
        .filter_map(|row| Some((row.prequalified_on.as_ref()?.date()?, row)))
        .min_by_key(|(date, _)| (date.year(), date.month(), date.day()))
        .map(|(_, row)| row)
        .or_else(|| rows.first())
}

fn guide_scope(source: &mut biomcp_types::SourceOutcome) {
    source.guide(format!(
        "WHO prequalification here covers finished medicines and biotherapeutics. {}",
        crate::route_scope::WHO_VACCINES
    ));
}

fn scope(out: &mut Outcome) {
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|source| source.source == Source::WhoPq)
    {
        guide_scope(report);
    }
}
