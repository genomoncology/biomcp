//! How many counted FAERS reports give the typed name as the product reported (1666). FDA adds
//! its own brand and generic names to a report's drugs, so a brand's count holds reports that
//! never name the brand.
use crate::{Ctx, Outcome, count_text::grouped};
use biomcp_adapters::faers;
use biomcp_types::{
    AdverseEventDrugRole, AdverseEventSearch, AdverseEventSource, ReplyData, Source,
};

/// The second number, or that it could not be read, which is never shown as zero.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reported {
    Count(u64),
    Unread,
}

/// Ask FAERS once for the second number of an answered report search. A suspect-role search
/// counts it from the entries it checked instead.
pub(super) fn ask<'a>(
    cx: &Ctx<'a>,
    query: &AdverseEventSearch,
    deadline: biomcp_fetch::Deadline<'a>,
    out: &mut Outcome,
) {
    if query.source() != AdverseEventSource::Faers
        || query.drug_role() == AdverseEventDrugRole::Suspect
    {
        return;
    }
    let Some(total) = out.page.as_ref().map(|page| page.total) else {
        return;
    };
    if total == 0 {
        return;
    }
    let leg = cx.fetch.leg(&faers::SPEC, deadline).fresh(cx.fresh);
    let found = faers::reported(&leg, query);
    // The search itself answered, so a failure here is said in words and leaves its status.
    let _ = leg.finish();
    let first = body(out).and_then(|body| body.source_updated.clone());
    // A stored first reply can be older than this one; two datasets' numbers don't compare.
    let same_data = |updated: Option<_>| {
        first
            .as_ref()
            .zip(updated.map(biomcp_types::SourceUpdated::from))
            .is_none_or(|(first, later)| *first == later)
    };
    let count = match found {
        Ok((count, updated)) if count <= total && same_data(updated) => Reported::Count(count),
        Ok(_) | Err(_) => Reported::Unread,
    };
    say(query, total, count, out);
}

fn body(out: &Outcome) -> Option<&biomcp_types::AdverseEventPage> {
    match &out.body {
        ReplyData::AdverseEventPage { body, .. } => body.as_ref(),
        _ => None,
    }
}

/// Say both numbers when they differ, or that the second couldn't be read. openFDA matches the
/// name inside longer ones, so Diovan also counts Diovan HCT, another product.
pub(super) fn say(query: &AdverseEventSearch, total: u64, reported: Reported, out: &mut Outcome) {
    if reported == Reported::Count(total) {
        return;
    }
    let widened = body(out).is_some_and(|body| *body.source_query != *query.faers_expression());
    let several = usize::from(query.text().is_some()) + query.drug().len() > 1;
    let role = match query.drug_role() {
        AdverseEventDrugRole::Suspect => " for a suspect drug",
        AdverseEventDrugRole::Any => "",
    };
    let name = match (widened, several) {
        (true, false) => "the typed name",
        (true, true) => "a typed name",
        (false, true) => "one of these names",
        (false, false) => "this name",
    };
    let message = match reported {
        Reported::Count(count) => format!(
            "{} of {} say {name} or a longer name{role}.",
            grouped(count),
            grouped(total)
        ),
        Reported::Unread => format!("How many say {name} or a longer name{role} couldn't be read."),
    };
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Faers)
    {
        report.guide(message);
    }
}
