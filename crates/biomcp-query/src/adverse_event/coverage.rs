//! A publisher update date identifies the release, not its newest receipt.
use crate::{Ctx, Outcome, status};
use biodata::PartialDate;
use biomcp_adapters::{adverse_event_sources::received, faers, maude};
use biomcp_types::{
    AdverseEventReceivedCount, AdverseEventSearch, ReplyData, Source, SourceState, SourceUpdated,
};

/// Apply the same receipt boundary to report totals and aggregate tables.
pub(super) fn disclose<'a>(
    cx: &Ctx<'a>,
    query: &AdverseEventSearch,
    deadline: biomcp_fetch::Deadline<'a>,
    out: &mut Outcome,
) {
    let (from, to) = (query.received_from(), query.received_to());
    if from.is_none() && to.is_none() {
        return;
    }
    let ReplyData::AdverseEventPage {
        body: Some(body), ..
    } = &mut out.body
    else {
        return;
    };
    let source = query.source().source();
    let Some(report) = out.sources.iter_mut().find(|report| {
        report.source == source && matches!(report.state, SourceState::Ok | SourceState::Stale)
    }) else {
        return;
    };
    let latest = match &body.source_updated {
        Some(SourceUpdated::Date(updated)) => {
            // Compare calendar dates so a leap year does not move the boundary.
            if let Some(end) = to
                && (end.year() + 1, end.month(), end.day())
                    <= (updated.year(), updated.month(), updated.day())
            {
                if source == Source::Faers && out.page.as_ref().is_some_and(|page| page.total == 0)
                {
                    report.guide(
                        "Zero matching reports in the available FAERS data. Coverage of the full requested \
                         receipt-date range is unknown.",
                    );
                }
                return;
            }
            let spec = if source == Source::Faers {
                &faers::SPEC
            } else {
                &maude::SPEC
            };
            let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
            let latest = received::latest_receipt(&leg, query, *updated);
            drop(leg.finish());
            latest
        }
        _ => Err(received::UnknownReceipt),
    };
    let (day, next) = match latest.and_then(receipt_boundary) {
        Ok(boundary) => boundary,
        Err(received::UnknownReceipt) => {
            report.guide(
                "The newest receipt date could not be read. How far the data extend into the requested range is unknown.",
            );
            let zero = match (&out.page, &body.received_counts) {
                (Some(page), _) => page.total == 0,
                (_, Some(rows)) => rows.iter().all(|row| row.count == 0),
                _ => body.reaction_counts.is_none(),
            };
            if zero {
                status::item(out, true, false, true);
            }
            return;
        }
    };
    let from = from.map(|date| date.to_string());
    let start = from.as_deref().unwrap_or(&next).max(&next);
    let interval = match to {
        Some(end) if end.to_string().as_str() < start => return,
        Some(end) => format!("{start} through {end}"),
        None => format!("{start} onward"),
    };
    let mut message = format!(
        "The newest report in this data was received on {day}. The requested dates from {interval} fall after that receipt."
    );
    if let Some(rows) = &mut body.received_counts {
        trim_periods(rows, &day, &next, &mut message);
        if rows.is_empty() {
            body.received_counts = None;
        }
    }
    report.guide(message);
    status::item(out, true, false, true);
}

fn receipt_boundary(day: PartialDate) -> Result<(String, String), received::UnknownReceipt> {
    let month = day.month().ok_or(received::UnknownReceipt)?;
    let date = day.day().ok_or(received::UnknownReceipt)?;
    let next = PartialDate::new(day.year(), Some(month), Some(date + 1))
        .or_else(|_| PartialDate::new(day.year(), Some(month + 1), Some(1)))
        .or_else(|_| PartialDate::new(day.year() + 1, Some(1), Some(1)))
        .map_err(|_| received::UnknownReceipt)?;
    Ok((day.to_string(), next.to_string()))
}

/// The ordered YYYY or YYYY-MM labels are prefixes of ISO receipt dates.
fn trim_periods(
    rows: &mut Box<[AdverseEventReceivedCount]>,
    day: &str,
    next: &str,
    message: &mut String,
) {
    let keep = rows.partition_point(|row| row.received.as_ref() <= day);
    let (available, omitted) = rows.split_at_mut(keep);
    if let Some(last) = available.last_mut()
        && next.starts_with(last.received.as_ref())
    {
        last.partial = true;
    }
    if let Some((first, rest)) = omitted.split_first() {
        message.push_str(&format!(" The table omits {}", first.received));
        if let Some(last) = rest.last() {
            message.push_str(&format!(" through {}", last.received));
        }
        message.push('.');
        let mut kept = std::mem::take(rows).into_vec();
        kept.truncate(keep);
        *rows = kept.into_boxed_slice();
    }
}
