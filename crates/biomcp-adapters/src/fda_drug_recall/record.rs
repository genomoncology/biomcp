//! openFDA drug enforcement's public conversion: a saved reply as BioData's drug recalls.

/// Turn a saved openFDA drug enforcement reply (`/drug/enforcement.json`, a page of recall
/// records or openFDA's no-match reply) into BioData's drug recalls, in page order, with no
/// network, mapped as BioMCP maps each record it reads: the header (recall number,
/// classification, status, firm, product wording and both days), the reason, distribution,
/// codes and whether the recall is voluntary. A classification or status FDA adds later is kept
/// as published. The page must hold every row its reported window promises. A record without a
/// well-formed recall number has no identity, so it is left out and the rest of the page kept,
/// as BioMCP's search pages decline it.
pub fn to_recalls(reply: &[u8]) -> Result<Vec<biodata::DrugRecall>, crate::ConvertError> {
    Ok(crate::openfda::rows::<super::raw::Record>(reply)?
        .into_iter()
        .filter_map(|row| super::map::mapped(row).value)
        .collect())
}
