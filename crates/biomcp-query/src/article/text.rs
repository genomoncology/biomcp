//! Bounded body selection under one command budget, including PMID resolution.
pub use super::save::Download;
use crate::{Ctx, Outcome, status};
use biodata::{Pmcid, Text};
use biomcp_types::ReplyBody;

use biomcp_adapters::{europepmc, jats, pmc_oa, pubmed};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::ArticleInput;
use biomcp_types::{
    ArticleGet, ArticleResolution, ArticleText, ArticleTextResult, Reason, ReplyData, Request,
    Section, Source, Status, StepKind, TextContent, TextHit,
};
/// Read a bounded part or find page through the same transport and command budget.
pub(crate) fn read(cx: &Ctx<'_>, query: &ArticleText) -> Outcome {
    match query.clone().into_request() {
        Request::GetArticle(card) => super::get::get(cx, &card),
        Request::ArticleText(reader) => download(cx, &reader, false).out,
        _ => crate::status::ready(ReplyData::Usage(biomcp_types::UsageError::argument(
            "input".into(),
        ))),
    }
}
/// Obtain the whole document for an explicit binary-owned save.
pub fn download(cx: &Ctx<'_>, query: &ArticleText, allow: bool) -> super::save::Download {
    let mut save = super::save::State::new(allow);
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let mut out = crate::status::ready(
        (ArticleTextResult {
            text_withheld: None,
            pmcid: None,
            content: if matches!(query.input(), ArticleInput::Pmid(_)) {
                Section::unavailable(Source::PmcOa, Reason::NotOpen)
            } else {
                Section::NotApplicable
            },
        })
        .with_query(query.clone()),
    );
    let Ok(selection) = super::protein_change::Selection::new(query.find(), query.variant()) else {
        let option = if query.variant().is_some() {
            "--variant"
        } else {
            "--find"
        };
        out.body = ReplyData::Usage(biomcp_types::UsageError::TextPositionError(option));
        return super::save::Download { out, file: None };
    };
    let mut card = None;
    let result = execute(
        cx,
        query,
        &selection,
        &mut deadline,
        &mut out,
        &mut save,
        &mut card,
    );
    if let Err(error) = result {
        download_error(query, error, &mut out);
    }
    if query.is_default_pmid()
        && matches!(&out.body, ReplyData::ArticleTextResult { body: Some(body), .. }
            if matches!(body.content, Section::Unavailable { reason: Reason::NotOpen, .. }))
    {
        let (request, card) =
            card.unwrap_or_else(|| super::get::text_card(cx, query.input(), &mut deadline));
        out = super::get::closed_card(&request, card, out);
    } else if let Some((_, card)) = card {
        let partial = card.status() == Status::Partial;
        super::get::carry(&mut out, card);
        if out.status() == Status::Complete {
            status::item(&mut out, true, false, partial);
        }
    }
    command.finish(deadline.remaining());
    super::next::text(query, &mut out);
    super::save::Download {
        out,
        file: save.file,
    }
}
fn download_error(query: &ArticleText, error: RequestError, out: &mut Outcome) {
    out.local = out.local.or(status::local(error));
    crate::status::item(out, false, true, false);
    if let ReplyData::ArticleTextResult {
        body: Some(body), ..
    } = &mut out.body
    {
        let default_source = if matches!(query.input(), ArticleInput::EuropePmc(_)) {
            Source::EuropePmc
        } else {
            Source::PmcOa
        };
        let source = match error {
            RequestError::Source(e) => e.source,
            _ => default_source,
        };
        let reason = crate::status::reason(error).unwrap_or(Reason::Unavailable);
        body.content = Section::unavailable(source, reason);
    }
    out.next.push(crate::next::Step::run(
        StepKind::Fresh,
        &super::next::text_sources(query.input()),
        Request::ArticleText(query.clone()),
        true,
    ));
}

pub(super) fn resolve<'a>(
    cx: &Ctx<'a>,
    input: &ArticleInput,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<Pmcid>, RequestError> {
    match input {
        ArticleInput::Pmcid(id) => Ok(Some(*id)),
        ArticleInput::Pmid(id) => {
            let leg = cx.fetch.leg(&pubmed::SPEC, *deadline).fresh(cx.fresh);
            let started = leg.remaining();
            let result = pubmed::summaries(&leg, &[*id], cx.ncbi_email.as_ref());
            *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
            let source =
                status::source(Source::PubMed, leg.finish(), result.as_ref().err().copied());
            if source.state == biomcp_types::SourceState::Stale {
                crate::status::item(out, true, false, true);
            }
            out.sources.push(source);
            let mapped = result?;
            out.include_refusals(mapped.refusals);
            if out.dropped {
                crate::status::item(out, true, false, true);
            }
            status::append(&mut out.problems, mapped.problems);
            let header = mapped
                .value
                .into_iter()
                .find(|h| h.pmid == Some(*id))
                .ok_or(biomcp_fetch::SourceError {
                    source: Source::PubMed,
                    reason: Reason::BadReply,
                    status: None,
                    tls_cause: None,
                    retry_after: None,
                })?;
            Ok(header.pmcid)
        }
        ArticleInput::Doi(_) | ArticleInput::EuropePmc(_) => Ok(None),
    }
}
fn execute<'a>(
    cx: &Ctx<'a>,
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
    save: &mut super::save::State,
    card: &mut Option<(ArticleGet, Outcome)>,
) -> Result<(), RequestError> {
    if let ArticleInput::EuropePmc(id) = query.input() {
        return preprint(cx, query, selection, id, deadline, out, save);
    }
    let mut id = resolve(cx, query.input(), deadline, out)?;
    if id.is_none() && query.is_default_pmid() {
        let detail = super::get::text_card(cx, query.input(), deadline);
        if let ReplyData::ArticleCards {
            body: Some(cards), ..
        } = &detail.1.body
        {
            id = cards.items.iter().find_map(|item| match &item.answer {
                Some(ArticleResolution::Resolved { card, .. }) => card.identity.pmcid(),
                _ => None,
            });
        }
        *card = Some(detail);
    }
    let Some(id) = id else {
        if matches!(query.input(), ArticleInput::Pmid(_)) {
            let mut source =
                biomcp_adapters::registry::outcome(Source::PmcOa, biomcp_types::SourceStatus::Ok);
            pmc_oa::no_open_copy(&mut source, true);
            out.sources.push(source);
        }
        return Ok(());
    };
    read_pmc(cx, query, selection, id, deadline, out, save)
}

fn read_pmc<'a>(
    cx: &Ctx<'a>,
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    id: Pmcid,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
    save: &mut super::save::State,
) -> Result<(), RequestError> {
    let leg = cx.fetch.leg(&pmc_oa::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let pmid = match query.input() {
        ArticleInput::Pmid(id) => Some(*id),
        _ => None,
    };
    let result = pmc_oa::read(&leg, id, pmid).map(|mapped| {
        out.include_refusals(mapped.refusals);
        out.problems.extend(mapped.problems);
        mapped.value
    });
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    observe_pmc(out, leg.finish(), &result);
    if matches!(result, Err(RequestError::Source(error)) if error.reason == Reason::Disabled) {
        out.body = (ArticleTextResult {
            text_withheld: Some(biomcp_adapters::article_rights::text_withheld(
                &ArticleInput::Pmcid(id),
            )),
            pmcid: Some(id),
            content: Section::unavailable(Source::PmcOa, Reason::Disabled),
        })
        .with_query(query.clone());
        crate::status::item(out, true, false, false);
        return Ok(());
    }
    let content = match result? {
        None => Section::unavailable(Source::PmcOa, Reason::NotOpen),
        Some(document) => {
            out.dropped |= document.body.refusals == biomcp_adapters::Refusal::Refused;
            out.problems.extend(document.problems.clone());
            let Some(content) = select(
                query,
                selection,
                ArticleInput::Pmcid(id),
                &document,
                out,
                save,
            )?
            else {
                out.body = ReplyData::Usage(position_error(query, &document));
                return Ok(());
            };
            Section::Data {
                source: Source::PmcOa,
                data: content,
            }
        }
    };
    let text_withheld = (cx.fetch.disabled_use(biomcp_types::Use::PerRecord)
        && matches!(
            content,
            Section::Unavailable {
                reason: Reason::NotOpen,
                ..
            }
        ))
    .then(|| biomcp_types::WithheldArticleText {
        reason: Reason::NotOpen,
        url: biomcp_adapters::article_rights::text_withheld(&biomcp_types::ArticleInput::Pmcid(id))
            .url,
    });
    out.body = (ArticleTextResult {
        text_withheld,
        pmcid: Some(id),
        content,
    })
    .with_query(query.clone());
    Ok(())
}
fn observe_pmc(
    out: &mut Outcome,
    report: biomcp_fetch::LegReport,
    result: &Result<Option<pmc_oa::Document>, RequestError>,
) {
    let mut source = status::source(Source::PmcOa, report, result.as_ref().err().copied());
    if matches!(result, Ok(None)) {
        pmc_oa::no_open_copy(&mut source, true);
        if source.state != biomcp_types::SourceState::Stale {
            crate::status::item(out, false, false, false);
        }
    }
    if source.state == biomcp_types::SourceState::Stale {
        crate::status::item(out, true, false, true);
    }
    out.sources.push(source);
}

fn select(
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    input: ArticleInput,
    document: &pmc_oa::Document,
    out: &mut Outcome,
    save: &mut super::save::State,
) -> Result<Option<TextContent>, RequestError> {
    let (source, prefix) = if matches!(query.input(), ArticleInput::EuropePmc(_)) {
        (Source::EuropePmc, "Europe PMC")
    } else {
        (Source::PmcOa, "PMC")
    };
    let scope = Text::new(&document.body.scope(prefix))
        .map_err(|_| biomcp_fetch::bad_reply(source, None))?;
    let total_parts = document
        .body
        .parts
        .last()
        .map_or(0, |part| part.meta.number);
    let mut content = TextContent {
        saved: None,
        url: None,
        forms: selection.forms.clone(),
        license: document.license,
        version: document.version,
        scope,
        part: None,
        total_parts,
        excerpt: None,
        hits: None,
        search_message: None,
    };
    if query.save().is_some() {
        content.url = Some(document.url.clone());
        if save.text(query.input(), document).is_none() {
            return Ok(None);
        }
    } else if let Some(number) = query.selected_part() {
        let Some(part) = document.body.parts.iter().find(|p| p.meta.number == number) else {
            return Ok(None);
        };
        content.part = Some(number);
        content.excerpt = biodata::Markdown::new(
            &part
                .rows
                .iter()
                .map(|r| document.body.fragment(r))
                .collect::<Vec<_>>()
                .join(part.separator),
        )
        .ok()
        .map(|markdown| {
            let mut record = biodata::ArticleBodyExcerpt::new(markdown);
            record.heading_path = part.context.heading_path.clone();
            record
        });
        if part.continuation {
            let Some(next) = number.checked_add(1) else {
                return Ok(None);
            };
            super::sections::fulltext::next_input(input, next, &mut out.next, &mut out.problems);
        }
    } else {
        let Some(found) = find(query, selection, document, out) else {
            return Ok(None);
        };
        if found.is_empty() {
            record_no_match(query, selection, source, &mut content, out);
        }
        content.hits = Some(found);
    }
    Ok(Some(content))
}

fn record_no_match(
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    source: Source,
    content: &mut TextContent,
    out: &mut Outcome,
) {
    let page_total = out.page.as_ref().map_or(0, |page| page.total);
    let message = no_match_message(
        query,
        selection,
        content.scope.as_str(),
        content.total_parts,
        page_total,
    );
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == source)
    {
        report.guide(message.clone());
    }
    content.search_message = Some(message);
}

fn no_match_message(
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    scope: &str,
    total_parts: u32,
    page_total: u64,
) -> String {
    let parts = if total_parts == 1 {
        "1 part".to_owned()
    } else {
        format!("{total_parts} parts")
    };
    let searched = if let Some(variant) = query.variant() {
        if let Some(forms) = &selection.forms {
            format!("\"{variant}\" (forms: {})", forms.join(", "))
        } else {
            format!("\"{variant}\"")
        }
    } else if let Some(find) = query.find() {
        format!("\"{find}\"")
    } else {
        "the search term".to_owned()
    };
    if page_total == 0 {
        format!("No match for {searched} in {scope} ({parts}).")
    } else {
        format!(
            "No remaining matches for {searched} at offset {} (total {page_total}) in {scope} ({parts}).",
            query.offset()
        )
    }
}

fn position_error(query: &ArticleText, document: &pmc_oa::Document) -> biomcp_types::UsageError {
    if query.selected_part().is_some_and(|number| {
        !document
            .body
            .parts
            .iter()
            .any(|part| part.meta.number == number)
    }) {
        biomcp_types::UsageError::ArticlePartRange {
            input: query.input().clone(),
            last: document
                .body
                .parts
                .iter()
                .map(|part| part.meta.number)
                .max()
                .unwrap_or(0),
        }
    } else {
        biomcp_types::UsageError::TextPositionError("--offset")
    }
}

fn find(
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    document: &pmc_oa::Document,
    out: &mut Outcome,
) -> Option<Box<[TextHit]>> {
    let needles: Vec<_> = selection.needles.iter().map(|v| v.to_lowercase()).collect();
    let matching: Vec<_> = document
        .body
        .rows
        .iter()
        .map(|r| crate::text_find::contains(r.plain.as_str(), &needles))
        .collect();
    let hits = matches(document, &matching);
    let found =
        crate::text_find::page(&hits, query.offset(), jats::TEXT_BYTES, |(_, path, row)| {
            Some(jats::escaped_bytes(row) + serde_json::to_vec(path).ok()?.len() + 128)
        })?;
    let page = found
        .hits
        .iter()
        .map(|(part, path, row)| {
            Some(TextHit {
                part: *part,
                excerpt: {
                    let mut record =
                        biodata::ArticleBodyExcerpt::new(biodata::Markdown::new(row).ok()?);
                    record.heading_path = path.clone();
                    record
                },
            })
        })
        .collect::<Option<Vec<_>>>()?;
    if let Some(following) = found.following {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &super::next::text_sources(query.input()),
            Request::ArticleText(query.page(following)),
            false,
        ));
    }
    out.page = Some(found.info);
    Some(page.into())
}

type Hit = (u32, Box<[Text]>, String);
fn matches(document: &pmc_oa::Document, matching: &[bool]) -> Vec<Hit> {
    let mut hits = Vec::new();
    for part in &document.body.parts {
        let matching_rows: Vec<_> = part
            .rows
            .iter()
            .filter(|r| matching.get(r.source_row).copied().unwrap_or(false))
            .collect();
        if matching_rows.is_empty() {
            continue;
        }
        if let Some(context) = &part.context.table_heading {
            let data: Vec<_> = matching_rows
                .iter()
                .filter(|r| {
                    document
                        .body
                        .rows
                        .get(r.source_row)
                        .is_some_and(|r| !r.context)
                })
                .map(|r| document.body.fragment(r))
                .collect();
            let markdown = if data.is_empty() {
                context.as_str().to_owned()
            } else {
                format!("{context}\n{}", data.join("\n"))
            };
            hits.push((
                part.meta.number,
                part.context.heading_path.clone(),
                markdown,
            ));
        } else {
            hits.extend(matching_rows.into_iter().map(|r| {
                (
                    part.meta.number,
                    part.context.heading_path.clone(),
                    document.body.fragment(r).to_owned(),
                )
            }));
        }
    }
    hits
}

fn preprint<'a>(
    cx: &Ctx<'a>,
    query: &ArticleText,
    selection: &super::protein_change::Selection,
    id: &biodata::EuropePmcId,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
    save: &mut super::save::State,
) -> Result<(), RequestError> {
    let leg = cx.fetch.leg(&europepmc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let result = europepmc::read(&leg, id);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let source = status::source(
        Source::EuropePmc,
        leg.finish(),
        result.as_ref().err().copied(),
    );
    if source.state == biomcp_types::SourceState::Stale {
        crate::status::item(out, true, false, true);
    }
    out.sources.push(source);
    if matches!(result, Err(RequestError::Source(error)) if error.reason == Reason::Disabled) {
        out.body = (ArticleTextResult {
            text_withheld: Some(biomcp_adapters::article_rights::text_withheld(
                query.input(),
            )),
            pmcid: None,
            content: Section::unavailable(Source::EuropePmc, Reason::Disabled),
        })
        .with_query(query.clone());
        crate::status::item(out, true, false, false);
        return Ok(());
    }
    let mapped = result?;
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems);
    let Some(document) = mapped.value else {
        out.body = (ArticleTextResult {
            text_withheld: None,
            pmcid: None,
            content: Section::unavailable(Source::EuropePmc, Reason::NotOpen),
        })
        .with_query(query.clone());
        return Ok(());
    };
    let Some(content) = select(
        query,
        selection,
        query.input().clone(),
        &document,
        out,
        save,
    )?
    else {
        out.body = ReplyData::Usage(position_error(query, &document));
        return Ok(());
    };
    out.body = (ArticleTextResult {
        text_withheld: None,
        pmcid: None,
        content: Section::Data {
            source: Source::EuropePmc,
            data: content,
        },
    })
    .with_query(query.clone());
    Ok(())
}
