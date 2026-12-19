//! ChEMBL curated drug mechanisms and molecule preferred names for protein targets.
use super::cell::PageMeta;
use super::target::TARGET_COUNTS;
use biodata::{DrugId, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Reply, RequestError};
use biomcp_types::{ProteinChemblMechanism, ProteinChemblMechanisms, Source};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const SPEC: &biomcp_fetch::SourceSpec = &TARGET_COUNTS;
const MECHANISMS: biomcp_fetch::Endpoint = SPEC.get("/mechanism.json").fresh(Freshness::Days(1));
const MOLECULES: biomcp_fetch::Endpoint = SPEC.get("/molecule.json").fresh(Freshness::Days(1));
const BATCH_MECHANISM_LIMIT: u32 = 1000;
const MOLECULE_CHUNK_SIZE: usize = 50;

#[derive(Debug, Deserialize)]
struct MechanismPage {
    mechanisms: Vec<RawMechanism>,
    page_meta: PageMeta,
}

#[derive(Debug, Deserialize)]
struct RawMechanism {
    target_chembl_id: Option<String>,
    molecule_chembl_id: Option<String>,
    action_type: Option<String>,
    mechanism_of_action: Option<String>,
    max_phase: Option<RawPhase>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum RawPhase {
    Int(i64),
    Float(f64),
    Text(String),
}

impl Reply for MechanismPage {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct MoleculeNamePage {
    molecules: Vec<RawMoleculeName>,
    page_meta: PageMeta,
}

#[derive(Debug, Deserialize)]
struct RawMoleculeName {
    molecule_chembl_id: String,
    pref_name: Option<String>,
}

impl Reply for MoleculeNamePage {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

fn checked(value: &str) -> Result<Text, RequestError> {
    crate::mapped::text(value).map_err(|_| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))
}

fn optional_text(value: Option<&str>) -> Result<Option<Text>, RequestError> {
    match value.map(str::trim) {
        Some(text) if !text.is_empty() => Ok(Some(checked(text)?)),
        _ => Ok(None),
    }
}

fn map_phase(phase: Option<RawPhase>) -> Result<Option<Text>, RequestError> {
    match phase {
        None => Ok(None),
        Some(RawPhase::Int(n)) => Ok(Some(checked(&n.to_string())?)),
        Some(RawPhase::Float(f)) if f.is_finite() => {
            let formatted = if f.fract() == 0.0 {
                format!("{f:.0}")
            } else {
                f.to_string()
            };
            Ok(Some(checked(&formatted)?))
        }
        Some(RawPhase::Float(_)) => Err(biomcp_fetch::bad_reply(Source::Chembl, Some(200))),
        Some(RawPhase::Text(s)) => optional_text(Some(&s)),
    }
}

fn map_row(row: RawMechanism) -> Result<ProteinChemblMechanism, RequestError> {
    let target_id = row
        .target_chembl_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))?;
    let molecule_id: DrugId = row
        .molecule_chembl_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))?
        .parse()
        .map_err(|_| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))?;
    Ok(ProteinChemblMechanism {
        drug: None,
        molecule_chembl_id: molecule_id,
        target_chembl_id: checked(target_id)?,
        action_type: optional_text(row.action_type.as_deref())?,
        mechanism: optional_text(row.mechanism_of_action.as_deref())?,
        max_phase: map_phase(row.max_phase)?,
    })
}

fn row_valid(row: &RawMechanism) -> bool {
    row.molecule_chembl_id
        .as_deref()
        .map(str::trim)
        .is_some_and(|id| id.parse::<DrugId>().is_ok())
}

/// Read one native page of ChEMBL mechanisms for a single target.
pub fn target_mechanisms_page(
    leg: &Leg<'_>,
    target_id: &str,
    limit: u32,
    offset: u32,
) -> Result<ProteinChemblMechanisms, RequestError> {
    let reply = leg
        .call(
            &MECHANISMS,
            Input::Params(&[
                ("target_chembl_id", Arg::Text(target_id)),
                ("limit", Arg::Num(limit.into())),
                ("offset", Arg::Num(offset.into())),
            ]),
            biomcp_fetch::Read::json().check(&|r: &MechanismPage| {
                r.page_meta.check(r.mechanisms.len(), limit, offset)?;
                let exact = r.mechanisms.iter().all(|row| {
                    row.target_chembl_id.as_deref() == Some(target_id) && row_valid(row)
                });
                if exact { Ok(()) } else { Err(BadReply) }
            }),
        )?
        .value;
    let items: Vec<_> = reply
        .mechanisms
        .into_iter()
        .map(map_row)
        .collect::<Result<_, _>>()?;
    Ok(ProteinChemblMechanisms {
        total: reply.page_meta.total_count,
        offset,
        items: items.into(),
    })
}

/// Read all curated ChEMBL mechanisms across a set of target IDs in batched requests, grouped by
/// target ID. Every requested target ID is present in the returned map (with an empty list when
/// ChEMBL lists zero mechanisms for it).
pub fn targets_mechanisms_batch(
    leg: &Leg<'_>,
    target_ids: &[&str],
) -> Result<BTreeMap<String, Vec<ProteinChemblMechanism>>, RequestError> {
    let unique: BTreeSet<&str> = target_ids.iter().copied().collect();
    let mut grouped: BTreeMap<String, Vec<ProteinChemblMechanism>> = unique
        .iter()
        .map(|id| ((*id).to_owned(), Vec::new()))
        .collect();
    if unique.is_empty() {
        return Ok(grouped);
    }
    let joined: String = unique.iter().copied().collect::<Vec<_>>().join(",");
    let mut offset: u32 = 0;
    loop {
        let reply = leg
            .call(
                &MECHANISMS,
                Input::Params(&[
                    ("target_chembl_id__in", Arg::Text(&joined)),
                    ("limit", Arg::Num(BATCH_MECHANISM_LIMIT.into())),
                    ("offset", Arg::Num(offset.into())),
                ]),
                biomcp_fetch::Read::json().check(&|r: &MechanismPage| {
                    r.page_meta.check_bounded(
                        r.mechanisms.len(),
                        BATCH_MECHANISM_LIMIT,
                        offset,
                        BATCH_MECHANISM_LIMIT,
                    )?;
                    let exact = r.mechanisms.iter().all(|row| {
                        row.target_chembl_id
                            .as_deref()
                            .is_some_and(|tid| unique.contains(tid))
                            && row_valid(row)
                    });
                    if exact { Ok(()) } else { Err(BadReply) }
                }),
            )?
            .value;
        let received = u32::try_from(reply.mechanisms.len())
            .map_err(|_| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))?;
        for row in reply.mechanisms {
            let mapped = map_row(row)?;
            if let Some(bucket) = grouped.get_mut(mapped.target_chembl_id.as_str()) {
                bucket.push(mapped);
            }
        }
        let Some(next_offset) = offset.checked_add(received) else {
            return Err(biomcp_fetch::bad_reply(Source::Chembl, Some(200)));
        };
        if received == 0 || u64::from(next_offset) >= reply.page_meta.total_count {
            break;
        }
        offset = next_offset;
    }
    Ok(grouped)
}

/// Read preferred drug names for a set of ChEMBL molecule IDs in batched requests.
pub fn molecule_names(
    leg: &Leg<'_>,
    ids: &[&str],
) -> Result<BTreeMap<String, Text>, RequestError> {
    let unique: Vec<&str> = ids.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let mut names = BTreeMap::new();
    for chunk in unique.chunks(MOLECULE_CHUNK_SIZE) {
        let joined = chunk.join(",");
        let limit = u32::try_from(chunk.len())
            .map_err(|_| biomcp_fetch::bad_reply(Source::Chembl, Some(200)))?;
        let expected: BTreeSet<&str> = chunk.iter().copied().collect();
        let reply = leg
            .call(
                &MOLECULES,
                Input::Params(&[
                    ("molecule_chembl_id__in", Arg::Text(&joined)),
                    ("only", Arg::Text("molecule_chembl_id,pref_name")),
                    ("limit", Arg::Num(limit.into())),
                    ("offset", Arg::Num(0)),
                ]),
                biomcp_fetch::Read::json().check(&|r: &MoleculeNamePage| {
                    r.page_meta.check_bounded(
                        r.molecules.len(),
                        limit,
                        0,
                        MOLECULE_CHUNK_SIZE as u32,
                    )?;
                    let exact = r
                        .molecules
                        .iter()
                        .all(|row| expected.contains(row.molecule_chembl_id.as_str()));
                    if exact { Ok(()) } else { Err(BadReply) }
                }),
            )?
            .value;
        for row in reply.molecules {
            if let Some(name) = optional_text(row.pref_name.as_deref())? {
                names.insert(row.molecule_chembl_id, name);
            }
        }
    }
    Ok(names)
}
