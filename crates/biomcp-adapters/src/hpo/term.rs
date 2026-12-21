//! One HPO term reply as BioData's phenotype card, its synonyms and its cross-references.
use super::raw::Term;
use biodata::{Attribution, HpId, PhenotypeCard, PhenotypeSynonym, PhenotypeXref, Text};
use biomcp_decode::BadReply;

/// HPO's term, mapped once for the live read and the public conversion.
pub(super) struct TermCard {
    pub(super) card: PhenotypeCard,
    /// Unclassified source synonyms; missing remains unavailable.
    pub(super) synonyms: Option<Box<[PhenotypeSynonym]>>,
    /// Source references, without an inferred predicate; missing remains unavailable.
    pub(super) xrefs: Option<Box<[PhenotypeXref]>>,
}

/// Map HPO's term reply for the identity the caller asked about, naming rejected fields in
/// `problems`.
pub(super) fn mapped(
    term: Term,
    requested_id: HpId,
    problems: &mut crate::mapped::Problems,
) -> Result<TermCard, BadReply> {
    problems.record = crate::mapped::record(&term.id);
    let label = problems.required_field("name", term.name);
    let definition = problems.field("definition", term.definition);
    let comment = problems.field("comment", term.comment);
    let publications = term
        .publications
        .map(|v| problems.fields("publicationReferences", Some(v)));
    let descendants = problems.field("descendantCount", term.descendants);
    // HPO sends `[]` for none, so a missing list is a changed reply, named as a problem.
    let synonyms = problems
        .required("synonyms", term.synonyms)
        .map(|v| problems.fields("synonyms", Some(v)));
    let xrefs = problems
        .required("xrefs", term.xrefs)
        .map(|v| problems.fields("xrefs", Some(v)));
    let attribution = attribution(&term.id)?;
    let synonyms = synonyms.map(|rows| {
        rows.into_vec()
            .into_iter()
            .map(|value| PhenotypeSynonym::new(value, attribution.clone()))
            .collect()
    });
    let xrefs = xrefs.map(|rows| {
        rows.into_vec()
            .into_iter()
            .map(|id| PhenotypeXref::new(id, attribution.clone()))
            .collect()
    });
    Ok(TermCard {
        card: PhenotypeCard::Hpo {
            requested_id,
            returned_id: term.id,
            label,
            definition,
            comment,
            publication_references: publications,
            hpo_descendant_count: descendants,
            attribution,
        },
        synonyms,
        xrefs,
    })
}

fn attribution(id: &HpId) -> Result<Attribution, BadReply> {
    let text = |s: &str| Text::new(s).map_err(|_| BadReply);
    Ok({
        let mut record = Attribution::new(text("hpo")?);
        record.record = Some(text(id.as_str())?);
        record.url = Some(text(&format!("https://hpo.jax.org/browse/term/{id}"))?);
        record
    })
}

/// HPO's phenotype card, its synonyms and its cross-references.
type TermRecords = (PhenotypeCard, Box<[PhenotypeSynonym]>, Box<[PhenotypeXref]>);

/// Turn a saved HPO term reply (`/api/hp/terms/{id}`) into BioData's phenotype card, its synonyms
/// and its cross-references, with no network. HPO answers a retired ID with its replacement
/// term, and the reply names only the term it returns, so the card's requested and returned IDs
/// are both that term's. A missing synonym or cross-reference list reads as an empty one; BioMCP
/// names it as a problem.
pub fn to_term(reply: &[u8]) -> Result<TermRecords, crate::ConvertError> {
    let term: Term = crate::convert::json(reply)?;
    let requested_id = term.id.clone();
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Hpo,
        record: None,
        list: Vec::new(),
    };
    let term = mapped(term, requested_id, &mut problems)?;
    Ok((
        term.card,
        term.synonyms.unwrap_or_default(),
        term.xrefs.unwrap_or_default(),
    ))
}
