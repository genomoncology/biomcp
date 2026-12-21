//! Stored cards and independently acquired bounded metadata sections.
use biomcp_types::ReplyBody;
mod copy_number;
mod files;
mod rows;
mod structural_variants;
use super::{empty, finish};
use crate::{Ctx, Outcome};
use biomcp_adapters::cbioportal::{SPEC, studies};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    CopyReceipt, PageInfo, Problem, ProblemCode, ReplyData, Request, Section, Source, Status,
    StepKind, StudyCard, StudyGet, StudyProfiles, StudySampleLists, StudySection,
};
/// A typed gene is looked up in HGNC before the study is read, by the one rule every
/// gene-taking command shares (1427): `braf` and HER2 are read as BRAF and ERBB2 and the reply
/// says so; an alias of several genes, or a failed lookup, leaves the answer `partial`. An
/// Entrez GeneID, which cBioPortal reads itself, goes as typed.
pub(crate) fn get(cx: &Ctx<'_>, q: &StudyGet) -> Outcome {
    let Some(typed) = q
        .gene()
        .filter(|gene| !gene.as_str().bytes().all(|b| b.is_ascii_digit()))
        .and_then(|gene| gene.as_str().parse::<biodata::GeneSymbol>().ok())
    else {
        return get_spelled(cx, q);
    };
    crate::gene::run_named(
        cx,
        &typed,
        biodata::text!("/query/gene"),
        crate::gene::found,
        |symbol| get_spelled(cx, &q.with_gene(symbol)),
        |gene| {
            crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::Cbioportal],
                Request::GetStudy(q.with_gene(gene)),
                cx.fresh,
            )
        },
    )
}

/// A study ID typed in another letter case, such as SKCM_TCGA_PAN_CAN_ATLAS_2018, is read again
/// under the catalog's one spelling of it, and the reply says so.
fn get_spelled(cx: &Ctx<'_>, q: &StudyGet) -> Outcome {
    let out = get_once(cx, q);
    // cBioPortal study IDs are lower case, so only an ID typed with capitals is read again.
    let typed = q.id().as_str();
    if out.status() != Status::Absent
        || q.gwas_accession().is_some()
        || typed == typed.to_ascii_lowercase()
    {
        return out;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&SPEC, deadline);
    let spelled = studies::spelled(&leg, q.id());
    let report = leg.finish();
    command.finish(deadline.remaining());
    let id = match spelled {
        Ok(Some(id)) => id,
        Ok(None) => return out,
        // Whether the catalog holds the ID in another case is unknown, so it is not absent.
        Err(error) => {
            let mut out = out;
            out.sources
                .retain(|source| source.source != Source::Cbioportal);
            out.sources.push(crate::status::source(
                Source::Cbioportal,
                report,
                Some(error),
            ));
            out.local = out.local.or(crate::status::local(error));
            crate::status::item(&mut out, false, true, false);
            return out;
        }
    };
    let mut again = get_once(cx, &q.with_id(id.clone()));
    if let Some(source) = again
        .sources
        .iter_mut()
        .find(|source| source.source == Source::Cbioportal)
    {
        source.guide(format!(
            "cBioPortal study IDs are case-sensitive; {} is read as {id}.",
            q.id()
        ));
    }
    again
}

/// Exact case-sensitive catalog card or one bounded independent metadata collection.
fn get_once(cx: &Ctx<'_>, q: &StudyGet) -> Outcome {
    let mut out = empty(match q.section() {
        Some(StudySection::Profiles) => biomcp_types::StudyProfiles::into_reply(q.clone(), None),
        Some(StudySection::SampleLists) => {
            biomcp_types::StudySampleLists::into_reply(q.clone(), None)
        }
        Some(StudySection::Mutations) => biomcp_types::StudyMutations::into_reply(q.clone(), None),
        Some(StudySection::StructuralVariants) => {
            biomcp_types::StudyStructuralVariants::into_reply(q.clone(), None)
        }
        Some(StudySection::Samples) => biomcp_types::StudySamples::into_reply(q.clone(), None),
        Some(StudySection::Files) => biomcp_types::StudyFiles::into_reply(q.clone(), None),
        Some(StudySection::Cna) => biomcp_types::StudyCopyNumber::into_reply(q.clone(), None),
        _ => biomcp_types::StudyCard::into_reply(q.clone(), None),
    });
    if let Some(id) = q.gwas_accession() {
        crate::status::item(&mut out, false, false, false);
        out.next.push(crate::next::Step::run(
            StepKind::Pivot,
            &[Source::Gwas],
            biomcp_types::GwasGet::study(id).into(),
            false,
        ));
        return out;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    if super::blocked(cx, q.id().as_str(), &mut out) {
        command.finish(deadline.remaining());
        return out;
    }
    if matches!(q.section(), None | Some(StudySection::All)) {
        let leg = cx.fetch.leg(&SPEC, deadline);
        let result = card(&leg, q, &mut out);
        finish(&mut out, leg, result.err());
        if let ReplyData::StudyCard { body: Some(_), .. } = out.body {
            for section in [
                StudySection::Profiles,
                StudySection::SampleLists,
                StudySection::Files,
                StudySection::Samples,
            ] {
                next(&mut out, cx, StepKind::Section, q.with_section(section));
            }
            if q.gene().is_some() {
                next(
                    &mut out,
                    cx,
                    StepKind::Section,
                    q.with_section(StudySection::Mutations),
                );
            }
        }
    }
    if q.section() == Some(StudySection::All)
        && !matches!(out.body, ReplyData::StudyCard { body: Some(_), .. })
    {
        command.finish(deadline.remaining());
        return out;
    }
    sections(cx, q, deadline, &mut out);
    files::section(cx, q, deadline, &mut out);
    rows::section(cx, q, deadline, &mut out);
    copy_number::section(cx, q, deadline, &mut out);
    structural_variants::section(cx, q, deadline, &mut out);
    command.finish(deadline.remaining());
    out
}
fn sections(cx: &Ctx<'_>, q: &StudyGet, deadline: biomcp_fetch::Deadline<'_>, out: &mut Outcome) {
    if matches!(
        q.section(),
        Some(StudySection::Profiles | StudySection::SampleLists | StudySection::All)
    ) {
        for section in [StudySection::Profiles, StudySection::SampleLists] {
            if q.section() == Some(section) || q.section() == Some(StudySection::All) {
                let leg = cx.fetch.leg(&SPEC, deadline).fresh(cx.fresh);
                let query = if q.section() == Some(StudySection::All) {
                    q.with_section(section)
                } else {
                    q.clone()
                };
                let result = section_page(&leg, &query, cx, out);
                let error = result.err();
                if matches!(error, Some(RequestError::Source(e)) if e.reason == biomcp_types::Reason::BadReply)
                {
                    out.problems.push(Problem {
                        source: Source::Cbioportal,
                        record: biodata::Text::new(q.id().as_str()).ok(),
                        field: match section {
                            StudySection::Profiles => "profiles",
                            _ => "sample-lists",
                        }
                        .into(),
                        code: ProblemCode::CollectionIncomplete,
                    });
                }
                if q.section() == Some(StudySection::All) {
                    section_error(out, section, error);
                }
                let was_partial = out.status() == Status::Partial;
                finish(out, leg, error);
                if q.section() == Some(StudySection::All) && (error.is_some() || was_partial) {
                    crate::status::item(out, true, false, true);
                }
            }
        }
    }
}
fn card(leg: &Leg<'_>, q: &StudyGet, out: &mut Outcome) -> Result<(), RequestError> {
    let (row, info) = studies::card(leg, q.id())?;
    out.include_refusals(row.refusals);
    out.problems.extend(row.problems);
    let row = row.value;
    let snapshot = studies::snapshot(&info)?;
    if row.is_none() {
        leg.retain_copy(CopyReceipt::cached(
            info.retrieved_at,
            Some(snapshot.revision.clone()),
        ));
    }
    crate::status::item(out, row.is_some(), false, false);
    let source_url = format!("https://www.cbioportal.org/study/summary?id={}", q.id())
        .parse()
        .map_err(|_| biomcp_fetch::bad_reply(Source::Cbioportal, None))?;
    out.body = biomcp_types::StudyCard::into_reply(
        q.clone(),
        row.map(|study| StudyCard {
            source_url,
            study,
            snapshot,
            profiles: None,
            sample_lists: None,
            files: None,
            mutations: None,
            samples: None,
        }),
    );
    Ok(())
}
fn section_page(
    leg: &Leg<'_>,
    q: &StudyGet,
    cx: &Ctx<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    match q.section() {
        Some(StudySection::Profiles) => {
            let records = studies::profiles(leg, q.id(), q.section_offset(), q.section_limit())?;
            out.include_refusals(records.window.refusals());
            out.problems.extend(records.problems);
            let partial = records.rejected != 0 || records.incomplete;
            let next_offset = records.window.next_offset();
            let page = PageInfo {
                offset: records.window.offset(),
                returned: records.window.rows.len() as u32,
                total: records.window.total().unwrap_or(0),
                pool: None,
                truncated: None,
            };
            let items = records.window.rows.into();
            let data = StudyProfiles {
                study_id: q.id().clone(),
                total: page.total,
                items,
                page: page.clone(),
                acquired: records.acquired,
            };
            if let ReplyData::StudyCard {
                body: Some(card), ..
            } = &mut out.body
            {
                card.profiles = Some(Section::Data {
                    source: Source::Cbioportal,
                    data,
                });
            } else {
                out.body = data.with_query(q.clone());
                out.page = Some(page.clone());
            }
            continuation(out, cx, q, partial, next_offset);
        }
        Some(StudySection::SampleLists) => {
            let records =
                studies::sample_lists(leg, q.id(), q.section_offset(), q.section_limit())?;
            out.include_refusals(records.window.refusals());
            out.problems.extend(records.problems);
            let partial = records.rejected != 0 || records.incomplete;
            let next_offset = records.window.next_offset();
            let page = PageInfo {
                offset: records.window.offset(),
                returned: records.window.rows.len() as u32,
                total: records.window.total().unwrap_or(0),
                pool: None,
                truncated: None,
            };
            let items = records.window.rows.into();
            let data = StudySampleLists {
                study_id: q.id().clone(),
                total: page.total,
                items,
                page: page.clone(),
                acquired: records.acquired,
            };
            if let ReplyData::StudyCard {
                body: Some(card), ..
            } = &mut out.body
            {
                card.sample_lists = Some(Section::Data {
                    source: Source::Cbioportal,
                    data,
                });
            } else {
                out.body = data.with_query(q.clone());
                out.page = Some(page.clone());
            }
            continuation(out, cx, q, partial, next_offset);
        }
        _ => {}
    }
    Ok(())
}
fn continuation(
    out: &mut Outcome,
    cx: &Ctx<'_>,
    q: &StudyGet,
    // Rejected rows or a row missing a source value.
    partial: bool,
    next_offset: Option<u32>,
) {
    if partial {
        crate::status::item(out, true, false, true);
    } else if out.status() != Status::Partial {
        crate::status::item(out, true, false, false);
    }
    if let Some(offset) = next_offset
        && let Some(query) = crate::next::checked(
            q.at_section_offset(offset),
            biomcp_types::Source::Cbioportal,
            &mut out.problems,
        )
    {
        next(out, cx, StepKind::Page, query);
    }
}
fn next(out: &mut Outcome, cx: &Ctx<'_>, kind: StepKind, query: StudyGet) {
    out.next.push(crate::next::Step::run(
        kind,
        &[biomcp_types::Source::Cbioportal],
        Request::GetStudy(query),
        cx.fresh,
    ));
}
fn section_error(out: &mut Outcome, section: StudySection, error: Option<RequestError>) {
    let Some(error) = error else { return };
    let reason = crate::status::reason(error).unwrap_or(biomcp_types::Reason::BadReply);
    if let ReplyData::StudyCard {
        body: Some(card), ..
    } = &mut out.body
    {
        match section {
            StudySection::Profiles => {
                card.profiles = Some(Section::unavailable(Source::Cbioportal, reason))
            }
            StudySection::SampleLists => {
                card.sample_lists = Some(Section::unavailable(Source::Cbioportal, reason))
            }
            _ => {}
        }
    }
}
