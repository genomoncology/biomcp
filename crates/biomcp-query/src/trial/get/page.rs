mod eligibility;
mod publications;
pub(in crate::trial) mod results;
mod sites;
use super::Snapshot;
use crate::{Outcome, TrialArmProjection};
use biodata::{NctId, Text};
use biomcp_fetch::{CacheError, RequestError};
use biomcp_types::{
    Request, Section, Source, SourceRecord, StepKind, TrialCardItem, TrialGet, TrialRecords,
    TrialSection, TrialSections,
};

/// A character offset must fall inside the text; a record offset past the end is an empty page.
/// The text length an offset is past, when it is past the end of the eligibility text.
pub(super) fn past_text(query: &TrialGet, snapshot: &Snapshot) -> Option<usize> {
    let d = &snapshot.detail;
    match query.sections().first() {
        Some(TrialSection::Eligibility) => {
            let total = d
                .eligibility
                .as_ref()
                .and_then(|e| e.criteria.as_ref())
                .map_or(0, |s| s.as_str().chars().count());
            (query.offset() as usize > total).then_some(total)
        }
        _ => None,
    }
}
pub(super) fn render(
    query: &TrialGet,
    input: NctId,
    mut snapshot: Snapshot,
    pool: Option<Text>,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
    batch_bytes: usize,
) -> Result<TrialCardItem, RequestError> {
    let requested = |section| {
        query.sections().contains(&section) || query.sections().contains(&TrialSection::All)
    };
    let id = snapshot.detail.nct_id;
    let mut sections = TrialSections::default();
    if requested(TrialSection::Eligibility) {
        sections.eligibility = Some(eligibility::render(query, &snapshot, pool.as_ref(), out));
    }
    results::render(
        query,
        &snapshot,
        pool.as_ref(),
        &mut sections,
        out,
        batch_bytes,
    )?;
    records_sections(
        query,
        &snapshot,
        pool.as_ref(),
        &mut sections,
        out,
        arm_projection,
    )?;
    sites::render(query, &snapshot, pool.as_ref(), &mut sections, out)?;
    publications::render(query, &snapshot, pool.as_ref(), &mut sections, out)?;
    let more_ids = prepare_card(query, id, &mut snapshot.detail.card, out);
    for section in biomcp_types::TrialSource::Ctgov
        .sections()
        .iter()
        .copied()
        .filter(|s| !requested(*s))
    {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[query.source().source()],
            Request::GetTrial(TrialGet::single(id, Some(section), query.limit())),
            false,
        ));
    }
    out.problems
        .extend(snapshot.detail.problems.iter().cloned());
    for problem in &snapshot.processing_problems {
        if !out.problems.contains(problem) {
            out.problems.push(problem.clone());
        }
    }
    Ok(TrialCardItem {
        input,
        status: if super::partial(&snapshot) {
            crate::status::item_status(true, false, true)
        } else {
            crate::status::item_status(true, false, false)
        },
        card: Some(biomcp_types::TrialPostedCard {
            protocol: snapshot.detail.card,
            more_ids: more_ids.then_some(true),
        }),
        fetched: snapshot.fetched,
        sections: (!query.sections().is_empty()).then_some(sections),
        more: biomcp_types::TrialSource::Ctgov
            .sections()
            .iter()
            .copied()
            .filter(|s| !requested(*s))
            .collect(),
        failure: None,
    })
}
/// Trim repeated card prose on multi-trial section reads or omit secondary IDs on single-trial reads.
fn prepare_card(
    query: &TrialGet,
    id: NctId,
    card: &mut biodata::TrialProtocol,
    out: &mut Outcome,
) -> bool {
    let section_only =
        !query.sections().is_empty() && !query.sections().contains(&TrialSection::All);
    if !section_only {
        return false;
    }
    if query.input().len() > 1 {
        compact_card(card);
        return false;
    }
    let more_ids = card
        .secondary_ids
        .as_ref()
        .is_some_and(|ids| !ids.is_empty());
    if more_ids {
        card.secondary_ids = None;
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[query.source().source()],
            Request::GetTrial(TrialGet::single(id, None, query.limit())),
            false,
        ));
    }
    more_ids
}

/// Keep identity, title, acronym, status, phases, sponsor, enrollment and dates in batch
/// section cards while trimming long card prose and repeated lists.
fn compact_card(card: &mut biodata::TrialProtocol) {
    let mut summary = biodata::TrialProtocolSummary::default();
    summary.title = card.summary.title.take();
    summary.acronym = card.summary.acronym.take();
    summary.status = card.summary.status.take();
    summary.phases = std::mem::take(&mut card.summary.phases);
    summary.sponsor = card.summary.sponsor.take();
    summary.start = card.summary.start.take();
    summary.primary_completion = card.summary.primary_completion.take();
    summary.updated = card.summary.updated.take();
    let enrollment = card.enrollment.take();
    let completion = card.completion.take();
    let updated_kind = card.updated_kind.take();
    let updated_unlisted_kind = card.updated_unlisted_kind.take();
    let results_first_posted = card.results_first_posted.take();
    *card = biodata::TrialProtocol::new(card.id.clone(), summary);
    card.enrollment = enrollment;
    card.completion = completion;
    card.updated_kind = updated_kind;
    card.updated_unlisted_kind = updated_unlisted_kind;
    card.results_first_posted = results_first_posted;
}

pub(in crate::trial) fn records<T: Clone>(
    query: &TrialGet,
    rows: &[T],
    budget: usize,
    size: impl Fn(&T) -> Result<Vec<u8>, serde_json::Error>,
) -> Result<TrialRecords<T>, RequestError> {
    let mut items = Vec::new();
    let mut bytes = 0;
    for item in rows
        .iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
    {
        let size = size(item).map_err(|_| CacheError::Encoding)?.len() + 1;
        if !items.is_empty() && bytes + size > budget {
            break;
        }
        bytes += size;
        items.push(item.clone());
    }
    Ok(TrialRecords::new(
        query.offset(),
        rows.len() as u32,
        items.into(),
    ))
}
pub(super) fn section<T>(page: TrialRecords<T>, id: NctId) -> Section<TrialRecords<T>> {
    if page.total == 0 {
        Section::Empty {
            source: Source::ClinicalTrialsGov,
            record: record(id),
        }
    } else {
        Section::Data {
            source: Source::ClinicalTrialsGov,
            data: page,
        }
    }
}
fn record(id: NctId) -> Option<SourceRecord> {
    Text::new(&id.to_string())
        .ok()
        .map(|id| SourceRecord::unstated(id, None))
}
pub(in crate::trial) fn advance(
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
    end: u32,
    total: u32,
    out: &mut Outcome,
) {
    if end < total
        && let Some(pool) = pool
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::GetTrial(query.page(id, section, pool.clone(), end)),
            false,
        ));
    }
}

fn records_sections(
    query: &TrialGet,
    snapshot: &Snapshot,
    pool: Option<&Text>,
    sections: &mut TrialSections,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<(), RequestError> {
    let id = snapshot.detail.nct_id;
    let requested = |section| {
        query.sections().contains(&section) || query.sections().contains(&TrialSection::All)
    };
    if requested(TrialSection::Outcomes) {
        let items = &snapshot.detail.outcomes;
        let mut page = records(query, items, 8000, serde_json::to_vec)?;
        continue_records(&mut page, query, id, TrialSection::Outcomes, pool);
        advance(
            query,
            id,
            TrialSection::Outcomes,
            pool,
            page.offset + page.items.len() as u32,
            page.total,
            out,
        );
        sections.outcomes = Some(section(page, id));
    }
    if requested(TrialSection::Arms) {
        sections.arms = Some(super::arms::render(
            query,
            snapshot,
            pool,
            out,
            arm_projection,
        )?);
    }
    Ok(())
}

pub(in crate::trial) fn continuation(
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
    end: u32,
    total: u32,
) -> Option<TrialGet> {
    pool.filter(|_| end < total)
        .map(|p| query.page(id, section, p.clone(), end))
}
pub(in crate::trial) fn continue_records<T>(
    page: &mut TrialRecords<T>,
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
) {
    page.continuation = continuation(
        query,
        id,
        section,
        pool,
        page.offset + page.items.len() as u32,
        page.total,
    );
}
