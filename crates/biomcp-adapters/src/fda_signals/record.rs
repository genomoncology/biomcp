//! FDA's quarterly safety signals' public conversion: an index and one quarter's table, both
//! saved, as BioData's signals.

/// Turn saved copies of FDA's potential signals index and one quarter's table into BioData's
/// signals, in FDA's row order, with no network, as BioMCP reads the same two pages: `url` is the
/// address the index links for the quarter, either the path on FDA's website or the full address
/// of an archived copy, and `table` is the page read from it. The index's link text labels the
/// quarter, and a cell spanning several rows is repeated on each. Either of FDA's indexes serves,
/// the current one or the archive of earlier quarters. An index that links no quarterly report
/// at `url`, or a page without FDA's three-column table, is refused. Only the first table under
/// FDA's headings is read: BioMCP names a later one as a refused member and keeps the first
/// table's rows, and so does the conversion.
pub fn to_signals(
    index: &[u8],
    url: &str,
    table: &[u8],
) -> Result<Vec<biodata::DrugSafetySignal>, crate::ConvertError> {
    let index = std::str::from_utf8(index).map_err(|_| crate::ConvertError::Decode)?;
    let quarter = crate::fda_html::anchors(index)
        .find(|(href, label)| path(href) == path(url) && super::table::quarter_key(label).is_some())
        .map(|(_, label)| label)
        .ok_or(crate::ConvertError::Record)?;
    let body = std::str::from_utf8(table).map_err(|_| crate::ConvertError::Decode)?;
    Ok(super::table::decode(body, url, &quarter)?.value)
}

/// FDA's caveat on what a listing in its quarterly potential-signal reports means, as FDA words it
/// on the reports. The wording is FDA's own and is the same for every quarter, so it comes from no
/// one page.
pub fn report() -> biodata::DrugSafetySignalReport {
    biodata::DrugSafetySignalReport::new(concat!(
            "The appearance of a drug or biological product on a quarterly report does not mean that FDA has concluded ",
            "that the drug or biological product has the listed risk or that FDA has identified a causal relationship ",
            "between the drug or biological product and the listed risk at the time the report is posted."
        )
        .into())
}

/// An address on FDA's website as its path, so a link written either way names the same page.
fn path(address: &str) -> &str {
    address
        .strip_prefix(crate::fda_dsc::SITE)
        .unwrap_or(address)
}
