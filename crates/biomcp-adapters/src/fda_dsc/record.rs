//! FDA Drug Safety Communications' public conversion: FDA's index and one communication's page,
//! both saved, as BioData's communication.
use super::page::{drugs_page, index, page};
use super::read_map::communication;

/// Turn saved copies of FDA's Drug Safety Communications index and one communication's page into
/// BioData's communication, with no network, as BioMCP's get assembles it from the same two reads:
/// `id` is FDA's identifier for the communication, as the index lists it (`data-entity-uuid`),
/// and `page` is the page the index links for it. The index gives the title, address and listed
/// date; the page gives its own issue and update dates and the Drugs@FDA applications and drug
/// names it links. An unreadable date is kept as FDA wrote it. An index that lists no such communication gives `None`; a file without FDA's index
/// table, an index table with no rows, an index link outside FDA's `/drugs/` pages, or a page
/// without FDA's main content or without visible text, is refused, as a live read refuses them.
pub fn to_communication(
    index_page: &[u8],
    id: &str,
    communication_page: &[u8],
) -> Result<Option<biodata::DrugSafetyCommunication>, crate::ConvertError> {
    let listed = index(&String::from_utf8_lossy(index_page))
        .filter(|rows| !rows.value.is_empty() || rows.refusals == crate::Refusal::Refused)
        .ok_or(crate::ConvertError::Decode)?
        .value
        .into_iter()
        .find(|row| row.id.as_str() == id);
    let Some(listed) = listed else {
        return Ok(None);
    };
    if !drugs_page(&listed.path) {
        return Err(crate::ConvertError::Decode);
    }
    let page =
        page(&String::from_utf8_lossy(communication_page)).ok_or(crate::ConvertError::Decode)?;
    let (read, _text) =
        communication(&listed, page, &mut Vec::new()).map_err(|_| crate::ConvertError::Decode)?;
    Ok(Some(read.communication))
}
