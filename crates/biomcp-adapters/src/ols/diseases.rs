//! The MONDO diseases OLS lists under exactly one name, with what MONDO says the name is.
use super::{SPEC, named::typed_name, raw};
use crate::{native_text::NativeText, raw::Field};
use biodata::{Curie, DiseaseConcept, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{DiseaseOntology, NumericDiseaseId};
use std::collections::BTreeSet;

/// OLS serves at most 50 terms a page and 20 by default.
const PAGE_SIZE: u64 = 50;

/// What MONDO says a name is to a disease. A name MONDO gives twice takes the first that applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameScope {
    /// The disease's label.
    Label,
    /// An exact synonym.
    Exact,
    /// A broad synonym: the name covers more than this disease.
    Broad,
    /// A narrow synonym: the name covers less than this disease.
    Narrow,
    /// A related synonym.
    Related,
    /// OLS lists the disease for the name and states no scope BioMCP knows.
    Unstated,
}
impl NameScope {
    /// Whether the name is the disease's own: its label or an exact synonym.
    pub fn is_own(self) -> bool {
        matches!(self, Self::Label | Self::Exact)
    }
}

/// A MONDO disease that carries a name.
#[derive(Clone, Debug)]
pub struct NamedDisease {
    /// Its MONDO ID.
    pub id: Curie,
    /// The concept OLS states: that ID with its label.
    pub concept: DiseaseConcept,
    /// What MONDO says the name is to this disease, in any letter case.
    pub scope: NameScope,
}

/// The disease a name opens: its label, and no other disease's label or exact synonym.
pub fn opened_by_name(found: &[NamedDisease]) -> Option<&NamedDisease> {
    let mut own = found.iter().filter(|disease| disease.scope.is_own());
    match (own.next(), own.next()) {
        (Some(one), None) if one.scope == NameScope::Label => Some(one),
        _ => None,
    }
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
                let scope = scope(&hit, label);
                let mut concept = DiseaseConcept::default();
                concept.id = Some(id.clone());
                concept.label = hit.label.and_then(Field::value).map(Into::into);
                candidates.push(NamedDisease { id, concept, scope });
            }
        }
        if offset >= page.total {
            return Ok(candidates);
        }
    }
}

fn scope(hit: &raw::Hit, name: &str) -> NameScope {
    let name = name.to_lowercase();
    let is = |text: &Field<NativeText>| {
        text.as_ref()
            .is_some_and(|text| text.as_str().to_lowercase() == name)
    };
    let among = |names: &raw::Synonyms| {
        names
            .as_ref()
            .and_then(Field::as_ref)
            .is_some_and(|names| names.iter().any(is))
    };
    if hit.label.as_ref().is_some_and(is) {
        NameScope::Label
    } else if among(&hit.exact_synonyms) {
        NameScope::Exact
    } else if among(&hit.broad_synonyms) {
        NameScope::Broad
    } else if among(&hit.narrow_synonyms) {
        NameScope::Narrow
    } else if among(&hit.related_synonyms) {
        NameScope::Related
    } else {
        NameScope::Unstated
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
