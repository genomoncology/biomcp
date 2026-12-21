//! Obsolete disease replies use publisher flags and stated replacement IDs.
use super::page::run;
use crate::obsolete::{asked, reply, stated};
use crate::{Ctx, Outcome, status};
use biodata::Curie;
use biomcp_adapters::ols;
use biomcp_fetch::Deadline;
use biomcp_types::{DiseaseCard, DiseaseGet, DiseaseOntology, Request, Source, StepKind};

pub(crate) fn mondo_message(card: &DiseaseCard) -> Option<String> {
    message(card, "MONDO")
}

fn message(card: &DiseaseCard, publisher: &str) -> Option<String> {
    (card.disease.obsolete == Some(true)).then(|| {
        stated(
            publisher,
            &card.returned_id,
            card.disease.replaced_by.as_deref().unwrap_or_default(),
        )
    })
}

/// Apply the obsolete reply to a card read from MyDisease or OLS; false when the card is current.
pub(super) fn card(
    out: &mut Outcome,
    query: &DiseaseGet,
    card: &DiseaseCard,
    source: Source,
) -> bool {
    let publisher = if source == Source::MyDisease {
        "MONDO"
    } else {
        "OLS"
    };
    let Some(message) = message(card, publisher) else {
        return false;
    };
    let ids = card.disease.replaced_by.as_deref().unwrap_or_default();
    let steps = steps(out, query, &card.returned_id, ids, source);
    reply(out, source, message, steps);
    true
}

pub(super) fn monarch(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    query: &DiseaseGet,
    id: &Curie,
    out: &mut Outcome,
) {
    let ids = monarch_replacements(cx, deadline, id, out);
    let message = asked("Monarch", id, "OLS", &ids);
    let steps = steps(out, query, id, &ids, Source::Ols);
    reply(out, Source::Monarch, message, steps);
    status::missing(out, biodata::text!("/result/items"), Source::Monarch, None);
}

fn monarch_replacements(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    id: &Curie,
    out: &mut Outcome,
) -> Box<[Curie]> {
    let query = biodata::Text::new(id.as_str())
        .map_err(|_| biomcp_types::QueryInvalid::new(&["id"]))
        .and_then(|id| DiseaseGet::ols(id, DiseaseOntology::Mondo));
    let Some(query) = crate::next::checked(query, Source::Ols, &mut out.problems) else {
        return Box::default();
    };
    let leg = cx.fetch.leg(&ols::SPEC, deadline).fresh(cx.fresh);
    let (record, error) = match ols::get(&leg, &query) {
        Ok(record) => (record, None),
        Err(error) => (None, Some(error)),
    };
    out.sources
        .push(status::source(Source::Ols, leg.finish(), error));
    super::page::record_problem(out, &query, Source::Ols);
    let Some(record) = record else {
        return Box::default();
    };
    out.problems.extend(record.problems);
    if record.card.disease.obsolete == Some(true) {
        record.card.disease.replaced_by.unwrap_or_default()
    } else {
        Box::default()
    }
}

/// The same source and section at each stated replacement that source serves.
fn steps(
    out: &mut Outcome,
    query: &DiseaseGet,
    old: &Curie,
    ids: &[Curie],
    source: Source,
) -> Vec<crate::next::Step> {
    let target = [query.source().source()];
    // A default validity request can read whichever of its two publishers is available.
    let targets = match query.validity_sources() {
        Some([_, _]) => &[],
        Some(sources) => sources,
        None => &target,
    };
    ids.iter()
        .filter(|id| *id != old)
        .filter(|id| {
            query.validity_sources().is_some()
                || crate::prepare::get_supported(query.source(), query.section(), id.as_str())
        })
        .filter_map(|id| {
            crate::next::checked(
                query.with_replacement_id(id.clone()),
                source,
                &mut out.problems,
            )
        })
        .map(|query| {
            crate::next::Step::new(
                StepKind::Disambiguate,
                targets,
                run(Request::GetDisease(query)),
            )
        })
        .collect()
}
