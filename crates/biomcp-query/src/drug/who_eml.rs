//! One page of a drug's WHO Model List of Essential Medicines listings, read live from the WHO eEML.
use super::empty;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::who_eml;
use biomcp_types::{
    DrugEssentialMedicines, DrugGet, DrugPage, DrugSearch, DrugSection, PageInfo, ReplyBody,
    Request, Section, Source, SourceState, StepKind,
};

/// Listings per page when the call names no section limit; each is one eEML page read.
const DEFAULT_LIMIT: u32 = 5;

pub(super) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    let mut out = empty(DrugEssentialMedicines::into_reply(query.clone(), None));
    let command = cx.fetch.source_command_deadline(&who_eml::SPEC, cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&who_eml::SPEC, deadline).fresh(cx.fresh);
    let (result, aliased) = read_listings(cx, query, &leg, deadline.remaining());
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    let mut read = status::source(Source::WhoEml, leg.finish(), error);
    if result.as_ref().is_ok_and(|listings| listings.hidden) {
        read.guide(who_eml::LISTINGS_SCOPE);
    }
    let stale = read.state == SourceState::Stale;
    out.sources.push(read);
    if let Some(aliased) = aliased {
        aliased.append(&mut out);
    }
    // A failed read is already in `sources`; the reply keeps no body.
    let mapped = match result {
        Ok(listings) => listings.medicine,
        Err(_) => {
            command.finish(deadline.remaining());
            return out;
        }
    };
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems);
    let found = mapped.value.is_some();
    if let Some(body) = &mapped.value {
        page(query, cx.fresh, body, &mut out);
    }
    out.body = DrugEssentialMedicines::into_reply(query.clone(), mapped.value);
    let stale_miss = stale && !found;
    if stale_miss {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[Source::WhoEml],
            Request::GetDrug(query.clone()),
            true,
        ));
    }
    status::item(&mut out, found, stale_miss, false);
    command.finish(deadline.remaining());
    out
}

fn read_listings(
    cx: &Ctx<'_>,
    query: &DrugGet,
    leg: &biomcp_fetch::Leg<'_>,
    remaining: std::time::Duration,
) -> (
    Result<who_eml::Listings, biomcp_fetch::RequestError>,
    Option<super::aliases::Aliased>,
) {
    let read = |name: &str| {
        who_eml::essential_medicines(
            leg,
            name,
            query.section_limit().unwrap_or(DEFAULT_LIMIT),
            query.section_offset().unwrap_or(0),
        )
    };
    let input = query.input();
    let result = read(input.as_str());
    if !query.is_name()
        || !result
            .as_ref()
            .is_ok_and(|listings| !listings.hidden && listings.medicine.value.is_none())
    {
        return (result, None);
    }
    let mut failed = None;
    let (found, aliased) =
        super::aliases::listing_name(&super::resolve::within(cx, remaining), input, |name| {
            match read(name.as_str()) {
                Ok(listings) => listings.medicine.value.is_some().then_some(listings),
                Err(error) => {
                    failed.get_or_insert(error);
                    None
                }
            }
        });
    let result = match (found, failed) {
        (Some(mapped), _) => Ok(mapped),
        (None, Some(error)) => Err(error),
        (None, None) => result,
    };
    (result, Some(aliased))
}

/// Page metadata and the next page's call.
fn page(query: &DrugGet, fresh: bool, body: &DrugEssentialMedicines, out: &mut Outcome) {
    let Section::Data { data, .. } = &body.listings else {
        return;
    };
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
            // A who-eml get without the section word pages with it, as section paging needs it.
            query
                .for_section(DrugSection::EssentialMedicines)
                .and_then(|get| get.at_section_offset(offset)),
            Source::WhoEml,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::WhoEml],
            Request::GetDrug(get),
            fresh,
        ));
    }
}

/// The medicines the eEML's own search lists for the text, each with a call for its listings.
pub(super) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> (Outcome, bool) {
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
        return (super::unsupported(query.source(), out), false);
    };
    let command = cx.fetch.source_command_deadline(&who_eml::SPEC, cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&who_eml::SPEC, deadline).fresh(cx.fresh);
    let result = who_eml::medicines(&leg, name.as_str());
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    let mut read = status::source(Source::WhoEml, leg.finish(), error);
    read.guide(who_eml::LISTINGS_SCOPE);
    out.sources.push(read);
    // A failed read is already in `sources`; the reply keeps no rows.
    let who_eml::SearchResults { hits, hidden } = match result {
        Ok(results) => results,
        Err(_) => {
            command.finish(deadline.remaining());
            return (out, false);
        }
    };
    let total = hits.len() as u64;
    let page = DrugPage {
        items: hits
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .collect(),
        total: Some(total),
        application_type_matched: None,
        application_type_not_stated: None,
    };
    super::searched(query, cx.fresh, page, &mut out);
    command.finish(deadline.remaining());
    (out, hidden)
}
