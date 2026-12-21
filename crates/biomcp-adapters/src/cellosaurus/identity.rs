//! Request-bound identity checks and reviewed native database names.
use super::raw;
use biodata::{CellLineSourceId, CellosaurusAccession};
use biomcp_decode::BadReply;
pub(super) fn check_card(
    reply: &raw::Response,
    accession: &CellosaurusAccession,
    source: Option<&CellLineSourceId>,
) -> Result<(), BadReply> {
    match reply {
        raw::Response::Missing { code: 404, message }
            if source.is_none() && message == &format!("Item not found, ac: {accession}") =>
        {
            Ok(())
        }
        raw::Response::Records { data } if data.rows.len() == 1 => {
            let row = data.rows.first().ok_or(BadReply)?;
            if row.accession()? != accession {
                return Err(BadReply);
            }
            if source.is_some_and(|id| !qualified(row, id)) {
                return Err(BadReply);
            }
            Ok(())
        }
        _ => Err(BadReply),
    }
}
fn qualified(row: &raw::Record, id: &CellLineSourceId) -> bool {
    native_database(id).is_some_and(|database| {
        row.xref_list
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|r| r.database.as_str() == database && r.accession.as_str() == id.accession())
    })
}

pub(super) fn qualified_rows(rows: &mut Vec<raw::Record>, id: &CellLineSourceId) -> crate::Refusal {
    let mut seen = std::collections::BTreeSet::new();
    let mut refusals = crate::Refusal::None;
    rows.retain(|row| match row.accession() {
        Ok(accession) if qualified(row, id) => {
            let distinct = seen.insert(accession.clone());
            if !distinct {
                refusals = crate::Refusal::Refused;
            }
            distinct
        }
        Ok(_) => {
            if row
                .problems
                .iter()
                .any(|problem| problem.field.as_ref() == "xref-list")
            {
                refusals = crate::Refusal::Refused;
            }
            false
        }
        // The header mapper reports invalid primary accessions.
        Err(_) => true,
    });
    refusals
}

/// Public supported source IDs map only to reviewed native database names.
pub fn native_database(id: &CellLineSourceId) -> Option<&'static str> {
    match id.database() {
        "DepMap" => Some("DepMap"),
        "CellModelPassports" | "Cell_Model_Passport" => Some("Cell_Model_Passport"),
        "ChEMBL" | "ChEMBL-Cells" => Some("ChEMBL-Cells"),
        "PharmacoDB" => Some("PharmacoDB"),
        _ => None,
    }
}
