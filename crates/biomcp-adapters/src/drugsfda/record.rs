//! Drugs@FDA's public conversion: a saved applications reply as BioData's approval records.

/// Turn a saved Drugs@FDA reply (`/drug/drugsfda.json`, a page of applications or openFDA's
/// no-match reply) into each application's approval facts, in openFDA's order, with no network:
/// its identity, its products, its newest submission and its original approval, as BioMCP's
/// approvals rows show them, then every submission with the documents it lists. A reply whose
/// page or applications fail the checks a live read applies is refused; a no-match reply has
/// none. A product, submission or document row a live read refuses is left out and the rest of
/// its application kept, as BioMCP's approvals rows keep them.
pub fn to_approvals(reply: &[u8]) -> Result<Vec<super::Approval>, crate::ConvertError> {
    crate::openfda::rows::<super::raw::Application>(reply)?
        .iter()
        .map(|application| Ok(application.approval()?))
        .collect()
}
