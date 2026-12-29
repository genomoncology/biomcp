//! List Drugs@FDA and DailyMed label versions newest first without opening label PDFs (1586).
use super::history::text;
use super::history_timeline::timeline;
use crate::{Ctx, Outcome, status};
use biodata::DrugId;
use biomcp_adapters::{dailymed, drugsfda as source};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugGet, DrugLabelHistory, LabelHistorySection, LabelHistorySource, LabelVersionSummary,
    PageInfo, Reason, ReplyBody, Request, Source, StepKind,
};

/// Default page size when listing label versions without opening PDFs.
const DEFAULT_LIST_LIMIT: usize = 50;
/// Maximum distinct DailyMed SPL set IDs queried for one application's version listing.
const MAX_DAILYMED_SETS: usize = 3;

struct DailyMedHistory {
    entries: Vec<LabelVersionSummary>,
    unavailable: bool,
    truncated: bool,
    reason: Option<Reason>,
}

/// Answer a label-history get without `--find` by listing versions newest first without opening
/// label PDFs.
pub(super) fn list(
    cx: &Ctx<'_>,
    query: &DrugGet,
    row: &source::Application,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let requested_sections = query.label_history().2;
    let single = match requested_sections.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let (fda_versions, coverage_gap) = timeline(cx, row, deadline, out)?;
    let has_fda_pdfs = fda_versions.iter().any(|v| v.label.is_some());
    let DailyMedHistory {
        entries: dailymed_entries,
        unavailable: dailymed_unavailable,
        truncated: dailymed_truncated,
        reason: dailymed_reason,
    } = dailymed_history(cx, row, deadline)?;
    let window = query.decision_window();
    let windowed = window.0.is_some() || window.1.is_some();
    let (mut entries, omitted, total_before_window) =
        collect_entries(fda_versions, dailymed_entries, window, windowed);
    entries.sort_by_cached_key(|entry| std::cmp::Reverse(sort_key(entry)));

    let fda_count = entries
        .iter()
        .filter(|e| e.source == LabelHistorySource::Drugsfda)
        .count();
    let total = entries.len();
    let dm_count = total - fda_count;
    let page_entries = page_entries(cx, query, entries, out);
    let returned = page_entries.len();

    record_dailymed_notices(
        out,
        dailymed_unavailable,
        dailymed_truncated,
        super::history::window_omission_notice(window, &omitted, total_before_window),
    );
    let incomplete = coverage_gap || (total == 0 && dailymed_unavailable);
    if total == 0 && dailymed_unavailable {
        status::missing(
            out,
            text("/result/history")?,
            Source::Drugsfda,
            dailymed_reason,
        );
    }
    if has_fda_pdfs {
        push_search_step(cx, query, &requested_sections, out)?;
    }

    let answer = list_answer(
        total,
        returned,
        fda_count,
        dm_count,
        &requested_sections,
        windowed,
        dailymed_unavailable,
    );
    let method = if windowed {
        "Listed Drugs@FDA label documents and DailyMed SPL history newest first within the decision window without opening label PDFs."
    } else {
        "Listed Drugs@FDA label documents and DailyMed SPL history newest first without opening label PDFs."
    };

    let body = DrugLabelHistory {
        identity: row.header(),
        section: single,
        answer: text(&answer)?,
        method: text(method)?,
        versions: total as u32,
        first: None,
        before: None,
        on_or_before: false,
        not_opened: 0,
        stopped: false,
        read: Box::default(),
        history: page_entries,
        sections: if requested_sections.len() > 1 {
            requested_sections.into_boxed_slice()
        } else {
            Box::default()
        },
    };
    status::item(out, true, false, incomplete);
    out.body = body.with_query(query.clone());
    Ok(())
}

fn collect_entries(
    fda_versions: Vec<super::history_timeline::Version>,
    dailymed_entries: Vec<LabelVersionSummary>,
    window: (Option<biodata::PartialDate>, Option<biodata::PartialDate>),
    windowed: bool,
) -> (Vec<LabelVersionSummary>, Vec<String>, usize) {
    let mut entries = Vec::with_capacity(fda_versions.len() + dailymed_entries.len());
    for version in fda_versions {
        entries.push(LabelVersionSummary {
            source: LabelHistorySource::Drugsfda,
            date: version.approved.map(Into::into),
            version: version.submission,
            change: version.change,
            document_id: version.document_id,
            url: version.label,
        });
    }
    entries.extend(dailymed_entries);
    let total = entries.len();
    let mut omitted = Vec::new();
    if windowed {
        entries.sort_by_cached_key(|entry| std::cmp::Reverse(sort_key(entry)));
        entries.retain(|entry| {
            let date = entry.date.as_ref().and_then(biodata::PublisherDate::date);
            let keep = biomcp_types::in_decision_window(date, window);
            if !keep {
                omitted.push(match date {
                    Some(date) => format!("{} ({date})", entry.version.as_str()),
                    None => format!("{} (undated)", entry.version.as_str()),
                });
            }
            keep
        });
    }
    (entries, omitted, total)
}

fn page_entries(
    cx: &Ctx<'_>,
    query: &DrugGet,
    entries: Vec<LabelVersionSummary>,
    out: &mut Outcome,
) -> Box<[LabelVersionSummary]> {
    let total = entries.len();
    let offset = query.section_offset().unwrap_or(0) as usize;
    let limit = query
        .section_limit()
        .map_or(DEFAULT_LIST_LIMIT, |n| n as usize);
    let page: Box<[LabelVersionSummary]> = entries.into_iter().skip(offset).take(limit).collect();
    let returned = page.len();
    if offset > 0 || returned < total || query.section_limit().is_some() {
        out.page = Some(PageInfo {
            offset: offset as u32,
            returned: returned as u32,
            total: total as u64,
            pool: None,
            truncated: None,
        });
        if offset + returned < total
            && let Some(request) = crate::next::checked(
                query.at_section_offset((offset + returned) as u32),
                Source::Drugsfda,
                &mut out.problems,
            )
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[Source::Drugsfda],
                Request::GetDrug(request),
                cx.fresh,
            ));
        }
    }
    page
}

fn record_dailymed_notices(
    out: &mut Outcome,
    unavailable: bool,
    truncated: bool,
    window_notice: Option<String>,
) {
    let Some(src) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Drugsfda)
    else {
        return;
    };
    if unavailable {
        src.guide("DailyMed SPL history could not be read; showing Drugs@FDA label versions only.");
    }
    if truncated {
        src.guide("DailyMed lists additional SPL history versions beyond this listing.");
    }
    if let Some(notice) = window_notice {
        src.guide(notice);
    }
}

fn push_search_step(
    cx: &Ctx<'_>,
    query: &DrugGet,
    requested_sections: &[LabelHistorySection],
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let target = if requested_sections.is_empty() {
        <&str>::from(LabelHistorySection::WarningsAndCautions).to_owned()
    } else {
        requested_sections
            .iter()
            .map(|&section| <&str>::from(section))
            .collect::<Vec<_>>()
            .join(",")
    };
    let request = query.history_search(text(&target)?, text("<TEXT>")?);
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

fn push_unique_set(set_ids: &mut Vec<DrugId>, id: &DrugId, truncated: &mut bool) -> bool {
    if set_ids.contains(id) {
        return true;
    }
    if set_ids.len() >= MAX_DAILYMED_SETS {
        *truncated = true;
        return false;
    }
    set_ids.push(id.clone());
    true
}

fn dailymed_history(
    cx: &Ctx<'_>,
    row: &source::Application,
    deadline: Deadline<'_>,
) -> Result<DailyMedHistory, RequestError> {
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let mut set_ids: Vec<DrugId> = Vec::new();
    let mut truncated = false;
    for id in row.label_ids() {
        if !push_unique_set(&mut set_ids, id, &mut truncated) {
            break;
        }
    }
    let mut unavailable = false;
    let mut reason = None;
    if set_ids.is_empty() {
        let app_id = row.header().id.clone();
        match dailymed::current(&leg, dailymed::Filter::Application(&app_id)) {
            Ok(Some(rows)) => {
                for current in rows {
                    if !push_unique_set(&mut set_ids, current.setid(), &mut truncated) {
                        break;
                    }
                }
            }
            Ok(None) => truncated = true,
            Err(error) => {
                unavailable = true;
                reason = status::reason(error);
            }
        }
    }

    let mut entries = Vec::new();
    for set_id in &set_ids {
        match dailymed::history(&leg, set_id) {
            Ok((versions, more)) => {
                truncated |= more;
                let doc_id = text(&set_id.to_string())?;
                for version in versions {
                    let number = version.spl_version();
                    let url = text(&format!(
                        "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={set_id}&version={number}"
                    ))?;
                    entries.push(LabelVersionSummary {
                        source: LabelHistorySource::Dailymed,
                        date: Some(version.published_date().into()),
                        version: text(&format!("SPL v{number}"))?,
                        change: None,
                        document_id: Some(doc_id.clone()),
                        url: Some(url),
                    });
                }
            }
            Err(error) => {
                unavailable = true;
                reason = reason.or_else(|| status::reason(error));
            }
        }
    }
    drop(leg.finish());
    Ok(DailyMedHistory {
        entries,
        unavailable,
        truncated,
        reason,
    })
}

fn list_answer(
    total: usize,
    returned: usize,
    fda_count: usize,
    dm_count: usize,
    requested_sections: &[LabelHistorySection],
    windowed: bool,
    dailymed_unavailable: bool,
) -> String {
    if total == 0 {
        return if windowed {
            "No label versions are listed in the requested decision window.".into()
        } else if dailymed_unavailable {
            "No Drugs@FDA label versions are listed for this application, and DailyMed SPL history could not be read.".into()
        } else {
            "No label versions are listed in Drugs@FDA or DailyMed for this application.".into()
        };
    }
    let breakdown = match (fda_count, dm_count) {
        (f, 0) => format!("{f} Drugs@FDA"),
        (0, d) => format!("{d} DailyMed"),
        (f, d) => format!("{f} Drugs@FDA, {d} DailyMed"),
    };
    let head = if returned == total {
        format!(
            "Listed {total} label versions newest first ({breakdown}); no label PDFs were opened."
        )
    } else {
        format!(
            "Listed {returned} of {total} label versions newest first ({breakdown}); no label PDFs were opened."
        )
    };
    let tail = if requested_sections.is_empty() {
        " Add --find TEXT (with optional --label-section) to search inside the label wording."
            .into()
    } else {
        let names = requested_sections
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!(" Add --find TEXT to search the wording of {names}.")
    };
    format!("{head}{tail}")
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct SortKey {
    date: Option<(u16, u8, u8)>,
    source_rank: u8,
    digits_len: usize,
    digits: String,
    version: String,
    document_id: Option<String>,
}

fn sort_key(entry: &LabelVersionSummary) -> SortKey {
    let date = entry
        .date
        .as_ref()
        .and_then(biodata::PublisherDate::date)
        .map(|d| (d.year(), d.month().unwrap_or(0), d.day().unwrap_or(0)));
    let source_rank = match entry.source {
        LabelHistorySource::Drugsfda => 1,
        LabelHistorySource::Dailymed => 0,
    };
    let digits: String = entry
        .version
        .as_str()
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or_default()
        .trim_start_matches('0')
        .to_owned();
    SortKey {
        date,
        source_rank,
        digits_len: digits.len(),
        digits,
        version: entry.version.as_str().to_owned(),
        document_id: entry.document_id.as_ref().map(|d| d.as_str().to_owned()),
    }
}
