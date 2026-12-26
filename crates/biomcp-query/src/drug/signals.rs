//! FDA potential safety signals by quarter, product, signal or follow-up text.
use super::fda_list;
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::fda_signals;
use biomcp_fetch::RequestError;
use biomcp_types::{DrugSafetySignalPage, DrugSearch, ReplyBody, Source, StepKind};

const SOURCE: Source = Source::FdaSafetySignals;

pub(crate) fn search(cx: &Ctx<'_>, q: &DrugSearch) -> Outcome {
    let mut out = status::empty(DrugSafetySignalPage::into_reply(q.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&fda_signals::SPEC, deadline).fresh(cx.fresh);
    let result = fda_signals::read(&leg, q.query().map(biodata::Text::as_str));
    let mut report = leg.finish();
    let mut unpublished = None;
    let mut needs_sync = false;
    let mut has_unread = false;
    let mut archive_unchecked = None;
    let error = match result {
        Ok(found) => {
            out.include_refusals(found.refusals);
            out.problems.extend(found.problems);
            let needle = q
                .query()
                .filter(|_| !found.quarter_only)
                .map(|text| text.as_str().to_lowercase());
            let matching = found
                .items
                .into_iter()
                .filter(|row| matches(needle.as_deref(), row));
            let items = fda_list::page(cx, q, matching, &mut out);
            has_unread = !found.unread.is_empty();
            needs_sync = has_unread || found.index_error.is_some();
            out.dropped |= needs_sync || found.unmapped_quarters != 0;
            unpublished = found.unpublished.filter(|_| found.unmapped_quarters == 0);
            archive_unchecked = found.archive_unchecked;
            if unpublished.is_some() {
                report.stale = false;
                report.failures.clear();
            } else {
                report.stale |= needs_sync
                    || found.index_error.is_some()
                    || found.quarter_only && found.seed_date.is_some();
                if let Some(RequestError::Source(error)) = found.index_error {
                    report.failures.push(error);
                }
            }
            out.body = DrugSafetySignalPage {
                total: out.page.as_ref().map_or(0, |page| page.total),
                seed_date: found.seed_date,
                unread_quarters: found.unread.len() as u32 + found.unmapped_quarters,
                unread_quarter_ids: found
                    .unread
                    .into_iter()
                    .map(String::into_boxed_str)
                    .collect(),
                report: fda_signals::report(),
                items,
            }
            .with_query(q.clone());
            None
        }
        Err(error) => Some(error),
    };
    fda_list::source(SOURCE, &mut out, report, error);
    guide(
        &mut out,
        unpublished,
        archive_unchecked,
        needs_sync,
        has_unread,
    );
    command.finish(deadline.remaining());
    out
}

fn guide(
    out: &mut Outcome,
    unpublished: Option<String>,
    archive_unchecked: Option<String>,
    needs_sync: bool,
    has_unread: bool,
) {
    let Some(source) = out.sources.last_mut() else {
        return;
    };
    if let Some(quarter) = unpublished {
        source.guide(format!(
            "FDA has not yet published a safety-signal report for {quarter}."
        ));
    } else if needs_sync && let Some(bundle) = Bundle::named(fda_signals::NAME) {
        if let Some(quarter) = archive_unchecked {
            source.guide(format!(
                "FDA's live archive was not checked for {quarter}. Run biomcp sync fda-safety-signals from the command line to refresh the archive."
            ));
        } else if has_unread {
            source.guide("Run biomcp sync fda-safety-signals from the command line to read the listed unread quarters.");
        } else {
            source.guide(
                "FDA's live safety-signal index was not checked; results use the bundled copy.",
            );
        }
        out.next.insert(
            0,
            crate::next::Step::new(StepKind::Sync, &[SOURCE], Action::Sync { bundle }),
        );
    }
}

fn matches(needle: Option<&str>, row: &biomcp_types::DrugSafetySignal) -> bool {
    fda_list::matches(
        needle,
        &[
            row.product.as_str(),
            row.signal.as_str(),
            &row.additional_information,
        ],
    )
}
