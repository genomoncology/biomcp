//! Figure captions and supplement declarations read from a saved PMC Open Access article.
/// Turn a saved PMC Open Access JATS article into its BioData figure captions, in document order,
/// with no network.
pub fn to_figure_captions(
    reply: &[u8],
) -> Result<Vec<biodata::FigureCaption>, crate::ConvertError> {
    let xml = crate::convert::xml(reply)?;
    let body = crate::jats::article(xml)?
        .child("body")?
        .ok_or(crate::ConvertError::Record)?;
    Ok(crate::jats::figures(body, &mut problems())?)
}
/// Turn a saved PMC Open Access JATS article into the supplementary files it declares, in
/// document order, with no network. BioMCP lists only those the archive's own record also holds.
pub fn to_supplement_files(
    reply: &[u8],
) -> Result<Vec<biodata::SupplementFile>, crate::ConvertError> {
    let xml = crate::convert::xml(reply)?;
    let article = crate::jats::article(xml)?;
    Ok(crate::jats::supplement_files(article, &mut problems())?)
}
fn problems() -> crate::mapped::Problems {
    crate::mapped::Problems {
        source: biomcp_types::Source::PmcOa,
        record: None,
        list: Vec::new(),
    }
}
