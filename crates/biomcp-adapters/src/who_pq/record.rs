//! WHO prequalification's public conversion: a saved finished-product export as BioData's rows.

/// Turn a saved WHO finished pharmaceutical product export (the prequalification site's CSV
/// export) into BioData's WHO rows, in the export's order, with no network, mapped as BioMCP maps
/// each row it stores: every published cell, empty cells included, and the Date of
/// Prequalification read as a day when WHO wrote one, or the reason it is absent, with WHO's own
/// text kept either way. A row with the wrong number of cells or without a reference number is
/// refused, since a conversion returns records only and cannot leave one out unseen.
pub fn to_rows(file: &[u8]) -> Result<Vec<biodata::DrugWhoRow>, crate::ConvertError> {
    let lines = biomcp_decode::table::csv(file, 0, true)?;
    let rows: Vec<super::raw::Native> = crate::convert::rows(lines)?;
    Ok(rows.into_iter().map(Into::into).collect())
}
