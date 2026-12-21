//! Keep a FAERS candidate-cap refusal distinct from an empty report search.
use crate::{Outcome, next, status};
use biomcp_adapters::faers::{CandidateCap, ReceiptWindow};
use biomcp_types::{
    AdverseEventPage, AdverseEventSearch, Reason, ReplyBody, Request, Source, SourceOutcome,
    StepKind,
};

pub(super) fn capped(
    query: &AdverseEventSearch,
    mut report: SourceOutcome,
    cap: CandidateCap,
) -> Outcome {
    let mut out = status::empty(AdverseEventPage::into_reply(
        query.with_reported_drug_role(),
        None,
    ));
    report.count = Some(cap.total);
    report.guide(cap.guidance());
    match cap.window {
        Ok(Some(window)) => {
            if let Some(narrow) = next::checked(
                query.on_receipt_window(window.from, window.to),
                Source::Faers,
                &mut out.problems,
            ) {
                report.guide(fits(&window));
                out.next.push(next::Step::run(
                    StepKind::Configure,
                    &[Source::Faers],
                    Request::SearchAdverseEvent(narrow),
                    false,
                ));
            }
        }
        Ok(None) => {
            report.guide("No receipt-date window in this search was verified within the cap.")
        }
        Err(_) => report.guide("FAERS receipt-date counts were unavailable for a narrower search."),
    }
    out.sources.push(report);
    out.dropped = true;
    status::missing(
        &mut out,
        biodata::text!("/sources/0"),
        Source::Faers,
        Some(Reason::OutOfScope),
    );
    status::search(&mut out);
    out
}

// Name the window and its candidate count, so the caller sees the next search can check them all.
fn fits(window: &ReceiptWindow) -> String {
    let dates = if window.from == window.to {
        format!("the receipt day {}", window.from)
    } else {
        format!("receipt dates {} to {}", window.from, window.to)
    };
    format!(
        "The newest window that fits the candidate cap is {dates}, with {} candidate reports.",
        window.count
    )
}
