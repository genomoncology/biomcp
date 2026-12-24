//! The MONDO diseases OLS lists under exactly one name, as a label or as another name.
use super::{SPEC, named::typed_name, raw};
use crate::raw::Field;
use biodata::{Curie, DiseaseConcept, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{DiseaseOntology, NumericDiseaseId};
use std::collections::BTreeSet;

/// OLS serves at most 50 terms a page and 20 by default.
const PAGE_SIZE: u64 = 50;

/// A MONDO disease that carries a name.
#[derive(Clone, Debug)]
pub struct NamedDisease {
    /// Its MONDO ID.
    pub id: Curie,
    /// The concept OLS states: that ID with its label.
    pub concept: DiseaseConcept,
    /// Whether the name is its label, in any letter case, and not only another name for it.
    pub labelled: bool,
}

/// Every MONDO disease that carries exactly this name, in publisher order.
pub fn diseases_named(leg: &Leg<'_>, name: &Text) -> Result<Vec<NamedDisease>, RequestError> {
    crate::disease_sources::components::ontology(leg, DiseaseOntology::Mondo)?;
    exact_labels(leg, &typed_name(name.as_str()))
}

pub(super) fn exact_labels(leg: &Leg<'_>, label: &str) -> Result<Vec<NamedDisease>, RequestError> {
    let endpoint = SPEC.get("/api/search").fresh(Freshness::Days(1));
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total = None;
    let mut offset = 0;
    loop {
        let mut params = vec![
            ("q", Arg::Text(label)),
            ("ontology", Arg::Text("mondo")),
            ("exact", Arg::Text("true")),
            ("rows", Arg::Num(PAGE_SIZE)),
        ];
        if offset > 0 {
            params.push(("start", Arg::Num(offset)));
        }
        let page = leg
            .call(
                &endpoint,
                Input::Params(&params),
                Read::<raw::Search>::json().check(&|reply| {
                    let page = &reply.response;
                    if u64::from(page.start) != offset
                        || total.is_some_and(|total| total != page.total)
                        || page.docs.len() as u64
                            != page.total.saturating_sub(offset).min(PAGE_SIZE)
                    {
                        return Err(BadReply);
                    }
                    Ok(())
                }),
            )?
            .value
            .response;
        total = Some(page.total);
        offset += page.docs.len() as u64;
        for hit in page.docs {
            if let Some(id) = active_mondo(&hit)
                && seen.insert(id.as_str().to_ascii_lowercase())
            {
                let mut concept = DiseaseConcept::default();
                concept.id = Some(id.clone());
                concept.label = hit.label.and_then(Field::value).map(Into::into);
                let labelled = concept
                    .label
                    .as_ref()
                    .is_some_and(|name| name.as_str().eq_ignore_ascii_case(label));
                candidates.push(NamedDisease {
                    id,
                    concept,
                    labelled,
                });
            }
        }
        if offset >= page.total {
            return Ok(candidates);
        }
    }
}

fn active_mondo(hit: &raw::Hit) -> Option<Curie> {
    if hit.ontology_name != "mondo"
        || hit.is_obsolete.as_ref().and_then(Field::as_ref) == Some(&true)
    {
        return None;
    }
    hit.obo_id
        .as_ref()
        .and_then(Field::as_ref)
        .filter(|id| {
            matches!(
                NumericDiseaseId::parse(id.as_str()),
                Some(NumericDiseaseId::Mondo(_))
            )
        })
        .cloned()
}
