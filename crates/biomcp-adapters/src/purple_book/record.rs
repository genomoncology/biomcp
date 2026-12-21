//! The Purple Book's public conversion: a saved monthly report as BioData's presentations.

/// Turn a saved FDA Purple Book monthly CSV (from the Purple Book's downloads page) into
/// BioData's product presentations, with no network, as BioMCP imports a release: every row of
/// the full roster after the repeated header, in BLA and product number order, each with the
/// reference product FDA names for it and the standalone application those names match. A
/// licence type FDA adds later is kept as printed in `unlisted_license_type`. A file that is not
/// a complete monthly report is refused, as BioMCP's import refuses it: a title naming no month,
/// a repeated or incomplete presentation, a biosimilar row without its reference names, or a
/// roster with no standalone licence or only standalone licences.
pub fn to_presentations(
    file: &[u8],
) -> Result<Vec<biodata::PurpleBookPresentation>, crate::ConvertError> {
    let (_, presentations) = super::decode::release(file)?;
    Ok(presentations)
}
