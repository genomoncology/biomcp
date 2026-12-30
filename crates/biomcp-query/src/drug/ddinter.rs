use super::{empty, searched, unsupported};
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::ddinter;
use biomcp_fetch::RequestError;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugGet, DrugInteractions, DrugPage, DrugSearch, DrugSection, DrugSource, PageInfo, Request,
    Section, Source, StepKind,
};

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
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&ddinter::SPEC, deadline).fresh(cx.fresh);
    let result = ddinter::search(&leg, name.as_str());
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::Ddinter, leg.finish(), error));
    if let Ok(mapped) = result {
        out.include_refusals(mapped.refusals);
        out.problems.extend(mapped.problems);
        let rows = mapped.value;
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
        searched(query, cx.fresh, page, &mut out);
    }
    export_date(&mut out, error);
    sync_step(&mut out);
    command.finish(deadline.remaining());
    out
}

pub(super) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    let interactions = query.sections() == [DrugSection::Interactions];
    let mut out = empty(if interactions {
        biomcp_types::DrugInteractions::into_reply(query.clone(), None)
    } else {
        biomcp_types::DrugCard::into_reply(query.clone(), None)
    });
    if !query.supports_sections() {
        return unsupported(query.source(), out);
    }
    let id = match query.native_input() {
        Ok(id) => id,
        Err(_) => return super::rejected_input(query.source(), "input", out),
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&ddinter::SPEC, deadline).fresh(cx.fresh);
    let mut aliased = None;
    let result = if interactions {
        read_interactions(cx, query, &leg, &id, &mut out).map(|(found, alias)| {
            aliased = alias;
            found
        })
    } else {
        ddinter::card(&leg, &id).map(|card| {
            out.include_refusals(card.refusals);
            out.problems.extend(card.problems);
            let card = card.value;
            if card.is_some()
                && let Some(get) = crate::next::checked(
                    query.for_section(DrugSection::Interactions),
                    biomcp_types::Source::Ddinter,
                    &mut out.problems,
                )
            {
                out.next.push(crate::next::Step::run(
                    StepKind::Section,
                    &[biomcp_types::Source::Ddinter],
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
        Ok(found) => (Some(found), None),
        Err(error) => (None, Some(error)),
    };
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::Ddinter, leg.finish(), error));
    if let Some(found) = found {
        let unavailable = !out.incomplete.is_empty();
        status::item(&mut out, found, false, unavailable);
    }
    export_date(&mut out, error);
    sync_step(&mut out);
    // The partner's other-source lookups join the reply after DDInter's own outcome.
    if let Some(aliased) = aliased {
        aliased.append(&mut out);
    }
    command.finish(deadline.remaining());
    out
}

/// Only the original request distinguishes a selected ID from one opened
/// by a brand or an unparenthesized name.
pub(super) fn offer_forms(cx: &Ctx<'_>, query: &DrugGet, out: &mut Outcome) -> bool {
    let biomcp_types::ReplyData::DrugInteractions {
        body: Some(body),
        query: resolved,
    } = &out.body
    else {
        return false;
    };
    let Some(partner) = query.partner() else {
        return false;
    };
    if body.partners.is_empty() {
        return false;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&ddinter::SPEC, command.deadline());
    let input = |typed: &biodata::Text| {
        if out.drug_names.iter().any(|n| n.verified_peg(typed)) {
            "Polyethylene glycol (3350)".to_owned()
        } else {
            typed.to_string()
        }
    };
    let result = ddinter::higher_forms(&leg, body, &input(query.input()), &input(partner));
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    let Some(source) = out.sources.iter_mut().find(|s| s.source == Source::Ddinter) else {
        return false;
    };
    let forms = match result {
        Ok(forms) if forms.is_empty() => return false,
        Ok(forms) => forms,
        Err(error) => {
            out.local = status::local(error).or(out.local);
            source.guide("Could not check other DDInter forms for this pair.");
            status::item(out, true, false, true);
            return false;
        }
    };
    let mut calls = Vec::new();
    for form in forms.iter().take(3) {
        let (Some(a), Some(b), Some(level)) =
            (&form.anchor().name, &form.partner().name, form.level())
        else {
            continue;
        };
        let left = form.anchor().id != body.identity.id;
        let right = !body.partners.iter().any(|r| r.id == form.partner().id);
        let label = match (left, right) {
            (true, true) => format!("{a} with {b}"),
            (true, false) => a.to_string(),
            _ => b.to_string(),
        };
        source.guide(format!("{label} lists this pair as {level}."));
        let get = form_call(
            resolved,
            form,
            left,
            right || body.partners.len() > 1,
            &mut out.problems,
        );
        if let Some(get) = get {
            calls.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::Ddinter],
                Request::GetDrug(get),
                false,
            ));
        }
    }
    if forms.len() > 3 {
        source.guide(format!(
            "DDInter lists this pair for {} more forms.",
            forms.len() - 3
        ));
    }
    out.next.splice(..0, calls);
    status::item(out, true, false, true);
    true
}

fn form_call(
    query: &DrugGet,
    form: &biodata::DrugInteractionClaim,
    left: bool,
    right: bool,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<DrugGet> {
    let mut get = query.clone();
    for (change, partner, drug) in [(left, false, form.anchor()), (right, true, form.partner())] {
        if change {
            let name = drug.name.as_ref()?.as_str();
            let term = if name.contains(" (") && !name.contains(',') {
                name.to_lowercase()
            } else {
                drug.id.to_string()
            };
            let term = crate::next::checked(biodata::Text::new(&term), Source::Ddinter, problems)?;
            get =
                crate::next::checked(get.for_ingredient(term, partner), Source::Ddinter, problems)?;
        }
    }
    Some(get)
}

/// No DDInter identity answers the partner and none was refused.
fn unnamed(body: &biomcp_adapters::Mapped<Option<DrugInteractions>>) -> bool {
    body.refusals == biomcp_adapters::Refusal::None
        && body
            .value
            .as_ref()
            .is_some_and(|body| body.partners.is_empty())
}

/// Read one interactions page. A partner name DDInter does not use is retried under the names
/// another source states for it, as the drug itself is.
fn read_interactions(
    cx: &Ctx<'_>,
    query: &DrugGet,
    leg: &biomcp_fetch::Leg<'_>,
    id: &biodata::DrugId,
    out: &mut Outcome,
) -> Result<(bool, Option<super::aliases::Aliased>), biomcp_fetch::RequestError> {
    let read = |partner: Option<&str>| {
        ddinter::interactions(
            leg,
            id,
            partner,
            query.section_limit().unwrap_or(5),
            query.section_offset().unwrap_or(0),
        )
    };
    let mut body = read(query.partner().map(|p| p.as_str()))?;
    let mut aliased = None;
    if let Some(partner) = query.partner()
        && unnamed(&body)
        && !partner
            .as_str()
            .parse::<biodata::DrugId>()
            .is_ok_and(|id| DrugSource::Ddinter.accepts(&id))
    {
        let mut failure = None;
        let (found, alias) = super::aliases::lookup(cx, partner, DrugSource::Ddinter, |name| {
            match read(Some(name.as_str())) {
                Ok(found) => (!unnamed(&found)).then_some(found),
                Err(error) => {
                    failure.get_or_insert(error);
                    None
                }
            }
        });
        aliased = Some(alias);
        match (found, failure) {
            (Some(found), _) => body = found,
            (None, Some(error)) => return Err(error),
            (None, None) => {}
        }
    }
    let unanswered = unnamed(&body);
    out.include_refusals(body.refusals);
    out.problems.extend(body.problems);
    let body = body.value;
    let found = body.is_some();
    if unanswered && query.partner().is_some() {
        status::missing(
            out,
            biodata::text!("/query/partner"),
            Source::Ddinter,
            Some(biomcp_types::Reason::NotFound),
        );
        partner_search(query, cx.fresh, out);
    }
    out.body = biomcp_types::DrugInteractions::into_reply(
        query.clone(),
        body.map(|body| page(query, cx.fresh, body, out)),
    );
    Ok((found, aliased))
}
/// The DDInter name search for a partner DDInter's files do not name.
fn partner_search(query: &DrugGet, fresh: bool, out: &mut Outcome) {
    if let Some(partner) = query.partner()
        && let Some(search) = crate::next::checked(
            DrugSearch::named(partner.clone(), DrugSource::Ddinter, 10),
            Source::Ddinter,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[biomcp_types::Source::Ddinter],
            Request::SearchDrug(search),
            fresh,
        ));
    }
}
fn page(
    query: &DrugGet,
    fresh: bool,
    body: DrugInteractions,
    out: &mut Outcome,
) -> DrugInteractions {
    if let Section::Data { data, .. } = &body.interactions {
        let returned = data.records.len() as u32;
        let total = data.total.unwrap_or(0);
        out.page = Some(PageInfo {
            offset: data.offset,
            returned,
            total,
            pool: None,
            truncated: None,
        });
        if let Some(offset) = data
            .offset
            .checked_add(returned)
            .filter(|n| returned > 0 && u64::from(*n) < total)
            && let Some(get) = crate::next::checked(
                query.at_section_offset(offset),
                biomcp_types::Source::Ddinter,
                &mut out.problems,
            )
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[biomcp_types::Source::Ddinter],
                Request::GetDrug(get),
                fresh,
            ));
        }
    }
    label_searches(&body, fresh, out);
    body
}
/// The drugs named in this reply: the drug, then the first named partner.
fn named(body: &DrugInteractions) -> impl Iterator<Item = biodata::Text> + '_ {
    std::iter::once(&body.identity)
        .chain(body.partners.first())
        .filter_map(|header| header.name.clone())
}
/// A label search for each named drug: its label's drug_interactions section holds the management
/// text DDInter's files lack. A search, not a label read, because a DDInter name need not be an
/// exact openFDA label name, and some drugs have no US label. A named pair DDInter lists no row
/// for gets the same searches, since no row does not mean no interaction.
fn label_searches(body: &DrugInteractions, fresh: bool, out: &mut Outcome) {
    for name in named(body) {
        if let Some(search) = crate::next::checked(
            DrugSearch::named(name, DrugSource::OpenfdaLabel, 10),
            Source::Ddinter,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::OpenfdaLabel],
                Request::SearchDrug(search),
                fresh,
            ));
        }
    }
}
fn sync_step(out: &mut Outcome) {
    if out.sources.iter().any(crate::next::wants_sync) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::Ddinter],
            Action::Sync {
                bundle: Bundle::DDINTER,
            },
        ));
    }
}

fn export_date(out: &mut Outcome, error: Option<RequestError>) {
    if error.is_none()
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|source| source.source == Source::Ddinter)
    {
        report
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: Some(ddinter::EXPORT_DATE.into()),
                message: format!(
                    "DDInter's legacy v1.0 export was last updated on {}.",
                    ddinter::EXPORT_DATE
                )
                .into(),
                retry_after_seconds: None,
            });
    }
}
