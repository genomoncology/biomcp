//! Preserve obsolete phenotype identity and offer only named replacements.
use crate::{Ctx, Outcome, status};
use biodata::HpId;
use biodata::PhenotypeAncestor;
use biomcp_adapters::{hpo, ols};
use biomcp_fetch::Deadline;
use biomcp_types::{PhenotypeGet, PhenotypeTermCard, Request, Source, StepKind};

pub(super) enum Card<'a> {
    Hpo(&'a HpId),
    Monarch,
}

pub(super) fn card(card: &PhenotypeTermCard) -> Option<Card<'_>> {
    match &card.term {
        biodata::PhenotypeCard::Hpo {
            requested_id,
            returned_id,
            ..
        } if requested_id != returned_id => Some(Card::Hpo(returned_id)),
        biodata::PhenotypeCard::Monarch {
            deprecated: Some(true),
            ..
        } => Some(Card::Monarch),
        _ => None,
    }
}

pub(super) fn monarch(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    q: &PhenotypeGet,
    out: &mut Outcome,
    record: Option<biodata::Text>,
) {
    let leg = cx.fetch.leg(&ols::SPEC, deadline).fresh(cx.fresh);
    let reply = ols::ancestors(&leg, q.id());
    let error = reply.as_ref().err().copied();
    out.sources
        .push(status::source(Source::Ols, leg.finish(), error));
    super::problem(out, Source::Ols, record);
    let ids = match reply {
        Ok(Some(page)) if page.status.obsolete == Some(true) => {
            out.problems.extend(page.problems);
            ols_ids(out, &page.status.replaced_by)
        }
        _ => Vec::new(),
    };
    apply(out, q, Source::Monarch, "Monarch", &ids);
}

/// Monarch keys sections on a term's primary ID and holds no entity for an alternate ID, such as
/// HP:0001275 for seizure. HPO serves the primary term's card for it, so the section points
/// there as the card route does. Says whether it did.
pub(super) fn alternate(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    q: &PhenotypeGet,
    out: &mut Outcome,
) -> bool {
    if cx.fetch.disabled(Source::Hpo) {
        return false;
    }
    let leg = cx.fetch.leg(&hpo::SPEC, deadline).fresh(cx.fresh);
    let record = match hpo::get(&leg, q) {
        Ok(record) => record,
        // HPO does not hold the ID either, so it names no other one.
        Err(biomcp_fetch::RequestError::Source(failure))
            if failure.reason == biomcp_types::Reason::NotFound =>
        {
            return false;
        }
        // Whether HPO files the ID under another one is unknown: the failed report keeps the
        // reply from reading as absent.
        Err(error) => {
            out.sources
                .push(status::source(Source::Hpo, leg.finish(), Some(error)));
            return false;
        }
    };
    let Some(Card::Hpo(returned)) = card(&record.card) else {
        return false;
    };
    let returned = returned.clone();
    out.sources
        .push(status::source(Source::Hpo, leg.finish(), None));
    apply(out, q, Source::Hpo, "HPO", &[returned]);
    true
}

pub(super) fn ols_ids(out: &mut Outcome, terms: &[PhenotypeAncestor]) -> Vec<HpId> {
    terms
        .iter()
        .filter_map(|term| {
            crate::next::checked(term.id.as_str().parse(), Source::Ols, &mut out.problems)
        })
        .collect()
}

pub(super) fn apply(
    out: &mut Outcome,
    q: &PhenotypeGet,
    source: Source,
    publisher: &str,
    ids: &[HpId],
) {
    let ids: Vec<_> = ids.iter().filter(|id| *id != q.id()).collect();
    let id = q.id();
    // HPO states no obsolete flag; it serves another term's record for the requested ID.
    let message = if source == Source::Hpo {
        let names = ids
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!("HPO returns {names} when asked for {id}.")
    } else {
        let authority = if source == Source::Monarch {
            "OLS"
        } else {
            publisher
        };
        crate::obsolete::asked(publisher, id, authority, &ids)
    };
    let steps = ids.into_iter().map(|id| {
        crate::next::Step::new(
            StepKind::Disambiguate,
            &[q.source().source()],
            super::run(Request::GetPhenotype(q.with_replacement_id(id.clone()))),
        )
    });
    crate::obsolete::reply(out, source, message, steps);
}
