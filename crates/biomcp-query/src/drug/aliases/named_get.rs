//! Retry a drug get or DDInter partner lookup using source-stated names.
use super::{
    alias_lookup::{Retry, Stated, usable, with_aliases},
    label_fallback,
    name_evidence::{Evidence, recovery},
};
use crate::drug::resolve::{lookup_deadline, within};
use crate::drug::{fork, resolve, selected_parts};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_types::{
    DrugCard, DrugGet, DrugSearch, DrugSource, ReplyBody, ReplyData, Request, SourceNotice, Status,
    StepKind,
};

pub(in crate::drug) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    let mut out = get_parts(cx, std::slice::from_ref(query));
    out.pop().unwrap_or_else(|| {
        status::empty(ReplyData::Usage(biomcp_types::UsageError::argument(
            "input".into(),
        )))
    })
}

/// Get every part of one drug name, resolving the name once; a name that resolves to no
/// record answers with one outcome for all parts.
pub(in crate::drug) fn get_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    let names = queries
        .iter()
        .map(DrugGet::name_candidate)
        .collect::<Option<Vec<_>>>();
    let outcomes = match names.filter(|names| !names.is_empty()) {
        Some(names) => get_key_or_name(cx, queries, &names),
        None => get_named_parts(cx, queries),
    };
    let outcomes = never_usage(cx, queries, outcomes, cx.fresh);
    // A code or synonym MyChem's free-text search does not reach may be stated in a record's
    // synonym fields (1428).
    let outcomes = synonym_of(cx, queries, &outcomes).unwrap_or(outcomes);
    // A code that opens nothing may be one MyChem states only hyphenated (1420 review).
    resolve::coded(cx, queries, &outcomes).unwrap_or(outcomes)
}

/// The record a name opens when MyChem states it only in synonym fields its free-text search
/// does not reach, such as the code JNJ-54767414 on daratumumab's Guide to Pharmacology entry
/// or T-DXd on trastuzumab deruxtecan's DrugBank entry (1428). The scoped phrase read the
/// search resolver makes finds those records; when every record it states names one drug, that
/// drug's own name opens the record its get would, so every name of the drug opens one record.
/// A name stated by records of several drugs, a read past one page, or none opens nothing here.
fn synonym_of(cx: &Ctx<'_>, queries: &[DrugGet], found: &[Outcome]) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    if query.source() != DrugSource::Mychem
        || !found.iter().all(|out| out.status() == Status::Absent)
    {
        return None;
    }
    let typed = query.input();
    let read = crate::drug::resolver::phrase_read(cx, typed);
    let page = read.result.ok()?;
    if page.refusals == biomcp_adapters::Refusal::Refused
        || u64::from(page.value.received) != page.value.total
    {
        return None;
    }
    let mut own: Option<String> = None;
    for record in &page.value.records {
        let name = record.preferred().first()?;
        match &own {
            Some(known) if !biomcp_types::DrugNameMatch::same_identity(known, name) => {
                return None;
            }
            Some(_) => {}
            None => own = Some(name.clone()),
        }
    }
    let own = Text::new(own?.as_str()).ok()?;
    if biomcp_types::DrugNameMatch::same_identity(own.as_str(), typed.as_str()) {
        return None;
    }
    let renamed = queries
        .iter()
        .map(|q| q.with_name(own.clone()).ok())
        .collect::<Option<Vec<DrugGet>>>()?;
    // The full get drug path, so the own name opens what typing it opens.
    let opened = crate::drug::get_parts(cx, &renamed);
    if !opened
        .iter()
        .all(|out| matches!(out.status(), Status::Complete | Status::Partial))
    {
        return None;
    }
    let reason = format!(
        "MyChem states {typed} only as a synonym of {own}, in fields its name search does not \
         reach; this is the record `get drug {own}` opens."
    );
    Some(
        opened
            .into_iter()
            .map(|mut out| {
                if let Some(resolution) = resolve::header_name_resolution(&mut out) {
                    resolution.input = typed.clone();
                    resolution.reason = Some(match resolution.reason.take() {
                        Some(earlier) => format!("{reason} {earlier}").into(),
                        None => reason.clone().into(),
                    });
                }
                out
            })
            .collect(),
    )
}

/// A plain drug name, code or class word never answers with a usage error (1426): BioMCP
/// proxies its sources and decides nothing, so a name none of them resolves is absent. The
/// resolver's no-candidate reply is a usage reply only inside the drug module, where the
/// other-names retry reads it; here it becomes the card the caller asked for, keeping every
/// source asked, saying so on the selected source, and offering that source's search, whose
/// rows are the name's candidates.
fn never_usage(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    outcomes: Vec<Outcome>,
    fresh: bool,
) -> Vec<Outcome> {
    outcomes
        .into_iter()
        .enumerate()
        .map(
            |(index, out)| match queries.get(index).or(queries.first()) {
                Some(query) if matches!(out.body, ReplyData::Usage(_)) => {
                    absent(cx, query, &out, fresh)
                }
                _ => out,
            },
        )
        .collect()
}

fn absent(cx: &Ctx<'_>, query: &DrugGet, unresolved: &Outcome, fresh: bool) -> Outcome {
    let mut out = fork(unresolved, DrugCard::into_reply(query.clone(), None));
    let selected = query.source();
    let asked: Vec<String> = out
        .sources
        .iter()
        .map(|row| row.source.text().to_string())
        .collect();
    if !out
        .sources
        .iter()
        .any(|row| row.source == selected.source())
    {
        out.sources.push(biomcp_adapters::registry::outcome(
            selected.source(),
            biomcp_types::SourceStatus::Ok,
        ));
    }
    notice(
        &mut out,
        selected,
        format!(
            "No {selected} record is named {:?}, and no source asked ({}) states a name for it \
             that {selected} holds. Search {selected} to see records whose names contain it.",
            query.input().as_str(),
            asked.join(", ")
        ),
    );
    if let Some(search) = crate::next::checked(
        DrugSearch::named(query.input().clone(), selected, 10),
        selected.source(),
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[selected.source()],
            Request::SearchDrug(search),
            fresh,
        ));
    }
    status::item(&mut out, false, false, false);
    if selected == DrugSource::Drugsfda {
        crate::drug::crl::drugsfda_miss_pivot(cx, Some(query.input()), None, &mut out);
    }
    out
}

fn get_key_or_name(cx: &Ctx<'_>, keys: &[DrugGet], names: &[DrugGet]) -> Vec<Outcome> {
    let deadline = lookup_deadline(cx);
    let native = selected_parts(cx, keys);
    // The parent get settles a not-found reply after its recovery paths have run.
    if !resolve::mychem_not_found(&native) {
        return native;
    }
    let named = get_named_parts(&within(cx, deadline.remaining()), names);
    if named
        .first()
        .is_some_and(|out| matches!(out.body, ReplyData::Usage(_)))
    {
        return native;
    }
    named
}

fn get_named_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    let deadline = lookup_deadline(cx);
    let (mut outcomes, line) = resolve::get_parts_and_line(cx, queries);
    let Some(query) = queries.first() else {
        return outcomes;
    };
    let [out] = outcomes.as_mut_slice() else {
        return outcomes;
    };
    if query.uses_default_identity_source()
        && out.status() == Status::Failed
        && let Some(recovered) = chembl_identity(&within(cx, deadline.remaining()), query, out)
    {
        return vec![recovered];
    }
    if !matches!(out.body, ReplyData::Usage(_)) || !usable(out, query.source()) {
        return outcomes;
    }
    let input = query.input();
    let dailymed_failure = if query.source() == DrugSource::OpenfdaLabel {
        match recover_dailymed(&within(cx, deadline.remaining()), queries, query, out) {
            DailyMedOutcome::Return(found) => return found,
            DailyMedOutcome::Continue(failure) => failure,
        }
    } else {
        None
    };
    let (found, stated, generic, evidence) = if query.source() == DrugSource::OpenfdaLabel {
        let resolved = label_fallback::resolve(&within(cx, deadline.remaining()), queries);
        (
            resolved.found,
            resolved.stated,
            resolved.generic,
            resolved.evidence,
        )
    } else {
        let retry = if query.source() == DrugSource::FdaDrugRecall {
            Retry::Exact(super::alias_lookup::searched_group(out, query.source()))
        } else {
            Retry::Plain
        };
        let (found, stated, evidence) = with_aliases(
            &within(cx, deadline.remaining()),
            input,
            query.source(),
            retry,
            |stated, name, evidence| {
                let cx = &within(cx, deadline.remaining());
                retry_name(cx, queries, stated, name, evidence)
            },
        );
        (found, stated, None, evidence)
    };
    let lookup_failed = evidence.lookup_failed();
    if let Some(found) = found {
        return evidence.answered(found, queries, line.as_deref());
    }
    let Some(mut out) = outcomes.pop() else {
        return outcomes;
    };
    evidence.append(&mut out, query.source());
    if let Some(failed) = dailymed_failed_parts(queries, input, &mut out, dailymed_failure) {
        return failed;
    }
    if stated.is_none() && !lookup_failed {
        return vec![out];
    }
    // A Usage reply discards source metadata, including the other-source hint and a source the
    // lookup could not use (1087).
    absent_parts(
        cx,
        queries,
        &out,
        (lookup_failed, stated.as_ref(), generic.as_ref(), &evidence),
    )
}

fn absent_parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    out: &Outcome,
    (lookup_failed, stated, generic, evidence): (bool, Option<&Stated>, Option<&Text>, &Evidence),
) -> Vec<Outcome> {
    queries
        .iter()
        .map(|query| {
            let input = query.input();
            let mut part = fork(out, DrugCard::into_reply(query.clone(), None));
            if lookup_failed {
                status::item(&mut part, false, true, false);
                recovery(&mut part, Request::GetDrug(query.clone()));
            } else if let Some(stated) = stated {
                if query.source() == DrugSource::OpenfdaLabel {
                    label_fallback::offer_candidate(&mut part, input, generic, cx.fresh);
                } else if query.source() == DrugSource::Drugsfda {
                    offer_label_applications(
                        &mut part,
                        input,
                        &evidence.label_applications,
                        |id| query.with_native_id(id.clone()),
                        cx.fresh,
                    );
                }
                hint(&mut part, stated, input, query.source(), cx.fresh);
                status::item(&mut part, false, false, false);
                veterinary_label(&mut part, query, evidence.veterinary);
                if query.source() == DrugSource::Drugsfda {
                    crate::drug::crl::drugsfda_miss_pivot(cx, Some(input), None, &mut part);
                }
            }
            part
        })
        .collect()
}

/// Said only for a name a source states for veterinary use: a withdrawn human brand such as
/// Pepaxto is absent without it (1434).
fn veterinary_label(part: &mut Outcome, query: &DrugGet, stated: bool) {
    if stated
        && query.source() == DrugSource::OpenfdaLabel
        && query.sections().contains(&biomcp_types::DrugSection::Label)
    {
        let scope = crate::route_scope::VETERINARY_LABELS.into();
        notice(part, DrugSource::OpenfdaLabel, scope);
    }
}

type DailyMedFailure = (
    biomcp_types::SourceOutcome,
    Option<biomcp_fetch::RequestError>,
);

enum DailyMedOutcome {
    Return(Vec<Outcome>),
    Continue(Option<DailyMedFailure>),
}

fn recover_dailymed(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    query: &DrugGet,
    out: &mut Outcome,
) -> DailyMedOutcome {
    match crate::drug::openfda_label::recover(
        cx,
        queries,
        biomcp_adapters::dailymed::Filter::Name(query.input()),
        out,
    ) {
        crate::drug::openfda_label::Recovery::Answered(found) => DailyMedOutcome::Return(found),
        crate::drug::openfda_label::Recovery::Absent => {
            if let Some(product) = crate::drug::cber::for_query(cx, query) {
                let copy = fork(out, DrugCard::into_reply(query.clone(), None));
                return DailyMedOutcome::Return(vec![crate::drug::cber::no_label(
                    cx, query, product, copy, None,
                )]);
            }
            DailyMedOutcome::Continue(None)
        }
        crate::drug::openfda_label::Recovery::Failed { dailymed, local } => {
            if let Some(product) = crate::drug::cber::for_query(cx, query) {
                let copy = fork(out, DrugCard::into_reply(query.clone(), None));
                return DailyMedOutcome::Return(vec![crate::drug::cber::no_label(
                    cx,
                    query,
                    product,
                    copy,
                    Some((dailymed, local)),
                )]);
            }
            DailyMedOutcome::Continue(Some((dailymed, local)))
        }
    }
}

fn dailymed_failed_parts(
    queries: &[DrugGet],
    input: &Text,
    out: &mut Outcome,
    failure: Option<DailyMedFailure>,
) -> Option<Vec<Outcome>> {
    let (dailymed, local) = failure?;
    if dailymed.reason == Some(biomcp_types::Reason::ReplayMiss) {
        notice(
            out,
            DrugSource::OpenfdaLabel,
            "Label currency wasn't checked with DailyMed.".to_owned(),
        );
        return None;
    }
    out.local = out.local.or(local);
    let encoded = input.as_str().replace(' ', "%20");
    notice(
        out,
        DrugSource::OpenfdaLabel,
        format!(
            "openFDA does not carry this label, and DailyMed could not be read. Search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query={encoded}"
        ),
    );
    out.sources.push(dailymed);
    Some(
        queries
            .iter()
            .map(|query| {
                let mut part = fork(out, DrugCard::into_reply(query.clone(), None));
                status::item(&mut part, false, true, false);
                recovery(&mut part, Request::GetDrug(query.clone()));
                part
            })
            .collect(),
    )
}

fn chembl_identity(cx: &Ctx<'_>, query: &DrugGet, primary: &mut Outcome) -> Option<Outcome> {
    let ReplyData::DrugCard {
        query: attempted, ..
    } = &primary.body
    else {
        return None;
    };
    let mychem = primary
        .sources
        .iter()
        .find(|row| row.source == DrugSource::Mychem.source())?;
    let chembl = crate::next::checked(
        DrugGet::named(query.input().clone(), DrugSource::Chembl),
        DrugSource::Chembl.source(),
        &mut primary.problems,
    )?;
    let mut found = get(cx, &chembl);
    if !matches!(found.body, ReplyData::DrugCard { body: Some(_), .. }) {
        return None;
    }
    // The carried components share MyChem's failure. Only MyChem itself was asked for that record.
    if let Some(existing) = found
        .sources
        .iter_mut()
        .find(|row| row.source == mychem.source)
    {
        status::retain_source_state(existing, mychem);
    } else {
        found.sources.push(mychem.clone());
    }
    let failure = if attempted.input() == query.input() {
        "MyChem.info could not resolve the requested name.".into()
    } else {
        format!("MyChem.info could not serve record {}.", attempted.input())
    };
    notice(
        &mut found,
        DrugSource::Mychem,
        format!("{failure} Resolved the requested name through ChEMBL."),
    );
    status::append(&mut found.problems, primary.problems.iter().cloned());
    status::item(&mut found, true, false, false);
    Some(found)
}

pub(super) fn retry_name(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    stated: &Stated,
    name: &Text,
    evidence: &mut Evidence,
) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let input = query.input();
    let retries = queries
        .iter()
        .map(|query| {
            crate::next::checked(
                query.with_name(name.clone()),
                stated.source.source(),
                &mut evidence.problems,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    let mut found = resolve::get_parts(cx, &retries);
    if !answered_alias(&found, query.source(), evidence) {
        return None;
    }
    for found in &mut found {
        // A combination found under the source's name speaks of the typed brand, as Motrin PM,
        // not of the label's ingredient text (1428 review).
        if let Some(resolution) = resolve::header_name_resolution(found)
            && biomcp_types::DrugNameMatch::same_identity(resolution.input.as_str(), name.as_str())
        {
            let combination = format!("{} is a combination product of", name.as_str());
            if let Some(rest) = resolution
                .reason
                .as_deref()
                .and_then(|reason| reason.strip_prefix(combination.as_str()))
            {
                resolution.reason =
                    Some(format!("{input} is a combination product of{rest}").into());
                resolution.input = input.clone();
            }
        }
        notice(
            found,
            query.source(),
            format!(
                "The source did not resolve {:?}. {} record {} supplies the name {:?}; \
                 tried resolving that name in the selected source. \
                 Only that source can supply its own record.",
                input.as_str(),
                stated.source,
                stated.id,
                name.as_str()
            ),
        );
    }
    Some(found)
}

pub(super) fn answered_alias(
    found: &[Outcome],
    source: DrugSource,
    evidence: &mut Evidence,
) -> bool {
    let answered = found
        .first()
        .is_some_and(|part| !matches!(part.body, ReplyData::Usage(_)))
        && found
            .iter()
            .any(|part| !matches!(part.status(), Status::Absent | Status::Failed));
    if !answered {
        for part in found {
            evidence.observe(part, source, false);
        }
    }
    answered
}

/// Retry a DDInter partner DDInter does not name under each exact name another source states
/// for it; the first name that DDInter names is the partner.
pub(in crate::drug) fn partner<T>(
    cx: &Ctx<'_>,
    input: &Text,
    mut attempt: impl FnMut(&Text) -> Option<T>,
) -> (Option<T>, Aliased) {
    let (found, _, evidence) = with_aliases(
        cx,
        input,
        DrugSource::Ddinter,
        Retry::Plain,
        |stated, name, _| {
            attempt(name).map(|found| {
                let message = format!(
                    "DDInter's files name no drug {:?}. {} record {} supplies the name {:?}; \
                 the partner is DDInter's drug by that name.",
                    input.as_str(),
                    stated.source,
                    stated.id,
                    name.as_str()
                );
                (found, message)
            })
        },
    );
    let (found, message) = match found {
        Some((found, message)) => (Some(found), message),
        None => (
            None,
            format!(
                "Could not resolve {:?} to a DDInter partner.",
                input.as_str()
            ),
        ),
    };
    (
        found,
        Aliased {
            message: Some(message),
            evidence,
            selected: DrugSource::Ddinter,
        },
    )
}

/// Retry a WHO listing under the preferred name for a uniquely resolved drug.
pub(in crate::drug) fn listing_name<T>(
    cx: &Ctx<'_>,
    input: &Text,
    mut attempt: impl FnMut(&Text) -> Option<T>,
) -> (Option<T>, Aliased) {
    let selected = DrugSource::WhoEml;
    let (found, _, mut evidence) =
        with_aliases(cx, input, selected, Retry::Plain, |stated, name, _| {
            if stated.preferred() != Some(name) {
                return None;
            }
            // Once a source identifies the drug and supplies its preferred name, use that name
            // for one eEML search. Alternate names can include a long list of research codes.
            let found = attempt(name).map(|found| {
                let message = format!(
                    "{} record {} supplies the name {:?} for {:?}; the eEML lists that name.",
                    stated.source,
                    stated.id,
                    name.as_str(),
                    input.as_str()
                );
                (found, message)
            });
            Some(found)
        });
    // These are the sources of the name lookups. Carried MyChem cross-references did not
    // have separate requests and add no detail about the WHO lookup.
    evidence.sources.retain(|row| {
        matches!(
            row.source,
            biomcp_types::Source::Mychem
                | biomcp_types::Source::Chembl
                | biomcp_types::Source::OpenfdaLabel
        )
    });
    let (found, message) = found
        .flatten()
        .map(|(found, message)| (Some(found), Some(message)))
        .unwrap_or_default();
    (
        found,
        Aliased {
            message,
            evidence,
            selected,
        },
    )
}

/// The other-source lookups and the resolution notice, if one is needed.
pub(in crate::drug) struct Aliased {
    selected: DrugSource,
    message: Option<String>,
    evidence: Evidence,
}
impl Aliased {
    /// Add the lookups' source outcomes and any resolution notice.
    pub(in crate::drug) fn append(self, out: &mut Outcome) {
        self.evidence.append(out, self.selected);
        if let Some(message) = self.message {
            notice(out, self.selected, message);
        }
    }
}

pub(super) fn notice(out: &mut Outcome, selected: DrugSource, message: String) {
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|s| s.source == selected.source())
    {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

/// Maximum application-number follow-ups offered from an openFDA label.
const MAX_LABEL_APPLICATIONS: usize = 5;

pub(super) fn offer_label_applications(
    out: &mut Outcome,
    input: &Text,
    applications: &[biodata::DrugId],
    make: impl Fn(&biodata::DrugId) -> Result<DrugGet, biomcp_types::QueryInvalid>,
    fresh: bool,
) {
    if applications.is_empty() {
        return;
    }
    let shown: Vec<String> = applications
        .iter()
        .take(MAX_LABEL_APPLICATIONS)
        .map(ToString::to_string)
        .collect();
    notice(
        out,
        DrugSource::Drugsfda,
        format!(
            "An openFDA label for {:?} states FDA application {}; follow next to read it in Drugs@FDA.",
            input.as_str(),
            shown.join(", ")
        ),
    );
    for id in applications.iter().take(MAX_LABEL_APPLICATIONS) {
        if let Some(request) =
            crate::next::checked(make(id), biomcp_types::Source::Drugsfda, &mut out.problems)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[biomcp_types::Source::Drugsfda],
                Request::GetDrug(request),
                fresh,
            ));
        }
    }
}

pub(super) fn hint(
    out: &mut Outcome,
    stated: &Stated,
    input: &Text,
    selected: DrugSource,
    fresh: bool,
) {
    if stated.ambiguous || !stated.literal(input) {
        notice(
            out,
            selected,
            format!(
                "{} has candidate records for {:?}, but no unique literal name match. \
                 No cross-source alias was selected. Search that source to inspect its candidates.",
                stated.source,
                input.as_str()
            ),
        );
        if let Some(query) = crate::next::checked(
            DrugSearch::named(input.clone(), stated.source, 10),
            stated.source.source(),
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[stated.source.source()],
                Request::SearchDrug(query),
                fresh,
            ));
        }
        return;
    }
    notice(
        out,
        selected,
        format!(
            "The completed queries in {selected} found no matching record for {:?}. \
             {} record {} matches the input; its presence does not establish a record in {selected}.",
            input.as_str(),
            stated.source,
            stated.id
        ),
    );
    if let Some(query) = crate::next::checked(
        DrugGet::new(stated.id.clone(), stated.source),
        stated.source.source(),
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[stated.source.source()],
            Request::GetDrug(query),
            fresh,
        ));
    }
}
