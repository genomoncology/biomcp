//! Cross-source aliases for an empty drug search and ChEMBL's native synonym fallback.
use super::{
    alias_lookup::{Retry, Stated, searched_group, usable, with_aliases},
    name_evidence::{Evidence, recovery},
    named_get::{hint, notice, offer_label_applications},
};
use crate::drug::{
    cber,
    resolve::{lookup_deadline, within},
};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_types::{
    DrugGet, DrugNameSelector, DrugSearch, DrugSource, Reason, Request, SourceNotice,
};

pub(crate) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let deadline = lookup_deadline(cx);
    let (mut out, hidden) = search_spelling(cx, query);
    if hidden
        || (query.offset() != 0 && !super::gate::by_drug(query.source()))
        || !zero(&out, query.source())
    {
        return out;
    }
    let Some(input) = query.query() else {
        if query.source() == DrugSource::Drugsfda && query.applicant().is_some() {
            crate::drug::crl::drugsfda_miss_pivot(cx, None, query.applicant(), &mut out);
        }
        return out;
    };
    if !can_retry(cx, query, input, &mut out) {
        return out;
    }
    let group = searched_group(&out, query.source());
    let retry = Retry::for_search(query.source(), group);
    let mut empty_scope = None;
    let mut unanswered = Vec::new();
    let (found, stated, mut evidence) = with_aliases(
        &within(cx, deadline.remaining()),
        input,
        query.source(),
        retry,
        |stated, name, _| {
            if query.explicit_name_selector() {
                return None;
            }
            if query.source() == DrugSource::OpenfdaLabel
                && *empty_scope.get_or_insert_with(|| {
                    crate::drug::openfda_label::empty_scope(
                        &within(cx, deadline.remaining()),
                        query,
                    )
                })
            {
                return None;
            }
            let mut found = search_alias(
                &within(cx, deadline.remaining()),
                query,
                name,
                retry,
                &mut unanswered,
            )?;
            if let Some(stated) = stated {
                recovered(&mut found, query.source(), input, stated, name, group);
            }
            Some(found)
        },
    );
    if let Some(mut found) = found {
        evidence.append(&mut found, query.source());
        if evidence.lookup_failed() {
            status::search(&mut found);
            recovery(&mut found, Request::SearchDrug(query.clone()));
        }
        carry_unfinished(&out, &mut found, query.source());
        return found;
    }
    let unfinished = retries_unfinished(&mut evidence, query.source(), &unanswered);
    evidence.append(&mut out, query.source());
    finish_absent(cx.fresh, query, input, stated.as_ref(), &evidence, &mut out);
    if unfinished {
        retries_notice(&mut out, query.source(), input, &unanswered);
    }
    if query.source() == DrugSource::Drugsfda && zero(&out, DrugSource::Drugsfda) {
        crate::drug::crl::drugsfda_miss_pivot(cx, Some(input), query.applicant(), &mut out);
    }
    out
}

fn search_alias(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    name: &Text,
    retry: Retry<'_>,
    unanswered: &mut Vec<Text>,
) -> Option<Outcome> {
    let retry = match retry {
        Retry::Exact(_) => query.with_exact_name(name.clone()),
        Retry::Plain | Retry::Preferred | Retry::Interaction => query.with_name(name.clone()),
    };

    let found = if query.source() == DrugSource::Chembl {
        super::super::search(cx, &retry)
    } else {
        search_spelling(cx, &retry).0
    };
    // A retry the selected source did not answer leaves the typed search's own answer
    // standing; it is named in a notice, never returned in its place (1450).
    if !usable(&found, query.source()) {
        unanswered.push(name.clone());
        return None;
    }
    if zero(&found, query.source()) {
        return None;
    }
    Some(found)
}

/// Finding the drug by one name does not finish a name lookup that was skipped or ran out of
/// time: other names may match more, so the recovered reply stays partial at the same notice.
fn carry_unfinished(typed: &Outcome, found: &mut Outcome, source: DrugSource) {
    if typed.incomplete.is_empty() {
        return;
    }
    let source = source.source();
    let at = found.sources.iter().enumerate().find_map(|(index, row)| {
        let notice = row
            .notices
            .iter()
            .position(|notice| matches!(notice, SourceNotice::DrugNameSearch { .. }))?;
        (row.source == source).then_some((index, notice))
    });
    match at {
        Some((index, notice)) => {
            crate::drug::search_names::unfinished(found, source, index, notice);
        }
        None => status::item(found, true, false, true),
    }
}

// Coverage guidance does not substitute a different name into the search.
fn can_retry(cx: &Ctx<'_>, query: &DrugSearch, input: &Text, out: &mut Outcome) -> bool {
    if cber::search_miss(cx, query, input, out) {
        return false;
    }
    if query.exact_term() || query.source() == DrugSource::FdaCrl {
        if query.source() == DrugSource::Drugsfda {
            crate::drug::crl::drugsfda_miss_pivot(cx, Some(input), query.applicant(), out);
        }
        return false;
    }
    true
}

fn recovered(
    found: &mut Outcome,
    source: DrugSource,
    input: &Text,
    stated: &Stated,
    name: &Text,
    group: Option<&SourceNotice>,
) {
    if let Some(notice) = group
        && let Some(row) = found
            .sources
            .iter_mut()
            .find(|row| row.source == source.source())
    {
        row.notices.push(notice.clone());
    }
    notice(
        found,
        source,
        format!(
            "The search for {:?} returned no rows. {}; \
         tried the selected source with that name. \
         Returned rows and totals belong to the selected source.",
            input.as_str(),
            stated.supplies(name)
        ),
    );
}

fn finish_absent(
    fresh: bool,
    query: &DrugSearch,
    input: &Text,
    stated: Option<&super::alias_lookup::Stated>,
    evidence: &Evidence,
    out: &mut Outcome,
) {
    if evidence.lookup_failed() {
        status::search(out);
        recovery(out, Request::SearchDrug(query.clone()));
    } else if let Some(stated) = stated {
        if query.source() == DrugSource::Drugsfda {
            offer_label_applications(
                out,
                input,
                &evidence.label_applications,
                |id| DrugGet::new(id.clone(), DrugSource::Drugsfda),
                fresh,
            );
        }
        hint(out, stated, input, query.source(), fresh);
    }
}

/// Whether the selected source left a retry under another source's name unanswered, as when
/// the command's time ran out first. Its rows leave the evidence: the selected source answered
/// the typed name, so its row keeps that answer rather than the retry's failure. Drugs@FDA
/// answered Pepaxto with no application, and a retry under Melflufen that started with no time
/// left made the whole search read as Drugs@FDA failing at 20 seconds (1450).
fn retries_unfinished(evidence: &mut Evidence, selected: DrugSource, unanswered: &[Text]) -> bool {
    // The retry notice names these ingredients. An unanswered request cannot
    // support a notice saying no record was found.
    if !unanswered.is_empty()
        && let Some(name) = &mut evidence.name
    {
        name.failed = true;
    }
    let before = evidence.sources.len();
    evidence.sources.retain(|row| {
        row.source != selected.source() || row.reason != Some(Reason::DeadlineExceeded)
    });
    before != evidence.sources.len() || !unanswered.is_empty()
}

/// Say on the selected source's row that the retries under other names did not finish, and mark
/// the search partial there.
fn retries_notice(out: &mut Outcome, selected: DrugSource, input: &Text, unanswered: &[Text]) {
    let source = selected.source();
    let Some((index, row)) = out
        .sources
        .iter_mut()
        .enumerate()
        .find(|(_, row)| row.source == source)
    else {
        return;
    };
    let tried: Vec<&str> = unanswered.iter().map(Text::as_str).collect();
    let tried = if tried.is_empty() {
        String::new()
    } else {
        format!(" {source} did not answer for {}.", tried.join(", "))
    };
    let notice = row.notices.len();
    row.guide(format!(
        "The search for {:?} returned no rows, and searching the names other sources state for \
         it did not finish.{tried} Records filed under those names may be missing; repeat the \
         search to try again.",
        input.as_str()
    ));
    crate::drug::search_names::unfinished(out, source, index, notice);
}

fn zero(out: &Outcome, source: DrugSource) -> bool {
    usable(out, source)
        && !out.dropped
        && out
            .page
            .as_ref()
            .is_some_and(|page| page.total == 0 && page.returned == 0)
}

fn search_spelling(cx: &Ctx<'_>, query: &DrugSearch) -> (Outcome, bool) {
    if query.source() == DrugSource::WhoEml {
        return super::super::who_eml::search(cx, query);
    }
    let deadline = lookup_deadline(cx);
    let mut out = super::super::search(cx, query);
    if query.source() != DrugSource::Chembl
        || query.explicit_name_selector()
        || query.offset() != 0
        || !zero(&out, query.source())
    {
        return (out, false);
    }
    let Some(synonym) = crate::next::checked(
        query.with_name_selector(DrugNameSelector::Synonym),
        query.source().source(),
        &mut out.problems,
    ) else {
        return (out, false);
    };
    let mut found = super::super::search(&within(cx, deadline.remaining()), &synonym);
    notice(
        &mut found,
        query.source(),
        format!(
            "The preferred-name search for {:?} returned no rows; tried the native exact synonym filter.",
            query.query().map_or("", Text::as_str)
        ),
    );
    (found, false)
}
