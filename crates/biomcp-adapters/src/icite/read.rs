//! Request bounded iCite metadata batches and retain only the named identities.
use super::{BATCH_LIMIT, FIELDS, PUBS, Publication, Raw, References, Row};
use crate::raw::Field;
use biodata::Pmid;
use biomcp_fetch::{Arg, Input, Leg, Read, Reply, RequestError};
use biomcp_types::Source;

/// Request one documented metadata batch, joining only requested identities.
pub fn publications(
    leg: &Leg<'_>,
    ids: &[Pmid],
) -> Result<crate::Mapped<Vec<Publication>>, RequestError> {
    request::<Raw>(leg, ids)
}
/// Request metadata while observing the native reference selection.
pub fn references(
    leg: &Leg<'_>,
    ids: &[Pmid],
) -> Result<crate::Mapped<Vec<Publication>>, RequestError> {
    request::<References>(leg, ids)
}
fn request<T: Reply + Into<Raw> + serde::de::DeserializeOwned>(
    leg: &Leg<'_>,
    ids: &[Pmid],
) -> Result<crate::Mapped<Vec<Publication>>, RequestError> {
    if ids.is_empty() || ids.len() > BATCH_LIMIT {
        return Err(biomcp_fetch::bad_reply(Source::Icite, Some(200)));
    }
    let names: Vec<_> = ids
        .iter()
        .map(|id| id.to_string().into_boxed_str())
        .collect();
    let raw: Raw = leg
        .call(
            &PUBS,
            Input::Params(&[
                ("pmids", Arg::Ids(&names)),
                ("legacy", Arg::Text("false")),
                ("fl", Arg::Text(FIELDS)),
            ]),
            Read::<T>::json(),
        )?
        .value
        .into();
    if raw
        .data
        .iter()
        .filter_map(Field::as_ref)
        .any(|r| !ids.contains(&r.pmid.0))
    {
        return Err(biomcp_fetch::bad_reply(Source::Icite, Some(200)));
    }
    let mut p = crate::mapped::Problems {
        source: Source::Icite,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let value = raw
        .data
        .into_iter()
        .filter_map(|r| match p.required("pmid", r.value()) {
            Some(row) => Some(row),
            None => {
                refusals = crate::Refusal::Refused;
                None
            }
        })
        .map(Row::map)
        .collect();
    Ok(crate::Mapped {
        refusals,
        value,
        problems: p.list,
    })
}
