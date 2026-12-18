//! Whole posted result rows share the existing immutable section paging.
use super::{Snapshot, advance, continue_records, records, section};
use crate::Outcome;
use biodata::Text;
use biomcp_fetch::RequestError;
use biomcp_types::{TrialGet, TrialRecordType, TrialResultRecord, TrialSection, TrialSections};
/// Bytes for one posted-results page. One outcome measure often runs 5 KB, so the
/// old 8,000 bytes held one record a page (0995). 40,000 holds a trial's outcomes
/// together and keeps `all` under the 150,000-character MCP reply cap beside the
/// other sections' budgets (91,000 bytes, locations 60,000 of them).
const RESULTS_BUDGET: usize = 40_000;

/// Leave room for the card, source metadata and continuations on targeted reads.
const FILTERED_BUDGET: usize = 12_000;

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

/// The posted result records a section shows: all of them for results, or only
/// the participant-flow or baseline records, so those answer without paging past outcomes.
fn rows(
    query: &TrialGet,
    section: TrialSection,
    results: &[TrialResultRecord],
) -> Vec<TrialResultRecord> {
    use TrialResultRecord as R;
    let find = query.find().map(str::to_lowercase);
    results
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
        .collect()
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
        let mut page = records(
            query,
            &part_rows,
            budget(query, part, batch_bytes),
            serde_json::to_vec,
        )?;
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
            _ => sections.results = page,
        }
    }
    Ok(())
}
