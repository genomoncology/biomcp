//! Name why a FAERS report reply was too large to read, and what can still be asked (1475),
//! and which suspect-role candidates were too large to check (1479).
use crate::{Outcome, next, status};
use biomcp_fetch::RequestError;
use biomcp_types::{AdverseEventDrugRole, AdverseEventSearch, Reason, Request, Source, StepKind};

/// openFDA sends each report whole, with every drug entry it lists. Some reports list hundreds,
/// so even the newest day of a widely used drug can exceed BioMCP's reply size limit.
const WHOLE: &str = "FAERS's reply exceeded BioMCP's reply size limit: openFDA sends each report \
                     whole, with every drug it lists.";

/// Only FAERS reports carry every drug entry, so only a FAERS reply gets this explanation.
pub(super) fn explain(query: &AdverseEventSearch, error: Option<RequestError>, out: &mut Outcome) {
    if query.source().source() != Source::Faers
        || error.and_then(status::reason) != Some(Reason::TooLarge)
    {
        return;
    }
    let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Faers)
    else {
        return;
    };
    if query.drug_role() != AdverseEventDrugRole::Suspect {
        // Halving needs no guess at report sizes; a page of one report cannot shrink further.
        let fewer = query.limit() / 2;
        if fewer == 0 {
            report.guide(format!(
                "{WHOLE} This page holds one report, and that report alone is over the limit."
            ));
            return;
        }
        report.guide(format!("{WHOLE} Ask for fewer reports with --limit."));
        if let Some(smaller) =
            next::checked(query.with_limit(fewer), Source::Faers, &mut out.problems)
        {
            out.next.push(next::Step::run(
                StepKind::Configure,
                &[Source::Faers],
                Request::SearchAdverseEvent(smaller),
                false,
            ));
        }
        return;
    }
    // The suspect-role read halves its pages down to single reports (1479), so it fails only
    // when no candidate fits even alone.
    report.guide(format!(
        "{WHOLE} BioMCP read the suspect-role candidates in smaller pages, but every candidate \
         report is over the limit by itself, so the role check could not run."
    ));
}

/// Name the suspect-role candidates whose report alone is over the limit. The rest of the
/// search stands, marked partial, because these reports' role was not checked (1479).
pub(super) fn unread(unread: &[u32], out: &mut Outcome) {
    let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Faers)
    else {
        return;
    };
    let positions: Vec<String> = unread.iter().map(|at| (at + 1).to_string()).collect();
    let named = match positions.as_slice() {
        [] => return,
        [one] => format!(
            "the candidate report at position {one}, counted newest first, is over the limit by \
             itself, so its suspect role was not checked and these results may miss it."
        ),
        several => format!(
            "the candidate reports at positions {}, counted newest first, are each over the \
             limit by themselves, so their suspect role was not checked and these results may \
             miss them.",
            several.join(", ")
        ),
    };
    report.guide(format!(
        "{WHOLE} BioMCP read the candidates in smaller pages, but {named}"
    ));
    out.dropped = true;
    status::missing(
        out,
        biodata::text!("/result/items"),
        Source::Faers,
        Some(Reason::TooLarge),
    );
}
