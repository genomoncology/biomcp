//! The WHO eEML's public conversion: one saved recommendation page as BioData's listing.

/// Turn a saved WHO eEML recommendation page (`/recommendations/{number}`, its JSON-LD) into
/// BioData's essential-medicine listing, with no network, mapped as BioMCP maps each listing it
/// reads: the list, section, indication and its ICD-11 code, status, decisions, alternatives,
/// ATC codes, formulations and the Committee's text. A recommendation the Committee did not add
/// to the Model List, such as a rejected application, is no listing, so it gives `None`.
/// `alternative_to` stays empty: it names the medicine a reader came from, which only the
/// medicine page that linked the recommendation states. A page that states no status, or whose
/// own address is not a recommendation's, is refused.
pub fn to_listing(
    reply: &[u8],
) -> Result<Option<biodata::DrugEssentialMedicineListing>, crate::ConvertError> {
    let page: super::raw::Recommendation = crate::convert::json(reply)?;
    let path = page.id.strip_prefix(super::raw::BASE).unwrap_or(&page.id);
    let number = path
        .strip_prefix("/recommendations/")
        .ok_or(crate::ConvertError::Record)?;
    let id: u32 = number.parse().map_err(|_| crate::ConvertError::Record)?;
    if !page.states_status() || path != format!("/recommendations/{id}") {
        return Err(crate::ConvertError::Record);
    }
    let url = format!("{}{path}", super::raw::BASE);
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::WhoEml,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    Ok(page.map(id, &url, false, &mut problems))
}
