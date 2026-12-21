//! Run one bounded Drugs@FDA label-history query and offer a continuation when needed.
use super::history_read::{MOST_READS, Opened, Search, Stop};
use super::history_reply::reply;
use super::history_search::{Path, search};
use super::history_timeline::timeline;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugLabelHistory, LabelHistorySection, ReplyBody, Request, Source, StepKind,
};
use std::collections::BTreeMap;

/// Answer one label-history get for the application in `row`.
pub(super) fn select(
    cx: &Ctx<'_>,
    query: &DrugGet,
    row: &source::Application,
    deadline: biomcp_fetch::Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let (finds, every, requested) = query.label_history();
    if finds.is_empty() {
        return super::history_list::list(cx, query, row, deadline, out);
    }
    let targets: Vec<LabelHistorySection> = if requested.is_empty() {
        LabelHistorySection::ALL.to_vec()
    } else {
        requested
    };
    let single = match targets.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let (mut versions, coverage_gap) = timeline(cx, row, deadline, out)?;
    if targets.contains(&LabelHistorySection::BoxedWarning) {
        super::history_timeline::readable_boxed_warning(&mut versions)?;
    }
    let window = query.decision_window();
    let windowed = window.0.is_some() || window.1.is_some();
    let (omitted_earlier, omitted, total_before_window) = filter_window(&mut versions, window);
    let leg = cx.fetch.leg(&source::DOCUMENTS, deadline).fresh(cx.fresh);
    let mut found = Search {
        leg: &leg,
        versions: &versions,
        finds,
        sections: &targets,
        opened: BTreeMap::new(),
        stopped: false,
        why: None,
        pdf_busy: false,
        coverage_gap,
        limit: reads(query),
        windowed,
        omitted_earlier,
    };
    // A limit alone bounds the same search (1434).
    let path = if every || query.section_offset().is_some() || found.windowed {
        let from = query.section_offset().unwrap_or(0) as usize;
        found.in_order(from);
        Path::Every(from)
    } else {
        search(&mut found)
    };
    let (mut body, meta) = reply(&found, row, path)?;
    if found.pdf_busy {
        mark_pdf_busy(&mut body)?;
    }
    let open = coverage_gap
        || !meta.consistent
        || found.stopped
        || (body.first.is_none() && body.not_opened > 0)
        || meta.incomplete_before;
    let unread = open || found.opened.values().any(Opened::gap);
    // Labels after the first match cannot move it earlier, so a page of them would not help.
    let resume = (!found.pdf_busy && !meta.unbounded_older)
        .then(|| resume(&found, path))
        .flatten();
    let mut bounds = bounds(query.asked_section_limit(), &found, body.not_opened);
    if let Some(notice) = window_omission_notice(window, &omitted, total_before_window) {
        bounds.push(notice);
    }
    drop(found);
    merge(leg, out, bounds);
    if open && body.not_opened > 0 {
        status::missing(out, text("/result/not_opened")?, Source::Drugsfda, None);
    }
    if let Some(from) = resume.filter(|from| open && *from < versions.len()) {
        push_page_step(cx, query, from, out);
    }
    if meta.unbounded_older && single == Some(LabelHistorySection::BoxedWarning) {
        warnings_step(cx, query, out)?;
    }
    status::item(out, true, false, unread);
    out.body = body.with_query(query.clone());
    Ok(())
}

fn mark_pdf_busy(body: &mut DrugLabelHistory) -> Result<(), RequestError> {
    body.answer = text(
        "BioMCP could not finish the label history because the hosted PDF reader was busy. Retry shortly.",
    )?;
    body.method = text(&format!("{} PDF reader busy.", body.method.as_str()))?;
    body.first = None;
    body.before = None;
    body.on_or_before = false;
    Ok(())
}

fn push_page_step(cx: &Ctx<'_>, query: &DrugGet, from: usize, out: &mut Outcome) {
    let request = query.every_version_from(from as u32);
    if let Some(request) = crate::next::checked(request, Source::Drugsfda, &mut out.problems) {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::Drugsfda],
            Request::GetDrug(request),
            cx.fresh,
        ));
    }
}

fn filter_window(
    versions: &mut Vec<super::history_timeline::Version>,
    window: (Option<biodata::PartialDate>, Option<biodata::PartialDate>),
) -> (bool, Vec<String>, usize) {
    let windowed = window.0.is_some() || window.1.is_some();
    let inside = |version: &super::history_timeline::Version| {
        biomcp_types::in_decision_window(version.approved, window)
    };
    let omitted_earlier = versions.first().is_some_and(|first| !inside(first));
    let total = versions.len();
    let omitted = if windowed {
        versions
            .iter()
            .filter(|version| !inside(version))
            .map(omitted_label)
            .collect()
    } else {
        Vec::new()
    };
    versions.retain(inside);
    (omitted_earlier, omitted, total)
}

fn omitted_label(version: &super::history_timeline::Version) -> String {
    match version.approved {
        Some(date) => format!("{} ({date})", version.submission.as_str()),
        None => format!("{} (undated)", version.submission.as_str()),
    }
}

/// Name the label versions excluded by a caller-requested decision window.
pub(super) fn window_omission_notice(
    (from, to): (Option<biodata::PartialDate>, Option<biodata::PartialDate>),
    omitted: &[String],
    total: usize,
) -> Option<String> {
    if omitted.is_empty() {
        return None;
    }
    let span = match (from, to) {
        (Some(from), Some(to)) => format!("from {from} to {to}, inclusive"),
        (Some(from), None) => format!("on or after {from}"),
        (None, Some(to)) => format!("on or before {to}"),
        (None, None) => return None,
    };
    let list = if omitted.len() <= 8 {
        omitted.join(", ")
    } else {
        let head = omitted
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let tail = omitted
            .iter()
            .skip(omitted.len().saturating_sub(2))
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        format!("{head}, ..., {tail}")
    };
    Some(format!(
        "Decision window ({span}) left out {} of {total} label versions: {list}.",
        omitted.len()
    ))
}

/// When an older label's boxed warning could not be read, its warnings and precautions, which
/// expand each boxed topic in plain text, can still date the text.
fn warnings_step(cx: &Ctx<'_>, query: &DrugGet, out: &mut Outcome) -> Result<(), RequestError> {
    let request = query.history_in(text("warnings_and_precautions")?);
    if let Some(request) = crate::next::checked(request, Source::Drugsfda, &mut out.problems) {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[Source::Drugsfda],
            Request::GetDrug(request),
            cx.fresh,
        ));
    }
    Ok(())
}

/// The label PDFs this call may open: the caller's limit, never over the per-call bound.
fn reads(query: &DrugGet) -> usize {
    query
        .section_limit()
        .map_or(MOST_READS, |limit| (limit as usize).min(MOST_READS))
}

/// Say when the caller's limit was reduced and why the call stopped before its search finished,
/// so a short page is not read as the whole history (1434).
fn bounds(asked: Option<u32>, search: &Search<'_, '_>, not_opened: u32) -> Vec<String> {
    let mut said = Vec::new();
    if let Some(asked) = asked.filter(|asked| *asked as usize > MOST_READS) {
        said.push(format!(
            "--section-limit {asked} was reduced to {MOST_READS}, the most label PDFs one call opens."
        ));
    }
    let left = format!(
        "{not_opened} of {} versions not opened",
        search.versions.len()
    );
    match search.why {
        Some(Stop::Reads) => said.push(format!(
            "Stopped at this call's limit of {} label PDFs; {left}.",
            search.limit
        )),
        Some(Stop::Time) => said.push(format!(
            "Stopped at this call's time limit after {} label PDFs; {left}.",
            search.opened.len()
        )),
        // The answer already says the PDF reader was busy.
        Some(Stop::Busy) | None => {}
    }
    said
}

/// An ordered page continues after its last read. A search resumes at the oldest unopened label.
fn resume(search: &Search<'_, '_>, path: Path) -> Option<usize> {
    match path {
        Path::Every(_) => search.opened.keys().next_back().map(|at| at + 1),
        _ => (0..search.versions.len()).find(|at| search.get(*at).is_none()),
    }
}

pub(super) fn text(value: &str) -> Result<biodata::Text, RequestError> {
    biodata::Text::from_source(value)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Drugsfda, Some(200)))
}

/// Fold the document reads' report and the call's bound notices into the Drugs@FDA source row.
fn merge(leg: Leg<'_>, out: &mut Outcome, bounds: Vec<String>) {
    let report = status::source(Source::Drugsfda, leg.finish(), None);
    if let Some(row) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Drugsfda)
    {
        row.notices.extend(report.notices);
        for message in bounds {
            row.guide(message);
        }
    }
}

/// An empty label-history reply for a get that found no application.
pub(super) fn empty(query: &DrugGet) -> Outcome {
    super::empty(DrugLabelHistory::into_reply(query.clone(), None))
}
