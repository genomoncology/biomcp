//! Direct exact-term HPO reads and named release annotation search.
use crate::disease_sources::components::HPO;
use biomcp_fetch::Input;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// The same publisher declaration governs direct terms and aggregator components.
/// Reply retrieval time never establishes an ontology version or release date.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Hpo,
    base: "https://ontology.jax.org",
    terms: Terms {
        name: HPO.name,
        url: HPO.url,
        usage: HPO.usage,
    },
    key: KeyUse::None,
    quota: &crate::quotas::HPO,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

mod raw;
mod term;
use biodata::{PhenotypeSynonym, PhenotypeXref};
use biomcp_fetch::{Freshness, InputError, Leg, ReplyMetadata, RequestError};
use biomcp_types::{PhenotypeGet, PhenotypeSection, PhenotypeTermCard};
pub use term::to_term;
/// Exact native term and its original retrieval metadata.
#[derive(Debug)]
pub struct Record {
    /// Rejected native fields attributed to the exact term.
    pub problems: Vec<biomcp_types::Problem>,
    /// Complete native source card.
    pub card: PhenotypeTermCard,
    /// Checked retrieval metadata.
    pub metadata: ReplyMetadata,
    /// Unclassified source synonyms; missing remains unavailable (the section is `partial`).
    pub synonyms: Option<Box<[PhenotypeSynonym]>>,
    /// Source references, without an inferred predicate; missing remains unavailable.
    pub xrefs: Option<Box<[PhenotypeXref]>>,
}
/// Read HPO's term for the requested identity, preserving the ID the endpoint returns.
/// The term endpoint serves the replacement card for a retired ID. Callers must
/// check the returned ID before using any card fields as facts about the request.
pub fn get(leg: &Leg<'_>, query: &PhenotypeGet) -> Result<Record, RequestError> {
    let endpoint = SPEC
        .get("/api/hp/terms")
        .with_segments(&[biomcp_fetch::PathSegment::new(query.id().as_str())?])
        .fresh(Freshness::Days(1));
    let (term, metadata) = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            biomcp_fetch::Read::<raw::Term>::json(),
        )
        .map(|received| (received.value, received.meta))?;
    map(term, metadata, query)
}
fn map(
    term: raw::Term,
    metadata: ReplyMetadata,
    query: &PhenotypeGet,
) -> Result<Record, RequestError> {
    let mut problems = crate::mapped::Problems {
        source: Source::Hpo,
        record: None,
        list: Vec::new(),
    };
    let term = term::mapped(term, query.id().clone(), &mut problems)
        .map_err(|_| InputError::Serialization)?;
    let mut sections = Vec::new();
    if term.synonyms.is_some() {
        sections.push(PhenotypeSection::Synonyms);
    }
    if term.xrefs.is_some() {
        sections.push(PhenotypeSection::Xrefs);
    }
    Ok(Record {
        problems: problems.list,
        synonyms: term.synonyms,
        xrefs: term.xrefs,
        card: PhenotypeTermCard {
            term: term.card,
            sections: sections.into(),
            components: Box::default(),
        },
        metadata,
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;

/// Exact tagged ontology, disease annotations and gene links.
pub mod release;
mod release_ontology;
