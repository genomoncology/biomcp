//! Literal native drug discovery and exact selected source identities.
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
mod abbreviations;
#[cfg(test)]
mod abbreviations_tests;
mod aliases;
pub(crate) use aliases::gate::{Name, finish_names};
mod cber;
mod civic;
mod common_words;
mod crl;
mod ddinter;
mod drugsfda;
mod dsc;
mod ema;
mod ema_label;
mod fda_list;
pub(crate) mod ingredients;
mod label_application;
mod label_choice;
#[cfg(test)]
mod label_choice_tests;
mod label_elsewhere;
mod label_reason;
pub(crate) mod markets;
mod name_fit;
mod name_gather;
mod next;
mod openfda_label;
pub(crate) mod purple_book;
mod recall;
mod resolve;
pub(crate) mod resolver;
pub(crate) mod search_names;
#[cfg(test)]
mod search_names_tests;
pub(crate) mod section_name;
pub(crate) mod signals;
pub(crate) mod who;
mod who_eml;
mod widen;
pub(crate) mod withdrawals;
use crate::{Ctx, Outcome, status};
/// Search selected-source records, consulting source-stated names only after an empty lookup.
pub(crate) use aliases::search as search_with_aliases;
use biomcp_adapters::mychem;
use biomcp_types::{
    DrugGet, DrugPage, DrugSearch, DrugSource, PageInfo, Request, Source, StepKind,
};
pub(crate) use openfda_label::others_unchecked;

/// Finish after source-specific guidance and retries have used the native page.
/// Coverage warnings and the date of a fully read snapshot do not imply missing rows.
pub(crate) fn finish_search(selected: DrugSource, out: &mut Outcome) {
    use biomcp_types::{ReplyData, SourceStatus};
    let unfinished = out.dropped
        || !out.incomplete.is_empty()
        || out.sources.iter().any(|row| {
            !matches!(row.status(), SourceStatus::Stale(None)) && status::lookup_unread(row)
        });
    let Some(page) = &out.page else { return };
    if !unfinished || out.status() == biomcp_types::Status::Failed {
        return;
    }
    let empty = page.total == 0 && page.returned == 0;
    status::item(out, true, false, true);
    if !empty {
        return;
    }
    out.page = None;
    if let Some(row) = out
        .sources
        .iter_mut()
        .find(|row| row.source == selected.source())
    {
        row.count = None;
    }
    // Dedicated page types require an integer total. The envelope permits an
    // absent result, while the common drug page can omit just its total.
    match &mut out.body {
        ReplyData::DrugPage {
            body: Some(page), ..
        } => page.total = None,
        ReplyData::DrugFdaPage { body, .. } => *body = None,
        ReplyData::DrugRecallPage { body, .. } => *body = None,
        ReplyData::DrugCrlPage { body, .. } => *body = None,
        ReplyData::DrugSafetyCommunicationPage { body, .. } => *body = None,
        ReplyData::DrugSafetySignalPage { body, .. } => *body = None,
        ReplyData::DrugWithdrawalPage { body, .. } => *body = None,
        ReplyData::DrugWhoPage { body, .. } => *body = None,
        ReplyData::DrugPurpleBookPage { body, .. } => *body = None,
        ReplyData::DrugPurpleBookProducts { body, .. } => *body = None,
        _ => {}
    }
}

/// Search an openFDA drug source and name each typed value sent as other words (0841).
fn openfda_search(cx: &Ctx<'_>, query: &DrugSearch, named_first: bool) -> Option<Outcome> {
    let (mut out, source, values) = match query.source() {
        DrugSource::FdaDrugRecall => (
            recall::search(cx, query, named_first),
            Source::FdaDrugRecall,
            vec![
                ("--firm", query.firm()),
                ("--status", query.status()),
                ("--reason", query.reason()),
            ],
        ),
        DrugSource::FdaCrl => (
            crl::search(cx, query),
            Source::FdaCrl,
            vec![("--company", query.company())],
        ),
        DrugSource::Drugsfda => (drugsfda::search(cx, query), Source::Drugsfda, vec![]),
        DrugSource::OpenfdaLabel => (
            openfda_label::search(cx, query),
            Source::OpenfdaLabel,
            vec![
                ("--indication", query.indication()),
                ("--mechanism-of-action", query.mechanism_of_action()),
            ],
        ),
        _ => return None,
    };
    let name = ("The drug name", query.query());
    let values = std::iter::once(name).chain(values);
    crate::openfda_text::disclose(&mut out, source, values.map(|(o, v)| (o, v, false)));
    Some(out)
}
/// Search the selected source directly without consulting another source.
fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    search_rows(cx, query, true)
}
/// Search for a get, which reads the rows only for the record a name opens, so recalls keep the
/// source's own order and one request a page (1666).
fn search_for_get(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    search_rows(cx, query, false)
}
fn search_rows(cx: &Ctx<'_>, query: &DrugSearch, named_first: bool) -> Outcome {
    if let Some(out) = openfda_search(cx, query, named_first) {
        return out;
    }
    if query.source() == DrugSource::WhoPq {
        return who::search(cx, query);
    }
    if query.source() == DrugSource::FdaDsc {
        return dsc::search(cx, query);
    }
    if matches!(query.source(), DrugSource::Chembl | DrugSource::Opentargets) {
        return native::search(cx, query);
    }
    if query.source() == DrugSource::Civic {
        return civic::search(cx, query);
    }
    if query.source() == DrugSource::Ema {
        return ema::search(cx, query);
    }
    if query.source() == DrugSource::Ddinter {
        return ddinter::search(cx, query);
    }
    mychem_search(cx, query)
}

fn mychem_search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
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
        return unsupported(query.source(), out);
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&mychem::SPEC, deadline).fresh(cx.fresh);
    let ranked = query.ranks_default_names();
    let offset = query.offset();
    let limit = query.limit();
    let result = if ranked {
        mychem::search_ranked(&leg, name.as_str(), limit, offset)
    } else {
        mychem::search(&leg, name.as_str(), limit, offset).map(|(page, received)| {
            let short =
                biomcp_adapters::native_page_short(offset, limit, page.value.total, received);
            (page, received, short, false)
        })
    };
    let error = result.as_ref().err().copied();
    let remaining = leg.command_remaining();
    out.sources
        .push(status::source(Source::Mychem, leg.finish(), error));
    match result {
        Ok((page, received, short, substance)) => {
            if substance {
                out.drug_names.push(Name::own(name));
            }
            out.include_refusals(page.refusals);
            out.problems = page.problems;
            if short {
                status::unread(&mut out, biodata::text!("/page"), Source::Mychem);
            }
            let unfinished_rank = ranked && offset < mychem::RANKED_ROWS && short;
            let advance = if unfinished_rank { 0 } else { received };
            search_results(query, cx.fresh, page.value, &mut out, advance);
            if ranked && let Some(source) = out.sources.first_mut() {
                if unfinished_rank {
                    source.guide("MyChem did not fill the native window used to rank names. The unread rows could change the ranking.");
                } else {
                    source.guide(format!(
                        "Total counts MyChem source rows. Exact names and synonyms rank first within the first {} rows. matched_name also marks synonyms.",
                        mychem::RANKED_ROWS
                    ));
                }
            }
        }
        Err(error) => out.local = status::local(error),
    }
    component_outcomes(cx, &mut out, true, ranked);
    command.finish(remaining);
    out
}
/// Get one exact native document, without fallback or automatic section expansion.
pub(crate) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    // The WHO eEML resolves its own names: its search page names each medicine.
    let mut out = if let Some(out) = mychem_scope(query) {
        out
    } else if query.source() == DrugSource::WhoEml {
        who_eml::get(cx, query)
    } else if query.source() == DrugSource::FdaDsc {
        dsc::get(cx, query)
    } else if query.source() == DrugSource::FdaCrl {
        crl::get(cx, query)
    } else if query.is_label_application() {
        label_application::get(cx, query)
    } else if let Some(native) = spaced_application(std::slice::from_ref(query)) {
        get_parts(cx, &native)
            .pop()
            .unwrap_or_else(|| empty(biomcp_types::DrugCard::into_reply(query.clone(), None)))
    } else if query.is_name() {
        aliases::get(cx, query)
    } else {
        let parts = std::slice::from_ref(query);
        let native = vec![selected_get(cx, query, true)];
        let mut found = aliases::chembl_richer(cx, parts, &native)
            .or_else(|| resolve::coded(cx, parts, &native))
            .unwrap_or(native);
        found
            .pop()
            .unwrap_or_else(|| empty(biomcp_types::DrugCard::into_reply(query.clone(), None)))
    };
    mark_bad_reply(query, &mut out);
    out
}
/// Get each part of a several-section request. A name resolves once for every part, and label
/// headings of one SPL record share one read. A name that resolves to no record answers with
/// one outcome for all parts.
pub(crate) fn get_parts(cx: &Ctx<'_>, parts: &[DrugGet]) -> Vec<Outcome> {
    let mut outcomes = if let Some(out) = parts.first().and_then(mychem_scope) {
        vec![out]
    } else if parts
        .first()
        .is_some_and(|p| p.source() == DrugSource::WhoEml)
    {
        parts.iter().map(|part| who_eml::get(cx, part)).collect()
    } else if parts
        .first()
        .is_some_and(|p| p.source() == DrugSource::FdaDsc)
    {
        parts.iter().map(|part| dsc::get(cx, part)).collect()
    } else if parts
        .first()
        .is_some_and(|p| p.source() == DrugSource::FdaCrl)
    {
        parts.iter().map(|part| crl::get(cx, part)).collect()
    } else if parts.first().is_some_and(DrugGet::is_label_application) {
        label_application::get_parts(cx, parts)
    } else if let Some(native) = spaced_application(parts) {
        return get_parts(cx, &native);
    } else if parts.first().is_some_and(DrugGet::is_name) {
        aliases::get_parts(cx, parts)
    } else {
        let native = native_parts(cx, parts, true);
        aliases::chembl_richer(cx, parts, &native)
            .or_else(|| resolve::coded(cx, parts, &native))
            .unwrap_or(native)
    };
    for (part, out) in parts.iter().zip(&mut outcomes) {
        mark_bad_reply(part, out);
    }
    outcomes
}
/// A Drugs@FDA application number typed with a space, as "NDA 021588", read as the number it
/// names: Drugs@FDA prints the type and number apart, and the number is no drug's name (1428).
fn spaced_application(parts: &[DrugGet]) -> Option<Vec<DrugGet>> {
    let first = parts.first()?;
    let typed = first.input().as_str();
    if first.source() != DrugSource::Drugsfda
        || !first.is_name()
        || !typed.contains(char::is_whitespace)
    {
        return None;
    }
    let compact: String = typed
        .split_whitespace()
        .collect::<String>()
        .to_ascii_uppercase();
    let id: biodata::DrugId = compact
        .parse()
        .ok()
        .filter(|id| DrugSource::Drugsfda.accepts(id))?;
    parts
        .iter()
        .map(|part| part.with_native_id(id.clone()).ok())
        .collect()
}
fn mychem_scope(query: &DrugGet) -> Option<Outcome> {
    if query.source() != DrugSource::Mychem {
        return None;
    }
    let guidance = mychem::get_scope(query.input().as_str())?;
    let mut out = empty(mychem_body(query));
    let mut source = biomcp_adapters::registry::outcome(
        Source::Mychem,
        biomcp_types::SourceStatus::Skipped(Some(biomcp_types::Reason::OutOfScope)),
    );
    source.guide(guidance);
    out.sources.push(source);
    status::item(&mut out, false, false, false);
    Some(out)
}

/// Get each native-ID part; label headings of one SPL record share one read.
fn selected_parts(cx: &Ctx<'_>, parts: &[DrugGet]) -> Vec<Outcome> {
    native_parts(cx, parts, false)
}

fn native_parts(cx: &Ctx<'_>, parts: &[DrugGet], check: bool) -> Vec<Outcome> {
    if !parts.is_empty()
        && parts
            .iter()
            .all(|part| part.source() == DrugSource::OpenfdaLabel)
    {
        return openfda_label::get(cx, parts, check);
    }
    if !parts.is_empty()
        && parts.iter().all(|part| {
            part.source() == DrugSource::Ema
                && part.sections() == [biomcp_types::DrugSection::Label]
        })
    {
        return ema::get_label_parts(cx, parts);
    }
    parts
        .iter()
        .map(|part| selected_get(cx, part, check))
        .collect()
}
/// Open a discovered native record with all the original section selectors.
fn selected_as(
    cx: &Ctx<'_>,
    parts: &[DrugGet],
    id: &biodata::DrugId,
    check: bool,
) -> Result<Vec<Outcome>, biomcp_types::QueryInvalid> {
    let resolved = parts
        .iter()
        .map(|query| query.with_native_id(id.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(native_parts(cx, &resolved, check))
}
/// A new outcome with `body` that carries another's source reads, problems and status.
fn fork(read: &Outcome, body: biomcp_types::ReplyData) -> Outcome {
    let mut out = empty(body);
    out.local = read.local;
    out.drug_names.clone_from(&read.drug_names);
    out.drug_line = read.drug_line;
    out.sources = read.sources.clone();
    out.problems = read.problems.clone();
    out.dropped = read.dropped;
    crate::status::restored(&mut out, read.status());
    out
}
fn mark_bad_reply(query: &DrugGet, out: &mut Outcome) {
    let source = query.source().source();
    if out.sources.iter().any(|outcome| {
        outcome.source == source && outcome.reason == Some(biomcp_types::Reason::BadReply)
    }) {
        out.problems.push(biomcp_types::Problem {
            source,
            record: None,
            field: "record".into(),
            code: biomcp_types::ProblemCode::ValueUnknown,
        });
    }
}
fn selected_get(cx: &Ctx<'_>, query: &DrugGet, check: bool) -> Outcome {
    if query.source() == DrugSource::FdaDrugRecall {
        return recall::get(cx, query);
    }
    if query.source() == DrugSource::Drugsfda {
        return drugsfda::get(cx, query);
    }
    if matches!(query.source(), DrugSource::Chembl | DrugSource::Opentargets) {
        return native::get(cx, query);
    }
    if query.source() == DrugSource::OpenfdaLabel {
        return openfda_label::get(cx, std::slice::from_ref(query), check)
            .pop()
            .unwrap_or_else(|| empty(biomcp_types::DrugCard::into_reply(query.clone(), None)));
    }
    if query.source() == DrugSource::Civic {
        return civic::get(cx, query);
    }
    if query.source() == DrugSource::Ema {
        return ema::get(cx, query);
    }
    if query.source() == DrugSource::Ddinter {
        return ddinter::get(cx, query);
    }
    let mut out = empty(mychem_body(query));
    let xrefs = matches!(out.body, biomcp_types::ReplyData::DrugXrefs { .. });
    if query.source() != DrugSource::Mychem || !query.supports_sections() {
        return unsupported(query.source(), out);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&mychem::SPEC, deadline).fresh(cx.fresh);
    let result = mychem::get(&leg, &query.input().to_string());
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    let remaining = leg.command_remaining();
    out.sources
        .push(status::source(Source::Mychem, leg.finish(), error));
    if let Ok(document) = result {
        {
            let unavailable = out
                .sources
                .iter()
                .any(|s| s.state == biomcp_types::SourceState::Stale);
            crate::status::item(&mut out, true, false, unavailable);
        };
        if xrefs {
            link_page(query, cx.fresh, document, &mut out);
        } else {
            if document
                .value
                .card
                .available_sections
                .contains(&biomcp_types::DrugSection::Xrefs)
                && let Some(request) = crate::next::checked(
                    query.for_section(biomcp_types::DrugSection::Xrefs),
                    biomcp_types::Source::Mychem,
                    &mut out.problems,
                )
            {
                out.next.push(crate::next::Step::run(
                    StepKind::Section,
                    &[request.source().source()],
                    Request::GetDrug(request),
                    cx.fresh,
                ));
            }
            if document.refusals == biomcp_adapters::Refusal::Refused {
                crate::status::item(&mut out, true, false, true);
            }
            out.problems = document.problems;
            out.body = (document.value.card).with_query(query.clone());
        }
    }
    component_outcomes(cx, &mut out, false, false);
    command.finish(remaining);
    out
}
fn mychem_body(query: &DrugGet) -> biomcp_types::ReplyData {
    match query.sections() {
        [biomcp_types::DrugSection::Xrefs] => {
            biomcp_types::DrugXrefs::into_reply(query.clone(), None)
        }
        _ => biomcp_types::DrugCard::into_reply(query.clone(), None),
    }
}

fn link_page(
    query: &DrugGet,
    fresh: bool,
    document: biomcp_adapters::Mapped<mychem::DrugDocument>,
    out: &mut Outcome,
) {
    let card = document.value.card;
    let total = document.value.xrefs.len() as u64;
    let offset = query.section_offset().unwrap_or(0);
    let records: Box<[_]> = document
        .value
        .xrefs
        .iter()
        .skip(offset as usize)
        .take(query.section_limit().unwrap_or(10) as usize)
        .cloned()
        .collect();
    let returned = records.len() as u32;
    if let Some(offset) = offset
        .checked_add(returned)
        .filter(|next| returned > 0 && u64::from(*next) < total)
        && let Some(request) = crate::next::checked(
            query.at_section_offset(offset),
            biomcp_types::Source::Mychem,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[request.source().source()],
            Request::GetDrug(request),
            fresh,
        ));
    }
    if document.refusals == biomcp_adapters::Refusal::Refused {
        crate::status::item(out, true, false, true);
    }
    out.problems = document.problems;
    out.page = Some(PageInfo {
        offset,
        returned,
        total,
        pool: None,
        truncated: None,
    });
    out.body = (biomcp_types::DrugXrefs {
        identity: card.header,
        xrefs: biomcp_types::Section::Data {
            source: Source::Mychem,
            data: biomcp_types::DrugRecords {
                records,
                offset,
                total: Some(total),
                truncated: None,
                release: {
                    let mut record = biodata::SourceRelease::default();
                    record.version = card.details.version;
                    record
                },
                content_revision: None,
                retrieved: card.retrieved,
            },
        },
    })
    .with_query(query.clone());
}

pub(super) use crate::status::empty;
fn unsupported(source: DrugSource, mut out: Outcome) -> Outcome {
    out.sources.push(biomcp_adapters::registry::outcome(
        source.source(),
        biomcp_types::SourceStatus::Skipped(Some(biomcp_types::Reason::Unsupported)),
    ));
    out
}

fn component_outcomes(cx: &Ctx<'_>, out: &mut Outcome, search: bool, ranked: bool) {
    let Some(parent) = out.sources.first().cloned() else {
        return;
    };
    out.sources.extend(components(cx, &parent, search, ranked));
}

/// The sources a MyChem reply carries, so a later disabled source can withhold stored names.
fn components(
    cx: &Ctx<'_>,
    parent: &biomcp_types::SourceOutcome,
    search: bool,
    ranked: bool,
) -> Vec<biomcp_types::SourceOutcome> {
    mychem::requested_components(search, ranked)
        .filter_map(|component| {
            let source = component.native_source?;
            Some(biomcp_adapters::registry::outcome(
                source,
                if component.disabled(cx.fetch) {
                    biomcp_types::SourceStatus::Skipped(Some(biomcp_types::Reason::Disabled))
                } else {
                    parent.status()
                },
            ))
        })
        .collect()
}

mod native;
fn searched(query: &DrugSearch, fresh: bool, page: DrugPage, out: &mut Outcome) {
    let received = page.items.len() as u32;
    search_results(query, fresh, page, out, received);
}
fn search_results(
    query: &DrugSearch,
    fresh: bool,
    page: DrugPage,
    out: &mut Outcome,
    received: u32,
) {
    status::search(out);
    let returned = page.items.len() as u32;
    out.sources.iter_mut().for_each(|s| {
        s.count = page.total;
        s.retrieved_count = Some(returned);
    });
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
            biomcp_types::Source::Mychem,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[get.source().source()],
                Request::GetDrug(get),
                fresh,
            ));
        }
    }
    if let Some(offset) = query
        .offset()
        .checked_add(received)
        .filter(|n| received > 0 && page.total.is_some_and(|t| u64::from(*n) < t))
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::SearchDrug(query.at_offset(offset)),
            fresh,
        ));
    }
    out.body = page.with_query(query.clone());
}

pub(crate) mod label_bound;
mod label_carriers;

/// Refuse an internal native selection failure with source and field diagnostics.
pub(super) fn rejected_input(source: DrugSource, field: &str, mut out: Outcome) -> Outcome {
    out.problems.push(biomcp_types::Problem {
        source: source.source(),
        record: None,
        field: field.into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    });
    if let Some(existing) = out.sources.iter_mut().find(|s| s.source == source.source()) {
        existing.set_status(biomcp_types::SourceStatus::Failed(Some(
            biomcp_types::Reason::BadReply,
        )));
    } else {
        out.sources.push(biomcp_adapters::registry::outcome(
            source.source(),
            biomcp_types::SourceStatus::Failed(Some(biomcp_types::Reason::BadReply)),
        ));
    }
    status::item(&mut out, false, true, false);
    out
}
