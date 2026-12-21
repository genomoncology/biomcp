//! MyChem's public conversion: one saved record reply as BioData's drug record.

/// A record's card with its cross-references and parent links, each kept once in the order
/// stated.
#[derive(Debug)]
pub(super) struct Card {
    /// Identity, names and version, with no links.
    pub card: biomcp_types::DrugCard,
    /// Cross-references and product links the components state.
    pub references: Vec<biodata::DrugIdentityRelation>,
    /// Parent molecules the ChEMBL component states.
    pub parents: Vec<biodata::DrugIdentityRelation>,
}
/// Keep each link once, in order. Thousands of product rows give thousands of links, so each is
/// keyed once rather than compared with every link kept: the pairwise check took seconds for
/// acetaminophen (1428). The derived `Debug` text holds every field, so equal keys are equal links.
pub(super) fn distinct(
    links: Vec<biodata::DrugIdentityRelation>,
) -> Vec<biodata::DrugIdentityRelation> {
    let mut seen = std::collections::HashSet::new();
    links
        .into_iter()
        .filter(|link| seen.insert(format!("{link:?}")))
        .collect()
}

/// The components BioMCP reads from a MyChem record under its default source policy, in the
/// source's order. Each is a component MyChem's declaration lists with its own publisher terms,
/// and the default policy switches none off; a component outside this list, or one the
/// declaration drops, never reaches a conversion.
pub const DEFAULT_COMPONENTS: [&str; 7] = [
    "drugbank",
    "chembl",
    "drugcentral",
    "gtopdb",
    "unii",
    "ndc",
    "openfda",
];

/// Turn a saved MyChem record reply (`/v1/chem/{id}`, or a one-hit `/v1/query?q=_id:{id}`
/// reply's hit) into BioData's drug record, with no network: the record's identity, its names by
/// kind, its version, its cross-references and product links, and the ChEMBL parent links, mapped
/// as BioMCP's drug card maps them. Only the components of [`DEFAULT_COMPONENTS`] are read, as
/// BioMCP reads them when no source is switched off. A reply that names no record ID is refused.
pub fn to_drug(reply: &[u8]) -> Result<biodata::DrugRecord, crate::ConvertError> {
    let hit: super::raw::Hit = crate::convert::json(reply)?;
    hit.identity().map_err(|_| crate::ConvertError::Record)?;
    let card = super::map::card(hit, &|name| DEFAULT_COMPONENTS.contains(&name))
        .map_err(|_| crate::ConvertError::Record)?
        .value;
    let mut record = crate::drug_card::record(card.card);
    record.cross_references = card.references.into();
    record.parents = card.parents.into();
    Ok(record)
}
