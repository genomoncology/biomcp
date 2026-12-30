//! Search Drugs@FDA applications by name, sponsor and submission order.
use super::super::{empty, search_names, searched, widen};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugFdaCandidate, DrugFdaPage, DrugFdaSort, DrugPage, DrugSearch, ReplyBody, Source,
    SourceStatus,
};

/// How the names were searched, for the one notice.
const SEARCHED: &str = "one query at the first step the names find";
/// The one notice for a newest-first page: the source orders every match before it pages.
fn newest(total: Option<u64>) -> String {
    let matches = total.map_or("all matching applications".to_owned(), |n| {
        format!("all {n} matching applications")
    });
    format!(
        "--sort newest: openFDA orders {matches}, not just this page, by their latest submission \
         status date, newest first, ties by application number; applications with no dated \
         submission come last. latest_submission shows that submission, which is often a \
         labeling or efficacy supplement, not the original approval; original_approval gives \
         the original approval date."
    )
}
/// What a whole read found, for its notices; empty when openFDA paged the search itself.
#[derive(Clone, Copy, Default)]
struct Whole {
    matched: Option<u64>,
    read: Option<u64>,
    gap: Option<&'static str>,
    kinds: Option<source::Kinds>,
}

/// How BioMCP ordered or windowed a whole read, which openFDA cannot do itself.
fn whole_notices(
    query: &DrugSearch,
    matched: u64,
    kept: u64,
    Whole {
        read, gap, kinds, ..
    }: Whole,
) -> Vec<String> {
    let by_date = by_date(query);
    if by_date && matched > source::WHOLE_MOST {
        return vec![format!(
            "{matched} applications have a submission dated in the approval window, more than the \
             {} BioMCP reads to find original approvals, so none are returned. Use a shorter \
             window, or add a drug name, --applicant or --application-type (nda,bla leaves out \
             generics).",
            source::WHOLE_MOST
        )];
    }
    if by_date && matched == 0 {
        return vec![
            "--approved-from/--approved-to: openFDA lists no matching application \
             with a submission dated in the window, so none was first approved in it."
                .to_owned(),
        ];
    }
    let matching = if by_date {
        "applications with a submission dated in the window"
    } else {
        "matching applications"
    };
    if matched > source::WHOLE_MOST {
        return vec![format!(
            "{matched} applications match, more than the {} BioMCP reads to order or window \
             by original approval, so none are returned. Narrow the search with a drug name or \
             a longer --applicant, or drop --sort original-approval and the approval window to \
             page them in openFDA's own order.",
            source::WHOLE_MOST
        )];
    }
    let read = match read {
        Some(read) if read < matched && gap.is_some() => {
            format!("only {read} distinct applications out of {matched} reported by openFDA")
        }
        Some(read) if read < matched => format!(
            "only {read} of the {matched} {matching}, because a later openFDA read \
             came back empty, so this reply is partial,"
        ),
        _ => format!("all {matched} {matching}"),
    };
    let mut notices = Vec::new();
    if query.sort() == Some(DrugFdaSort::OriginalApproval) {
        notices.push(format!(
            "--sort original-approval: openFDA cannot sort on one submission, so BioMCP read \
             {read} and ordered them by original_approval date, newest first, ties by \
             application number; applications without one come last."
        ));
    }
    if query.approved_from().is_some() || query.approved_to().is_some() {
        notices.push(format!(
            "--approved-from/--approved-to: BioMCP read {read} and kept the {kept} whose \
             original_approval date falls in the window, inclusive; the total counts those."
        ));
        if by_date && kept > 0 && query.sort().is_none() {
            notices.push(
                "Rows come newest original_approval first, ties by application number.".into(),
            );
        }
        if let Some(kinds) = kinds.filter(|_| kept > 0) {
            notices.push(format!(
                "Of the {kept} kept, {} are new molecular entities (NDAs FDA classes as Type 1), \
                 {} are biologics (BLAs, biosimilars included) and {} are other NDAs or ANDAs. \
                 Each id starts with its application type; original_submission gives FDA's class.",
                kinds.new_molecular,
                kinds.biologic,
                kept - kinds.new_molecular - kinds.biologic
            ));
        }
    }
    notices.extend(gap.map(str::to_owned));
    notices
}

pub(in crate::drug) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let mut out = empty(
        (DrugFdaPage {
            items: Box::default(),
            total: 0,
            source_updated: None,
        })
        .with_query(query.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let fits = |names: &[biomcp_types::SearchName]| {
        source::names_fit(names, query.applicant(), order(query))
    };
    let mut widened = match widen::begin(cx, query, &mut deadline, fits, &mut out) {
        widen::Start::Typed => None,
        widen::Start::Widened(saved) => Some(saved),
        widen::Start::Answered => return out,
    };
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    // Without a widened group the typed name, if any, is sent as typed.
    let typed = query.query().map(crate::drug::search_names::as_typed);
    let result = match (widened.as_mut(), query.query()) {
        (Some(saved), Some(_)) => widened_page(&leg, query, saved),
        _ => source::search(
            &leg,
            typed.as_ref(),
            query.applicant(),
            query.limit(),
            query.offset(),
            order(query),
        ),
    };
    let (page, error) = match result.and_then(|page| Ok((rows(query, &page)?, page))) {
        Ok(page) => (Some(page), None),
        Err(error) => (None, Some(error)),
    };
    let (mut total, mut whole) = (None, Whole::default());
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(Source::Drugsfda, leg.finish(), error));
    if let Some((items, page)) = page {
        out.include_refusals(page.refusals);
        total = Some(page.total);
        whole = Whole {
            matched: page.matched,
            read: page.read,
            gap: page.read_gap,
            kinds: page.kinds,
        };
        if page
            .read
            .zip(page.matched)
            .is_some_and(|(read, matched)| read < matched)
        {
            status::unread(&mut out, biodata::text!("/page"), Source::Drugsfda);
        }
        // Too many matches to order: the source answered, but this search has no rows.
        if page.matched.is_some_and(|n| n > source::WHOLE_MOST)
            && let Some(report) = out
                .sources
                .iter_mut()
                .find(|s| s.source == Source::Drugsfda)
        {
            report.set_status(SourceStatus::Failed(Some(biomcp_types::Reason::TooLarge)));
        }
        // Later pages keep this page's names, so the snapshot is kept only for an answer.
        let sent = widen::retain(cx, query, widened.as_ref(), deadline, true, &mut out);
        reply_page(&sent, cx.fresh, page, items, &mut out);
    }
    notices(query, total, whole, &mut out);
    if let Some(saved) = widened {
        widen::finish(query, saved, SEARCHED, &mut out);
    }
    command.finish(deadline.remaining());
    out
}

/// One page's rows; an approval window adds each row's whole original submission.
fn rows(query: &DrugSearch, page: &source::Page) -> Result<Box<[DrugFdaCandidate]>, RequestError> {
    let window = query.approved_from().is_some() || query.approved_to().is_some();
    page.records
        .iter()
        .map(|row| {
            let mut candidate = if window {
                row.approved_candidate()?
            } else {
                row.candidate()
            };
            candidate.identity.url = Some(source::application_url(&candidate.id)?);
            Ok(candidate)
        })
        .collect()
}

fn reply_page(
    sent: &DrugSearch,
    fresh: bool,
    page: source::Page,
    items: Box<[DrugFdaCandidate]>,
    out: &mut Outcome,
) {
    out.problems.extend(page.problems);
    searched(
        sent,
        fresh,
        DrugPage {
            items: page.records.iter().map(|r| r.header()).collect(),
            total: Some(page.total),
            application_type_matched: None,
            application_type_not_stated: None,
        },
        out,
    );
    out.body = (DrugFdaPage {
        items,
        total: page.total,
        source_updated: page.updated.map(Into::into),
    })
    .with_query(sent.clone());
}

/// Whether the approval window alone selects applications.
fn by_date(query: &DrugSearch) -> bool {
    query.query().is_none() && query.applicant().is_none()
}

/// The adapter's order and window for this search.
fn order(query: &DrugSearch) -> source::Order<'_> {
    let by_date = by_date(query);
    source::Order {
        // Approvals in a date range alone are a list of news, so they come newest first.
        sort: query
            .sort()
            .or(by_date.then_some(DrugFdaSort::OriginalApproval)),
        approved_from: query.approved_from(),
        approved_to: query.approved_to(),
        application_types: query.application_type(),
        by_date,
    }
}

/// State the applicant prefix searched and any requested order on the source.
fn notices(query: &DrugSearch, total: Option<u64>, whole: Whole, out: &mut Outcome) {
    let Some(report) = out.sources.first_mut() else {
        return;
    };
    let applicant = query.applicant().map(|applicant| {
        let prefix = source::applicant_prefix(applicant);
        if prefix.is_empty() {
            // openFDA refuses every character of this applicant, so it matched no sponsor (0841).
            return "--applicant held no letter or digit openFDA accepts, so it matched no sponsor."
                .into();
        }
        format!("--applicant matches sponsor names starting with {prefix:?}, ignoring letter case.")
    });
    let sort = (query.sort() == Some(DrugFdaSort::Newest)).then(|| newest(whole.matched.or(total)));
    let whole = whole
        .matched
        .map(|n| whole_notices(query, n, total.unwrap_or(0), whole));
    for message in applicant
        .into_iter()
        .chain(sort)
        .chain(whole.into_iter().flatten())
    {
        report
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: message.into(),
                retry_after_seconds: None,
            });
    }
}

/// Search the name group at its step; after a refusal, search the typed name alone and keep it.
fn widened_page(
    leg: &biomcp_fetch::Leg<'_>,
    query: &DrugSearch,
    saved: &mut widen::Saved<source::NameStep>,
) -> Result<source::Page, RequestError> {
    let page = (query.limit(), query.offset());
    let (result, step) = source::search_widened(
        leg,
        &saved.names,
        query.applicant(),
        page,
        saved.step,
        order(query),
    );
    saved.step = Some(step);
    if saved.names.len() < 2 || !search_names::rejected(result.as_ref().err()) {
        return result;
    }
    saved.reject(query);
    let (result, step) = source::search_widened(
        leg,
        &saved.names,
        query.applicant(),
        page,
        None,
        order(query),
    );
    saved.step = Some(step);
    result
}
