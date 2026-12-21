//! openFDA labels' public conversion: a saved label reply as BioData's drug records.

/// Turn a saved openFDA drug label reply (`/drug/label.json`, a page of labels or openFDA's
/// no-match reply) into BioData's drug records, one per label in openFDA's order, with no
/// network: each label's set identity, version, effective date and application numbers, and its
/// brand and generic names, mapped as BioMCP's label card maps them. A reply whose page or labels
/// fail the checks a live read applies is refused; a no-match reply has no records.
pub fn to_drugs(reply: &[u8]) -> Result<Vec<biodata::DrugRecord>, crate::ConvertError> {
    crate::openfda::rows::<super::raw::Record>(reply)?
        .iter()
        .map(|label| {
            label
                .card(None)
                .map(crate::drug_card::record)
                .map_err(crate::ConvertError::from)
        })
        .collect()
}
