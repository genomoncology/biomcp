//! Whole posted result rows share the existing immutable section paging.
use super::{Snapshot, advance, continue_records, records, section};
use crate::Outcome;
use biodata::Text;
use biomcp_fetch::RequestError;
use biomcp_types::{TrialGet, TrialResultRecord, TrialSection, TrialSections};
/// Bytes for one posted-results page. One outcome measure often runs 5 KB, so the
/// old 8,000 bytes held one record a page (0995). 40,000 holds a trial's outcomes
/// together and keeps `all` under the 150,000-character MCP reply cap beside the
/// other sections' budgets (91,000 bytes, locations 60,000 of them).
const RESULTS_BUDGET: usize = 40_000;

/// The posted result records a section shows: all of them for results, or only
/// the participant-flow or baseline records, so those answer without paging past outcomes.
pub(super) fn rows(section: TrialSection, results: &[TrialResultRecord]) -> Vec<TrialResultRecord> {
    use TrialResultRecord as R;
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
            _ => true,
        })
        .cloned()
        .collect()
}

/// Per-section posted-results byte cap: single-trial reads keep 40,000 bytes; multi-trial
/// batches cap each trial's posted results at the batch reply budget so one trial cannot
/// push a batch past the client truncation cap (1535).
fn budget(query: &TrialGet, batch_bytes: usize) -> usize {
    if query.input().len() > 1 {
        RESULTS_BUDGET.min(batch_bytes)
    } else {
        RESULTS_BUDGET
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
        let part_rows = rows(part, &snapshot.detail.results);
        let mut page = records(
            query,
            &part_rows,
            budget(query, batch_bytes),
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
