use super::raw;
use biodata::{CellLineEntryDates, CellLineIdentity, CellLineWarning, Text};
use biomcp_fetch::{BadReply, InputError, RequestError};
use biomcp_types::{
    Capped, CellLineCard, CellLineHeader, CellLineInput, CellLineSection, CellLineSections, Status,
};
pub(super) fn capped<T>(rows: Vec<T>, limit: usize) -> Capped<T> {
    let total = rows.len() as u64;
    Capped {
        items: rows.into_iter().take(limit).collect(),
        total,
    }
}
// Every header/card request explicitly asks for species and diseases. A missing native
// collection therefore means source omission, unlike unrequested xrefs or variations.
/// The record's complete identity, or `None` when it lacks exactly one identifier name or a
/// category, which `CellLineIdentity` requires; callers name the missing field and refuse the row.
pub(super) fn identity(row: &mut raw::Record) -> Result<Option<CellLineIdentity>, BadReply> {
    let accession = row.accession()?.clone();
    let (Some(name), Some(category)) = (row.name().cloned(), row.category.clone()) else {
        return Ok(None);
    };
    Ok(Some({
        let mut record = CellLineIdentity::new(accession, name, category);
        record.species = row.species_list.take().unwrap_or_default().0;
        record.diseases = row.disease_list.take().unwrap_or_default().0;
        record.age = row.age.take();
        record.sex = row.sex.take();
        record
    }))
}
/// A search row's header, or `None` when its identity is incomplete.
pub(super) fn header(mut row: raw::Record) -> Result<Option<CellLineHeader>, RequestError> {
    Ok(identity(&mut row)
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cellosaurus, None))?
        .map(|identity| CellLineHeader {
            identity,
            variations: None,
        }))
}
/// The selected card; an incomplete identity leaves it partial with no header.
pub(super) fn card(mut row: raw::Record) -> Result<CellLineCard, RequestError> {
    let accession = row
        .accession()
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cellosaurus, None))?
        .clone();
    let identity = identity(&mut row)
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cellosaurus, None))?;
    let warnings = warnings(row.comment_list.as_deref().unwrap_or_default());
    let version = row
        .entry_version
        .map(|v| v.as_str().parse().map_err(|_| BadReply))
        .transpose()
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Cellosaurus, None))?;
    Ok(CellLineCard {
        input: CellLineInput::Accession(accession.clone()),
        status: if identity.is_some() {
            Status::Complete
        } else {
            Status::Partial
        },
        header: identity.map(|identity| CellLineHeader {
            identity,
            variations: None,
        }),
        candidates: Box::default(),
        dates: Some({
            let mut record = CellLineEntryDates::default();
            record.created = row.created;
            record.updated = row.last_updated;
            record.version = version;
            record
        }),
        warnings: Some(capped(warnings, 3)),
        url: Some(
            Text::new(&format!("https://www.cellosaurus.org/{accession}"))
                .map_err(|_| InputError::Serialization)?,
        ),
        sections: CellLineSections {
            names: None,
            identity: None,
            xrefs: None,
            variants: None,
            chembl: None,
        },
        more: [
            CellLineSection::Names,
            CellLineSection::Variants,
            CellLineSection::Xrefs,
            CellLineSection::Chembl,
            CellLineSection::Identity,
        ]
        .into(),
        release: None,
        fetched: None,
    })
}

pub(super) fn warnings(rows: &[raw::Comment]) -> Vec<CellLineWarning> {
    rows.iter()
        .filter(|r| matches!(r.category.as_str(), "Problematic cell line" | "Caution"))
        .map(|r| CellLineWarning::new(r.category.clone(), r.value.clone()))
        .collect()
}
