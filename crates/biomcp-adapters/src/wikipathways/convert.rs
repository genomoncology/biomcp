//! WikiPathways catalog rows, admitted once for the stored bundle and the public conversion.
use super::raw::{Catalog, Native, WireNative};
use crate::mapped::Problems;
use biodata::{Pathway, PathwayId, PathwaySpecies};
use std::collections::BTreeSet;

/// The largest catalog document either reader accepts.
pub(super) const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// Catalog identities named on more than one row; every such row is refused.
pub(super) fn duplicates(catalog: &Catalog) -> BTreeSet<String> {
    let (mut ids, mut duplicates) = (BTreeSet::new(), BTreeSet::new());
    for row in &catalog.rows {
        if let Some(row) = row.as_ref()
            && !ids.insert(row.id.to_string())
        {
            duplicates.insert(row.id.to_string());
        }
    }
    duplicates
}

/// Admit one catalog row whose species, URL and member lists agree with its identity.
pub(super) fn mapped(row: WireNative, p: &mut Problems) -> Option<Native> {
    if !biodata::Text::new(&row.species).is_ok_and(|s| s.as_str() == row.species.as_ref())
        || row.url.as_str() != format!("https://www.wikipathways.org/instance/{}", row.id)
        || row.datanodes.is_some() != row.annotations.is_some()
    {
        return p.required("identity", None);
    }
    Some(Native {
        id: row.id,
        url: row.url,
        species: row.species,
        name: p.source_field("name", row.name),
        revision: p.source_field("revision", row.revision),
        authors: p.field("authors", row.authors),
        description: p.field("description", row.description),
        cited_in: p.field("citedIn", row.cited_in),
        datanodes: p.field("datanodes", row.datanodes),
        annotations: p.field("annotations", row.annotations),
    })
}

/// Turn a saved WikiPathways catalog (`/json/findPathwaysByText.json` or
/// `/json/getPathwayInfo.json`) into BioData pathways, with no network. Only human pathways are
/// kept, as BioMCP keeps them; a row whose identity does not check, or whose ID another row
/// repeats, is left out, as BioMCP's stored catalog refuses it.
pub fn to_pathways(reply: &[u8]) -> Result<Vec<Pathway>, crate::ConvertError> {
    if reply.len() as u64 > MAX_BYTES {
        return Err(crate::ConvertError::Decode);
    }
    let catalog: Catalog = crate::convert::json(reply)?;
    if catalog.rows.is_empty() {
        return Err(crate::ConvertError::Decode);
    }
    let duplicates = duplicates(&catalog);
    let mut pathways = Vec::new();
    for row in catalog.rows {
        let mut p = Problems {
            source: biomcp_types::Source::WikiPathways,
            record: None,
            list: Vec::new(),
        };
        let Some(native) = p
            .required_field("identity", Some(row))
            .filter(|row| !duplicates.contains(&row.id.to_string()))
            .and_then(|row| mapped(row, &mut p))
        else {
            continue;
        };
        if native.species.as_ref() == "Homo sapiens" {
            pathways.push(pathway(native, true));
        }
    }
    Ok(pathways)
}

/// A human catalog row as BioData's pathway, with the catalog's description when `described`.
pub(super) fn pathway(native: Native, described: bool) -> Pathway {
    {
        let mut record = Pathway::new(PathwayId::Wikipathways(native.id), PathwaySpecies::Human);
        record.name = native.name;
        record.description = described.then_some(native.description).flatten();
        record.cited_in = native.cited_in;
        record.revision = native.revision;
        record
    }
}
