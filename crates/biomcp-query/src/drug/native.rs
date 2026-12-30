//! Source-local native drug requests; selected identities never fan out.
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
mod identity;
mod regulatory_context;
mod sections;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{NativeWindow, chembl, opentargets};
use biomcp_fetch::{Leg, RequestError, SourceError};
use biomcp_types::{
    DrugGet, DrugPage, DrugSearch, DrugSection, DrugSource, PageInfo, Reason, Request, Source,
    Status, StepKind,
};
fn failure(source: Source) -> RequestError {
    RequestError::Source(SourceError {
        source,
        reason: Reason::BadReply,
        status: None,
        tls_cause: None,
        retry_after: None,
    })
}
pub(super) use crate::status::empty;
fn spec(source: DrugSource) -> &'static biomcp_fetch::SourceSpec {
    if source == DrugSource::Chembl {
        &chembl::SPEC
    } else {
        &opentargets::SPEC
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
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(spec(query.source()), deadline).fresh(cx.fresh);
    let result = search_page(&leg, query, &mut out);
    let error = result.as_ref().err().copied();
    if let Ok(window) = result {
        out.include_refusals(window.refusals());
        if window.is_short() {
            status::unread(&mut out, biodata::text!("/page"), query.source().source());
        }
        let next_offset = window.next_offset().filter(|_| window.total().is_some());
        let page = DrugPage {
            total: window.total(),
            application_type_matched: None,
            application_type_not_stated: None,
            items: window.rows.into(),
        };
        let returned = page.items.len() as u32;
        out.page = page.total.map(|total| PageInfo {
            offset: query.offset(),
            returned,
            total,
            pool: None,
            truncated: None,
        });
        for item in &page.items {
            if let Some(get) = crate::next::checked(
                DrugGet::new(item.id.clone(), query.source()),
                query.source().source(),
                &mut out.problems,
            ) {
                out.next.push(crate::next::Step::run(
                    StepKind::Disambiguate,
                    &[get.source().source()],
                    Request::GetDrug(get),
                    cx.fresh,
                ));
            }
        }
        if let Some(offset) = next_offset {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[query.source().source()],
                Request::SearchDrug(query.at_offset(offset)),
                cx.fresh,
            ));
        }
        out.body = page.with_query(query.clone());
    }
    let remaining = leg.command_remaining();
    finish(&mut out, leg, query.source().source(), error);
    status::search(&mut out);
    command.finish(remaining);
    out
}
fn search_page(
    leg: &Leg<'_>,
    query: &DrugSearch,
    out: &mut Outcome,
) -> Result<NativeWindow<biomcp_types::DrugHeader>, RequestError> {
    let problems = &mut out.problems;
    let name = query
        .query()
        .ok_or(biomcp_fetch::InputError::Serialization)?;
    let source = query.source().source();
    if query.source() == DrugSource::Chembl {
        let (page, _) = chembl::search(
            leg,
            name.as_str(),
            query.name_selector(),
            query.limit(),
            query.offset(),
        )?;
        if page.window.total() == Some(1)
            && page
                .window
                .rows
                .iter()
                .any(|r| r.substance_synonym(name.as_str()))
        {
            out.drug_names.push(super::Name::own(name));
        }
        problems.extend(page.problems);
        let items = page
            .window
            .rows
            .iter()
            .map(|row| {
                let mut header = identity::chembl_header(row, problems)?;
                header.matched_name = row.name_match(name.as_str());
                Ok::<_, biodata::Error>(header)
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| failure(source))?;
        Ok(page.window.with_rows(items))
    } else {
        let (page, _) = opentargets::search(
            leg,
            name.as_str(),
            query.offset() / query.limit(),
            query.limit(),
        )?;
        problems.extend(opentargets::version(leg));
        let skipped = query.offset() % query.limit();
        let received = page.received().saturating_sub(skipped as usize) as u32;
        let mapped = opentargets::search_headers(page, skipped as usize);
        problems.extend(mapped.problems);
        Ok(NativeWindow::new(
            mapped.value.items.into_vec(),
            query.offset(),
            query.limit() - skipped,
            mapped.value.total,
            received,
            mapped.refusals,
        ))
    }
}

pub(super) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    let mut out = empty(match query.sections() {
        [DrugSection::Targets] => biomcp_types::DrugTargets::into_reply(query.clone(), None),
        [DrugSection::Indications] => {
            biomcp_types::DrugIndications::into_reply(query.clone(), None)
        }
        [DrugSection::Regulatory] => biomcp_types::DrugRegulatory::into_reply(query.clone(), None),
        [DrugSection::Xrefs] => biomcp_types::DrugXrefs::into_reply(query.clone(), None),
        _ => biomcp_types::DrugCard::into_reply(query.clone(), None),
    });
    if !query.supports_sections() {
        return super::unsupported(query.source(), out);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(spec(query.source()), deadline).fresh(cx.fresh);
    let result = if query.source() == DrugSource::Chembl {
        sections::chembl(&leg, query, cx.fresh, &mut out)
    } else {
        sections::opentargets(&leg, query, cx.fresh, &mut out)
    };
    let error = result.err();
    if error.is_some() {
        crate::status::item(&mut out, false, true, false);
    }
    let remaining = leg.command_remaining();
    finish(&mut out, leg, query.source().source(), error);
    if error.is_none()
        && query.source() == DrugSource::Opentargets
        && query.sections() == [DrugSection::Regulatory]
    {
        regulatory_context::attach(cx, query, deadline, &mut out);
    }
    command.finish(remaining);
    out
}
fn finish(out: &mut Outcome, leg: Leg<'_>, source: Source, error: Option<RequestError>) {
    out.local = error.and_then(status::local);
    let mut outcome = status::source(source, leg.finish(), error);
    if let Some(page) = &out.page {
        outcome.count = Some(page.total);
        outcome.retrieved_count = Some(page.returned);
    }
    if source == Source::Opentargets {
        outcome.guide(crate::route_scope::OPEN_TARGETS);
    }
    out.sources.push(outcome);
    if out.status() == Status::Complete {
        status::item(out, true, false, false);
    }
}
