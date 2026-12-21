//! Open Targets' public conversion: a saved drug reply as BioData's indication and target records.

/// A drug's identity, its indications and its mechanism targets as BioData records.
pub type Evidence = (
    biodata::DrugIdentity,
    Box<[biodata::DrugIndicationClaim]>,
    Box<[biodata::DrugTargetRelation]>,
);

/// Turn a saved Open Targets drug reply (the GraphQL `drug(chemblId:)` query BioMCP sends, with
/// its indications and mechanisms of action) into the drug's identity, its indication claims and
/// its target relations, with no network, as BioMCP's indications and targets sections map them.
/// A reply for an ID Open Targets does not hold gives `None`; a reply that states GraphQL errors
/// is refused.
pub fn to_drug(reply: &[u8]) -> Result<Option<super::Evidence>, crate::ConvertError> {
    let response: super::raw::Response<super::raw::DrugData> = crate::convert::json(reply)?;
    if response.has_errors() {
        return Err(crate::ConvertError::Record);
    }
    response
        .data
        .drug
        .map(super::map::evidence)
        .transpose()
        .map_err(|_| crate::ConvertError::Record)
}
