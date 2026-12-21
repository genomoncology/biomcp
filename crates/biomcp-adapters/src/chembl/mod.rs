//! Canonical CHEMBL source declaration.
mod cell;
pub use cell::to_cells;
mod molecule;
mod raw;
mod receive;
/// Turn a saved ChEMBL molecule reply (`/molecule/{id}.json`) into BioData's drug record: the
/// molecule's identity, its synonyms by ChEMBL's name type, its cross-references and its parent,
/// mapped as BioMCP's drug card maps them, with no network. A reply that names no ChEMBL molecule
/// ID is refused; a synonym or link ChEMBL sends malformed is left out, as BioMCP leaves it out.
pub fn to_drug(reply: &[u8]) -> Result<biodata::DrugRecord, crate::ConvertError> {
    let row: raw::Molecule = crate::convert::json(reply)?;
    if !row.identified() {
        return Err(crate::ConvertError::Record);
    }
    let card = molecule::card(row, None).map_err(|_| crate::ConvertError::Record)?;
    Ok(crate::drug_card::record(card.value))
}
fetch! {
use biomcp_fetch::Input;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Chembl,
    base: "https://www.ebi.ac.uk/chembl/api/data",
    terms: Terms {
        name: crate::drug_sources::CHEMBL_TERMS.name,
        url: crate::drug_sources::CHEMBL_TERMS.url,
        usage: crate::drug_sources::CHEMBL_TERMS.usage,
    },
    quota: &crate::quotas::CHEMBL,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod pages;
mod records;
use biomcp_fetch::{Arg, BadReply, Freshness, Leg, PathSegment, RequestError};
pub use map::{Indication, Mechanism, Molecule};
pub use pages::{Indications, Mechanisms, Molecules};
const MOLECULES: biomcp_fetch::Endpoint = SPEC.get("/molecule.json").fresh(Freshness::Days(1));
const MOLECULE: biomcp_fetch::Endpoint = SPEC.get("/molecule").fresh(Freshness::Days(1));
const MECHANISMS: biomcp_fetch::Endpoint = SPEC.get("/mechanism.json").fresh(Freshness::Days(1));
const INDICATIONS: biomcp_fetch::Endpoint =
    SPEC.get("/drug_indication.json").fresh(Freshness::Days(1));
pub use biomcp_types::DrugNameSelector as NameSelector;
/// Read a candidate page with an unchanged literal selector.
pub fn search(
    leg: &Leg<'_>,
    text: &str,
    selector: NameSelector,
    limit: u32,
    offset: u32,
) -> Result<(Molecules, biomcp_fetch::ReplyMetadata), RequestError> {
    let key = match selector {
        NameSelector::Preferred => "pref_name__iexact",
        NameSelector::Synonym => "molecule_synonyms__molecule_synonym__iexact",
    };
    leg.call(
        &MOLECULES,
        Input::Params(&[
            (key, Arg::Text(text)),
            ("limit", Arg::Num(limit.into())),
            ("offset", Arg::Num(offset.into())),
        ]),
        biomcp_fetch::Read::json()
            .check(&|r: &Molecules| page(&r.window, limit, offset))
            .cache_if(&|r| r.window.identities_admitted()),
    )
    .map(|received| (received.value, received.meta))
}
/// Read exactly the requested molecule and refuse a mismatched source identity before cache admission.
pub fn molecule(
    leg: &Leg<'_>,
    id: &biodata::DrugId,
) -> Result<(Molecule, biomcp_fetch::ReplyMetadata), RequestError> {
    let id = id.to_string();
    let path = PathSegment::new(&format!("{id}.json"))?;
    leg.call(
        &MOLECULE.clone().with_segments(&[path]),
        Input::Params(&[]),
        biomcp_fetch::Read::json().check(&|r: &raw::Molecule| {
            if r.molecule_chembl_id == id {
                Ok(())
            } else {
                Err(BadReply)
            }
        }),
    )
    .map(|received| (received.value, received.meta))
    .map(|(row, meta)| (map::Molecule(row), meta))
}
/// Read a native page of mechanisms across the molecule family.
pub fn mechanisms(
    leg: &Leg<'_>,
    molecule: &Molecule,
    limit: u32,
    offset: u32,
) -> Result<(Mechanisms, biomcp_fetch::ReplyMetadata), RequestError> {
    let parent = molecule.relation_parent()?;
    leg.call(
        &MECHANISMS,
        Input::Params(&[
            ("parent_molecule_chembl_id", Arg::Text(parent)),
            ("limit", Arg::Num(limit.into())),
            ("offset", Arg::Num(offset.into())),
        ]),
        biomcp_fetch::Read::json()
            .check(&|r: &Mechanisms| {
                page(&r.window, limit, offset)?;
                if r.molecules.iter().all(|row| row.belongs_to(parent)) {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            })
            .cache_if(&Mechanisms::identities_admitted),
    )
    .map(|received| (received.value, received.meta))
}
/// Read a native page of indications across the molecule family.
pub fn indications(
    leg: &Leg<'_>,
    molecule: &Molecule,
    limit: u32,
    offset: u32,
) -> Result<(Indications, biomcp_fetch::ReplyMetadata), RequestError> {
    let parent = molecule.relation_parent()?;
    leg.call(
        &INDICATIONS,
        Input::Params(&[
            ("parent_molecule_chembl_id", Arg::Text(parent)),
            ("limit", Arg::Num(limit.into())),
            ("offset", Arg::Num(offset.into())),
        ]),
        biomcp_fetch::Read::json()
            .check(&|r: &Indications| {
                page(&r.window, limit, offset)?;
                if r.molecules.iter().all(|row| row.belongs_to(parent)) {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            })
            .cache_if(&|r| r.window.identities_admitted()),
    )
    .map(|received| (received.value, received.meta))
}
fn page<T>(window: &crate::NativeWindow<T>, limit: u32, offset: u32) -> Result<(), BadReply> {
    if (1..=50).contains(&limit)
        && window.limit() == limit
        && window.offset() == offset
        && window.received() <= limit
        && (window.provider_empty()
            || window
                .total()
                .is_some_and(|total| u64::from(offset) + u64::from(window.received()) <= total))
    {
        Ok(())
    } else {
        Err(BadReply)
    }
}
mod map;
mod scope;
pub use map::{indications as map_indications, targets as map_targets};
pub use map::{molecule_card, molecule_header};

pub use cell::{CellPage, assay_count, cells, release};
mod target;
mod target_mechanisms;
pub use target::{ORGANISM, TARGET_COUNTS, TARGET_TYPE, canonical, protein_targets};
pub use target_mechanisms::{molecule_names, target_mechanisms_page, targets_mechanisms_batch};

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
