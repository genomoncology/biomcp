//! Whole posted result rows share the existing immutable section paging.
use super::{Snapshot, advance, continue_records, records, section};
use crate::Outcome;
use biodata::{NctId, Text};
use biomcp_fetch::{CacheError, RequestError};
use biomcp_types::{
    Request, Section, Source, StepKind, TrialGet, TrialPostedOutcome, TrialRecordType,
    TrialRecords, TrialRemainingOutcome, TrialRemainingOutcomes, TrialResultRecord,
    TrialResultsPage, TrialSection, TrialSections,
};

/// Bytes for one posted-results page. One outcome measure often runs 5 KB, so the
/// old 8,000 bytes held one record a page (0995). 40,000 holds a trial's outcomes
/// together and keeps `all` under the 150,000-character MCP reply cap beside the
/// other sections' budgets (91,000 bytes, locations 60,000 of them).
const RESULTS_BUDGET: usize = 40_000;

/// Leave room for the card, source metadata and continuations on targeted reads.
const FILTERED_BUDGET: usize = 12_000;

/// Maximum remaining outcome titles listed beside a truncated results page.
pub(in crate::trial) const REMAINING_OUTCOMES_CAP: usize = 20;

/// Maximum serialized bytes for `remaining_outcomes`, further capped to a third of the page budget.
pub(in crate::trial) const REMAINING_OUTCOMES_BYTES: usize = 6_000;

fn matches_result(
    row: &TrialResultRecord,
    record_type: Option<TrialRecordType>,
    find: Option<&str>,
) -> bool {
    use TrialRecordType as T;
    use TrialResultRecord as R;
    let (kind, title, organ) = match row {
        R::Outcome(v) => (T::Outcome, v.title.as_deref(), None),
        R::ParticipantFlow(_) => (T::ParticipantFlow, None, None),
        R::FlowGroup(v) => (T::FlowGroup, v.title.as_deref(), None),
        R::FlowPeriod(v) => (T::FlowPeriod, v.title.as_deref(), None),
        R::Baseline(_) => (T::Baseline, None, None),
        R::BaselineGroup(v) => (T::BaselineGroup, v.title.as_deref(), None),
        R::BaselineMeasure(v) => (T::BaselineMeasure, v.title.as_deref(), None),
        R::AdverseEvents(_) => (T::AdverseEvents, None, None),
        R::AdverseEventGroup(v) => (T::AdverseEventGroup, v.title.as_deref(), None),
        R::SeriousEvent(v) => (
            T::SeriousEvent,
            v.term.as_deref(),
            v.organ_system.as_deref(),
        ),
        R::OtherEvent(v) => (T::OtherEvent, v.term.as_deref(), v.organ_system.as_deref()),
    };
    record_type.is_none_or(|wanted| wanted == kind)
        && find.is_none_or(|needle| {
            [title, organ]
                .into_iter()
                .flatten()
                .any(|text| text.to_lowercase().contains(needle))
        })
}

fn outcome_rank(outcome: &TrialPostedOutcome) -> u8 {
    match outcome.kind.as_deref() {
        Some(kind) if kind.eq_ignore_ascii_case("PRIMARY") => 0,
        Some(kind) if kind.eq_ignore_ascii_case("SECONDARY") => 1,
        _ => 2,
    }
}

fn row_order(row: &TrialResultRecord) -> u8 {
    match row {
        TrialResultRecord::Outcome(outcome) => outcome_rank(outcome),
        _ => 3,
    }
}

/// The posted result records a section shows: all of them for results (with primary outcomes
/// before secondary ones), or only the participant-flow or baseline records, so those answer
/// without paging past outcomes.
pub(in crate::trial) fn rows(
    query: &TrialGet,
    section: TrialSection,
    results: &[TrialResultRecord],
) -> Vec<TrialResultRecord> {
    use TrialResultRecord as R;
    let find = query.find().map(str::to_lowercase);
    let mut matched: Vec<TrialResultRecord> = results
        .iter()
        .filter(|row| match section {
            TrialSection::Flow => {
                matches!(
                    row,
                    R::ParticipantFlow(_) | R::FlowGroup(_) | R::FlowPeriod(_)
                )
            }
            TrialSection::Baseline => matches!(
                row,
                R::Baseline(_) | R::BaselineGroup(_) | R::BaselineMeasure(_)
            ),
            _ => matches_result(row, query.record_type(), find.as_deref()),
        })
        .cloned()
        .collect();
    if section == TrialSection::Results {
        matched.sort_by_key(row_order);
    }
    matched
}

/// Filtered pages and multi-trial batches each have a smaller whole-record budget.
fn budget(query: &TrialGet, part: TrialSection, batch_bytes: usize) -> usize {
    let bytes = if part == TrialSection::Results
        && (query.find().is_some() || query.record_type().is_some())
    {
        FILTERED_BUDGET
    } else {
        RESULTS_BUDGET
    };
    if query.input().len() > 1 {
        bytes.min(batch_bytes)
    } else {
        bytes
    }
}

/// Bounded list of remaining outcome titles after the current page, primary first.
pub(in crate::trial) fn remaining_outcomes(
    tail: &[TrialResultRecord],
    byte_budget: usize,
) -> Result<Option<(TrialRemainingOutcomes, usize)>, RequestError> {
    let outcomes: Vec<&TrialPostedOutcome> = tail
        .iter()
        .filter_map(|row| match row {
            TrialResultRecord::Outcome(outcome) => Some(outcome),
            _ => None,
        })
        .collect();
    if outcomes.is_empty() {
        return Ok(None);
    }
    let total = outcomes.len() as u32;
    let mut listed = Vec::new();
    let mut bytes = 64usize;
    for outcome in outcomes.iter().take(REMAINING_OUTCOMES_CAP) {
        let entry = TrialRemainingOutcome {
            kind: outcome.kind.clone(),
            title: outcome.title.clone(),
            time_frame: outcome.time_frame.clone(),
        };
        let size = serde_json::to_vec(&entry)
            .map_err(|_| CacheError::Encoding)?
            .len()
            + 1;
        if !listed.is_empty() && bytes + size > byte_budget {
            break;
        }
        bytes += size;
        listed.push(entry);
    }
    let not_listed = total.saturating_sub(listed.len() as u32);
    let summary = TrialRemainingOutcomes {
        total,
        not_listed,
        items: listed.into(),
    };
    let serialized = serde_json::to_vec(&summary)
        .map_err(|_| CacheError::Encoding)?
        .len();
    Ok(Some((summary, serialized)))
}

/// Fit whole result records and the remaining-outcomes index together inside `page_budget`.
fn results_page(
    query: &TrialGet,
    part_rows: &[TrialResultRecord],
    page_budget: usize,
) -> Result<
    (
        TrialRecords<TrialResultRecord>,
        Option<TrialRemainingOutcomes>,
    ),
    RequestError,
> {
    let mut items = Vec::new();
    let mut sizes = Vec::new();
    let mut items_bytes = 0usize;
    for item in part_rows
        .iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
    {
        let size = serde_json::to_vec(item)
            .map_err(|_| CacheError::Encoding)?
            .len()
            + 1;
        if !items.is_empty() && items_bytes + size > page_budget {
            break;
        }
        items_bytes += size;
        sizes.push(size);
        items.push(item.clone());
    }
    let rem_budget = REMAINING_OUTCOMES_BYTES.min(page_budget / 3);
    let remaining = loop {
        let end = query.offset() as usize + items.len();
        let tail = part_rows.get(end..).unwrap_or_default();
        let Some((summary, rem_bytes)) = remaining_outcomes(tail, rem_budget)? else {
            break None;
        };
        if items.len() <= 1 || items_bytes + rem_bytes <= page_budget {
            break Some(summary);
        }
        items.pop();
        if let Some(dropped) = sizes.pop() {
            items_bytes = items_bytes.saturating_sub(dropped);
        }
    };
    let page = TrialRecords::new(query.offset(), part_rows.len() as u32, items.into());
    Ok((page, remaining))
}

fn push_find_step(query: &TrialGet, id: NctId, out: &mut Outcome) {
    if query.input().len() > 1 {
        return;
    }
    let source = query.source().source();
    if let Some(placeholder) = crate::next::checked(Text::new("<TEXT>"), source, &mut out.problems)
    {
        let request = TrialGet::find_results(id, placeholder, query.record_type());
        out.next.push(crate::next::Step::run(
            StepKind::Configure,
            &[source],
            Request::GetTrial(request),
            false,
        ));
    }
}

fn results_section(
    page: TrialRecords<TrialResultRecord>,
    remaining_outcomes: Option<TrialRemainingOutcomes>,
    id: NctId,
) -> Section<TrialResultsPage> {
    if page.total == 0 {
        Section::Empty {
            source: Source::ClinicalTrialsGov,
            record: super::record(id),
        }
    } else {
        Section::Data {
            source: Source::ClinicalTrialsGov,
            data: TrialResultsPage {
                continuation: page.continuation,
                offset: page.offset,
                total: page.total,
                page: page.page,
                remaining_outcomes,
                items: page.items,
            },
        }
    }
}

pub(super) fn render(
    query: &TrialGet,
    snapshot: &Snapshot,
    pool: Option<&Text>,
    sections: &mut TrialSections,
    out: &mut Outcome,
    batch_bytes: usize,
) -> Result<(), RequestError> {
    let all = query.sections().contains(&TrialSection::All);
    // Flow and baseline are already inside results, so `all` does not repeat them.
    for (part, requested) in [
        (TrialSection::Results, all),
        (TrialSection::Flow, false),
        (TrialSection::Baseline, false),
    ] {
        if !requested && !query.sections().contains(&part) {
            continue;
        }
        let id = snapshot.detail.nct_id;
        let part_rows = rows(query, part, &snapshot.detail.results);
        let page_budget = budget(query, part, batch_bytes);
        if part == TrialSection::Results {
            let (mut page, remaining) = results_page(query, &part_rows, page_budget)?;
            let end = page.offset + page.items.len() as u32;
            continue_records(&mut page, query, id, part, pool);
            let truncated = end < page.total && (query.find().is_none() || remaining.is_some());
            let missed_filter = part_rows.is_empty()
                && (query.find().is_some() || query.record_type().is_some())
                && !snapshot.detail.results.is_empty();
            if truncated || missed_filter {
                push_find_step(query, id, out);
            }
            advance(query, id, part, pool, end, page.total, out);
            sections.results = Some(results_section(page, remaining, id));
        } else {
            let mut page = records(query, &part_rows, page_budget, serde_json::to_vec)?;
            continue_records(&mut page, query, id, part, pool);
            advance(
                query,
                id,
                part,
                pool,
                page.offset + page.items.len() as u32,
                page.total,
                out,
            );
            let page = Some(section(page, id));
            match part {
                TrialSection::Flow => sections.flow = page,
                TrialSection::Baseline => sections.baseline = page,
                _ => {}
            }
        }
    }
    Ok(())
}
