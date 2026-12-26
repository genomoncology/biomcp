//! A site count answers in place of trial rows, from the same registry selectors.
use crate::Outcome;
use biomcp_adapters::ctgov::SiteCounts;
use biomcp_types::{ReplyData, SourceOutcome};

const ATTRIBUTION: &str = "ClinicalTrials.gov; facility names counted exactly as registered, \
    never merged; no eligibility assessment";

/// Only the projection differs. Search notices and completeness belong to both views.
pub(super) fn apply(found: SiteCounts, source: &mut SourceOutcome, outcome: &mut Outcome) {
    let SiteCounts { counts, unread } = found;
    if unread.is_some() {
        source.guide(format!(
            "ClinicalTrials.gov did not return every page of this search. The site counts cover {} \
             of {} matched trials.",
            counts.trials_read, counts.trials_matched
        ));
    }
    source.count = Some(counts.trials_matched);
    source.retrieved_count = Some(u32::try_from(counts.trials_read).unwrap_or(u32::MAX));
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.site_counts = Some(counts);
        body.attribution = ATTRIBUTION.into();
    }
}
