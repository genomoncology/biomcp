//! Confirm the name and role on a single drug entry before counting a report.
use super::{pages::Candidates, raw};
use crate::adverse_event_sources::received;
use biodata::PartialDate;
use biomcp_fetch::{BadReply, Leg, Received, RequestError};
use biomcp_types::{AdverseEventSearch, FAERS_SUSPECT_CODE, openfda_words};

pub(super) const CANDIDATE_LIMIT: u32 = biomcp_types::SEARCH_PAGE_MAX;

/// The publisher matched more reports than can be checked for the suspect role.
#[derive(Debug)]
pub struct CandidateCap {
    /// Publisher candidate total before checking the role on each drug entry.
    pub total: u64,
    /// The newest receipt-date window whose whole candidate set fits, if one could be verified.
    pub window: Result<Option<ReceiptWindow>, RequestError>,
}

/// Consecutive receipt dates, newest first from the search's latest report, whose candidates
/// all fit the role check.
#[derive(Clone, Copy, Debug)]
pub struct ReceiptWindow {
    /// First receipt day of the window.
    pub from: PartialDate,
    /// Last receipt day of the window.
    pub to: PartialDate,
    /// Publisher candidates received in the window, before the role check.
    pub count: u64,
}

impl CandidateCap {
    /// Explain why the candidate count cannot answer the requested search.
    pub fn guidance(&self) -> String {
        format!(
            "FAERS returned {} candidates. This suspect-role search is too broad because \
             BioMCP can check at most {CANDIDATE_LIMIT} candidate reports.",
            self.total
        )
    }
}

/// The checked page, the positions no reply could hold, and how many matches give a typed name
/// as the suspect product reported.
type Checked = (Received<raw::Response>, Vec<u32>, Option<u64>);

/// The candidate reports whose searched drug is a suspect, or the refusal when more candidates match than the check can read.
pub(super) fn filter(
    leg: &Leg<'_>,
    (query, typed): (&AdverseEventSearch, &AdverseEventSearch),
    selector: &str,
    candidates: Candidates,
) -> Result<Checked, CandidateCap> {
    let (Received { value, meta: reply }, unread) = match candidates {
        Candidates::Counted { total, days } => return Err(capped(query, total, || Ok(days))),
        Candidates::Read { received, unread } => (received, unread),
    };
    let (mut meta, results) = match value {
        raw::Response::Page { meta, results } => (meta, results),
        raw::Response::Absent { error } => {
            let value = raw::Response::Absent { error };
            return Ok((Received { value, meta: reply }, unread, None));
        }
    };
    if meta.results.total > u64::from(CANDIDATE_LIMIT) {
        return Err(capped(query, meta.results.total, || {
            match complete_days(&results) {
                Ok(days) if !days.is_empty() => Ok(days),
                _ => received::faers_day_counts(leg, selector),
            }
        }));
    }
    let (matches, reported) = matching(query, typed, results);
    meta.results.total = matches.len() as u64;
    let results = matches
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect();
    let value = raw::Response::Page { meta, results };
    Ok((Received { value, meta: reply }, unread, Some(reported)))
}

/// Refuse a search over the cap, with the newest receipt window that fits unless the search is
/// already bounded to one receipt day.
fn capped(
    query: &AdverseEventSearch,
    total: u64,
    days: impl FnOnce() -> Result<Vec<(PartialDate, u64)>, RequestError>,
) -> CandidateCap {
    let window = if query.received_from().is_some() && query.received_from() == query.received_to()
    {
        Ok(None)
    } else {
        days().map(|days| newest_window(days, u64::from(CANDIDATE_LIMIT)))
    };
    CandidateCap { total, window }
}

// The candidates are sorted newest first, and the page holds fewer rows than the total, so the
// oldest day on the page may be cut short. Every newer day's whole candidate set is here.
fn complete_days(results: &[raw::Candidate]) -> Result<Vec<(PartialDate, u64)>, BadReply> {
    let mut days: Vec<(PartialDate, u64)> = Vec::new();
    for row in results {
        let Some(date) = row.header.receivedate.as_ref().and_then(|date| date.as_ref()) else {
            return Err(BadReply);
        };
        let day = received::day_of(date)?;
        match days.last_mut() {
            Some((last, count)) if *last == day => *count += 1,
            _ => days.push((day, 1)),
        }
    }
    days.pop();
    Ok(days)
}

/// The newest run of receipt days, from newest to oldest, whose candidate total fits the limit.
/// Days that alone exceed the limit are skipped until the run starts.
fn newest_window(mut days: Vec<(PartialDate, u64)>, limit: u64) -> Option<ReceiptWindow> {
    days.sort_by_key(|(day, _)| std::cmp::Reverse(day.to_string()));
    let mut window: Option<ReceiptWindow> = None;
    for (day, count) in days {
        match &mut window {
            None if (1..=limit).contains(&count) => {
                window = Some(ReceiptWindow {
                    from: day,
                    to: day,
                    count,
                });
            }
            None => {}
            Some(open) if open.count.saturating_add(count) <= limit => {
                open.from = day;
                open.count += count;
            }
            Some(_) => break,
        }
    }
    window
}

fn matching(
    query: &AdverseEventSearch,
    typed: &AdverseEventSearch,
    reports: Vec<raw::Candidate>,
) -> (Vec<raw::Header>, u64) {
    let names = |query: &AdverseEventSearch| -> Vec<String> {
        query
            .text()
            .into_iter()
            .chain(query.drug())
            .map(|name| openfda_words(name.as_str()).into_owned())
            .collect()
    };
    let searched = names(query);
    let typed: Vec<_> = names(typed).iter().map(|name| words(name)).collect();
    let mut reported = 0;
    let matches = reports
        .into_iter()
        .filter_map(|report| {
            let suspects = || {
                report
                    .patient
                    .drug
                    .iter()
                    .filter(|drug| drug.drugcharacterization.as_deref() == Some(FAERS_SUSPECT_CODE))
            };
            if !suspects().any(|drug| searched.iter().any(|name| has_name(drug, name))) {
                return None;
            }
            reported +=
                u64::from(suspects().any(|drug| typed.iter().any(|name| reports_name(drug, name))));
            Some(report.header)
        })
        .collect();
    (matches, reported)
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Whether the product as reported holds the name's words together, as openFDA's phrase match does.
fn reports_name(drug: &raw::Drug, name: &[String]) -> bool {
    !name.is_empty()
        && drug
            .medicinalproduct
            .as_deref()
            .is_some_and(|product| words(product).windows(name.len()).any(|part| part == name))
}

fn has_name(drug: &raw::Drug, name: &str) -> bool {
    drug.medicinalproduct
        .as_deref()
        .into_iter()
        .chain(drug.openfda.iter().flat_map(|names| {
            names
                .generic_name
                .iter()
                .chain(&names.brand_name)
                .flatten()
                .map(AsRef::as_ref)
        }))
        .any(|value| value.trim().eq_ignore_ascii_case(name))
}
