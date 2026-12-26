//! The terms OLS names exactly as a person typed them, in every ontology BioMCP reads.
use super::{SPEC, raw, search::header};
use crate::Mapped;
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{DiseaseHeader, DiseaseOntology, DiseaseSearch};

/// OLS's largest page; one name has far fewer exact terms.
const ROWS: u64 = 50;

/// The typed name with single spaces and straight apostrophes, the spelling OLS's exact match
/// reads: it finds no term for a curly apostrophe.
pub(super) fn typed_name(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.replace(['\u{2019}', '\u{2018}', '\u{02BC}'], "'"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The typed name without possessive endings ("Alzheimer's" and "Graves'" become "Alzheimer" and
/// "Graves"), the one spelling OLS lists terms for, so both spellings get the same listing.
pub fn plain_name(text: &str) -> String {
    typed_name(text)
        .split(' ')
        .map(|word| {
            let stem = word
                .strip_suffix("'s")
                .or_else(|| word.strip_suffix("'S"))
                .or_else(|| {
                    word.strip_suffix('\'')
                        .filter(|stem| stem.ends_with(['s', 'S']))
                });
            stem.filter(|stem| !stem.is_empty()).unwrap_or(word)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The terms whose label or synonym is exactly the typed name.
#[derive(Debug)]
pub struct NamedTerms {
    /// The admitted ontologies that were asked, in BioMCP's listed order.
    pub ontologies: Vec<DiseaseOntology>,
    /// Identified terms, by ontology in that order and then in publisher order.
    pub rows: Mapped<Vec<DiseaseHeader>>,
}

/// Ask OLS which terms carry exactly this name: the plain spelling first, then the typed one.
/// The selected ontology must be admitted; a disabled other ontology is not asked.
pub fn named(leg: &Leg<'_>, query: &DiseaseSearch) -> Result<NamedTerms, RequestError> {
    let selected = crate::disease_sources::components::ontology(
        leg,
        query
            .ontology()
            .ok_or(biomcp_fetch::InputError::Serialization)?,
    )?;
    let ontologies: Vec<_> = DiseaseOntology::ALL
        .iter()
        .copied()
        .filter(|ontology| {
            *ontology == selected
                || crate::disease_sources::components::ontology(leg, *ontology).is_ok()
        })
        .collect();
    let text = query
        .text()
        .ok_or(biomcp_fetch::InputError::Serialization)?;
    let (plain, typed) = (plain_name(text), typed_name(text));
    let mut rows = exact(leg, &plain, &ontologies)?;
    if typed != plain {
        let more = exact(leg, &typed, &ontologies)?;
        rows.refusals.include(more.refusals);
        rows.problems.extend(more.problems);
        for row in more.value {
            if !rows.value.iter().any(|kept| kept.concept.id == row.concept.id) {
                rows.value.push(row);
            }
        }
    }
    rows.value.sort_by_key(|row| {
        ontologies
            .iter()
            .position(|ontology| *ontology == row.ontology)
    });
    Ok(NamedTerms { ontologies, rows })
}

fn exact(
    leg: &Leg<'_>,
    name: &str,
    ontologies: &[DiseaseOntology],
) -> Result<Mapped<Vec<DiseaseHeader>>, RequestError> {
    let listed = ontologies
        .iter()
        .map(|ontology| ontology.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let of = |hit: &raw::Hit| {
        ontologies
            .iter()
            .copied()
            .find(|ontology| ontology.as_str() == hit.ontology_name)
    };
    let endpoint = SPEC.get("/api/search").fresh(Freshness::Days(1));
    let page = leg.call(
        &endpoint,
        Input::Params(&[
            ("local", Arg::Text("true")),
            ("q", Arg::Text(name)),
            ("exact", Arg::Text("true")),
            ("rows", Arg::Num(ROWS)),
            ("start", Arg::Num(0)),
            ("ontology", Arg::Text(&listed)),
        ]),
        Read::<raw::Search>::json().check(&|page| {
            let response = &page.response;
            if response.start != 0 || response.docs.iter().any(|hit| of(hit).is_none()) {
                return Err(BadReply);
            }
            Ok(())
        }),
    )?;
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Ols,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut value = Vec::new();
    for hit in page.value.response.docs {
        let ontology = of(&hit).ok_or(biomcp_fetch::InputError::Serialization)?;
        let row = header(hit, ontology, &mut problems)?;
        if row.concept.id.is_some() {
            value.push(row);
        } else {
            // A term without a usable ID cannot lead the listing; the reply says one was refused.
            refusals = crate::Refusal::Refused;
        }
    }
    Ok(Mapped {
        refusals,
        value,
        problems: problems.list,
    })
}
