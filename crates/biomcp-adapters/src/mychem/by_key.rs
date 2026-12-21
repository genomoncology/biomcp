//! Read one MyChem record by its own key where the record endpoint reads the ID as something else.
#[cfg(feature = "fetch")]
use biomcp_fetch::{Arg, Leg, Read, RequestError};
#[cfg(feature = "fetch")]
use biomcp_types::Source;
/// Whether an ID is all digits, which only the query endpoint reads as a record key.
pub(super) fn keyed(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}
/// The address that serves the record stored under an ID.
pub(super) fn url(id: &str) -> String {
    if keyed(id) {
        format!("https://mychem.info/v1/query?q=_id:{id}")
    } else {
        format!("https://mychem.info/v1/chem/{id}")
    }
}
#[cfg(feature = "fetch")]
/// Read the record stored under an all-digit key. MyChem's record endpoint reads such an ID as
/// a PubChem compound number and serves that compound, not the record a search lists under the
/// key, such as an antibody's GtoPdb record keyed by its PubChem substance number. Only the
/// query endpoint reads the key itself.
pub(super) fn get(
    leg: &Leg<'_>,
    id: &str,
    fields: &str,
) -> Result<(super::raw::Hit, biomcp_fetch::ReplyMetadata), RequestError> {
    let q = format!("_id:{id}");
    let received = leg.call(
        &super::SEARCH,
        biomcp_fetch::Input::Params(&[
            ("q", Arg::Text(&q)),
            ("size", Arg::Num(1)),
            ("fields", Arg::Text(fields)),
        ]),
        Read::<super::raw::Page>::json().check(&|page| {
            let keyed = |hit: &crate::raw::Field<super::raw::Hit>| {
                hit.as_ref().is_some_and(|hit| hit.id == id)
            };
            if page.hits.len() <= 1 && page.hits.iter().all(keyed) {
                Ok(())
            } else {
                Err(biomcp_decode::BadReply)
            }
        }),
    )?;
    let hit = received.value.hits.into_iter().next();
    let hit = hit.and_then(crate::raw::Field::value).ok_or_else(|| {
        RequestError::from(biomcp_fetch::SourceError {
            source: Source::Mychem,
            reason: biomcp_types::Reason::NotFound,
            status: Some(200),
            tls_cause: None,
            retry_after: None,
        })
    })?;
    Ok((hit, received.meta))
}
