//! Public conversions of ClinGen's gene-disease validity and dosage sensitivity downloads.
use super::raw;
use crate::ConvertError;
use biodata::HgncId;
use biomcp_types::Source;

fn problems() -> crate::mapped::Problems {
    crate::mapped::Problems {
        source: Source::ClinGen,
        record: None,
        list: Vec::new(),
    }
}

/// Turn a saved ClinGen gene-disease validity download (`/kb/gene-validity/download`, CSV after
/// four banner lines) into BioData validity records, each beside the HGNC gene it is filed
/// under, in file order, with no network. A row without its gene, disease or mode of
/// inheritance is left out, as BioMCP leaves it out; classifications keep ClinGen's wording.
pub fn to_validity(reply: &[u8]) -> Result<Vec<(HgncId, biodata::ClinGenValidity)>, ConvertError> {
    let lines = biomcp_decode::table::csv(reply, raw::BANNER_LINES, false)
        .map_err(|_| ConvertError::Decode)?;
    let mut problems = problems();
    Ok(crate::convert::rows::<raw::Validity>(lines)?
        .into_iter()
        .filter_map(|row| row.checked(&mut problems))
        .collect())
}

/// Turn a saved ClinGen dosage sensitivity download (`/kb/gene-dosage/download`, CSV after four
/// banner lines) into BioData dosage summaries, each beside the HGNC gene it is filed under, in
/// file order, with no network. A row without its gene is left out, as BioMCP leaves it out;
/// scores keep ClinGen's wording.
pub fn to_dosage(reply: &[u8]) -> Result<Vec<(HgncId, biodata::ClinGenDosage)>, ConvertError> {
    let lines = biomcp_decode::table::csv(reply, raw::BANNER_LINES, false)
        .map_err(|_| ConvertError::Decode)?;
    let mut problems = problems();
    Ok(crate::convert::rows::<raw::Dosage>(lines)?
        .into_iter()
        .filter_map(|row| row.checked(&mut problems))
        .collect())
}
