//! Check exact recall identities before admitting openFDA replies.
use super::{ENFORCEMENT, RECALL, counts, endpoint, map, raw};
use biodata::{DeviceRecall, DeviceRecallNumber};
use biomcp_fetch::{Arg, Input, Leg, Read, RequestError};
use biomcp_types::{Problem, Source};
use raw::Identity;

/// An exact lookup failure retains its conflicting identity field.
#[derive(Debug)]
pub struct Failure {
    /// Source or local request failure.
    pub error: RequestError,
    /// Wrong returned recall identity; never admitted to the cache.
    pub identity_field: Option<&'static str>,
}
/// Read exactly the named records; another identity fails before the cache admits it.
pub(super) fn batch<T: Identity + crate::openfda::Item>(
    leg: &Leg<'_>,
    path: &'static str,
    field: &'static str,
    ids: &[DeviceRecallNumber],
) -> Result<Vec<T>, Failure> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let names: Vec<_> = ids.iter().map(|id| format!("\"{id}\"")).collect();
    let selector = match names.as_slice() {
        [name] => format!("{field}.exact:{name}"),
        names => format!("{field}.exact:({})", names.join(" OR ")),
    };
    let limit = ids.len() as u32;
    let identity = |reply: &raw::Response<T>| !matches!(reply,raw::Response::Page {results,..} if results.iter().any(|r|!ids.contains(r.id())));
    let reply = leg
        .call(
            &endpoint(path),
            Input::Params(&[
                ("search", Arg::Text(&selector)),
                ("limit", Arg::Num(limit.into())),
                ("skip", Arg::Num(0)),
            ]),
            Read::<raw::Response<T>>::json()
                .check(&|reply| counts(reply, 0, limit, true))
                .cache_if(&identity),
        )
        .map(|received| received.value)
        .map_err(|error| Failure {
            error,
            identity_field: None,
        })?;
    if !identity(&reply) {
        return Err(Failure {
            error: biomcp_fetch::SourceError {
                source: Source::FdaDeviceRecall,
                reason: biomcp_types::Reason::BadReply,
                status: Some(200),
                tls_cause: None,
                retry_after: None,
            }
            .into(),
            identity_field: Some(field),
        });
    }
    Ok(match reply {
        raw::Response::Page { results, .. } => results,
        raw::Response::Absent { .. } => Vec::new(),
    })
}
fn exact<T: Identity + crate::openfda::Item>(
    leg: &Leg<'_>,
    path: &'static str,
    field: &'static str,
    id: &DeviceRecallNumber,
) -> Result<Option<T>, Failure> {
    batch(leg, path, field, std::slice::from_ref(id)).map(|rows| rows.into_iter().next())
}
/// Get only the selected native product recall record.
pub fn get(
    leg: &Leg<'_>,
    id: &DeviceRecallNumber,
) -> Result<Option<crate::mapped::Mapped<DeviceRecall>>, Failure> {
    exact::<raw::Record>(leg, RECALL, "product_res_number", id).map(|row| row.map(map::mapped))
}
/// One exact enforcement lookup adds its native classification and seriousness fields to the card.
pub fn enforcement(
    leg: &Leg<'_>,
    id: &DeviceRecallNumber,
    card: &mut DeviceRecall,
) -> Result<Vec<Problem>, Failure> {
    exact::<raw::Enforcement>(leg, ENFORCEMENT, "recall_number", id)
        .map(|row| row.map_or_else(Vec::new, |row| map::enforcement(row, card)))
}

/// Read an exact enforcement record as a card when its recall record is missing.
pub fn enforcement_only(
    leg: &Leg<'_>,
    id: &DeviceRecallNumber,
) -> Result<Option<crate::mapped::Mapped<DeviceRecall>>, Failure> {
    exact::<raw::Enforcement>(leg, ENFORCEMENT, "recall_number", id)
        .map(|row| row.map(map::enforcement_card))
}
