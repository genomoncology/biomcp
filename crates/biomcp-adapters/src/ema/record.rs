//! EMA's public conversion: the downloaded medicines file as BioData's authorization records.
use biodata::{AuthorizationDateRole, AuthorizationEvent, DrugIdentity};
use serde_json::Value;

/// One EMA medicine's authorization as BioData records: its identity, its authorization event
/// (status, opinion, dates, indication and holder) and the captions of the event's date roles.
pub type Authorization = (
    DrugIdentity,
    AuthorizationEvent,
    Box<[AuthorizationDateRole]>,
);

/// Turn EMA's downloaded medicines file (the JSON report `medicines-output-medicines_json-report_en.json`,
/// its `data` rows under its `meta` block) into each medicine's authorization, in the file's
/// order, with no network, mapped as BioMCP's regulatory section maps an EMA row. The referral
/// decision BioMCP adds from EMA's separate referrals file is not part of it. A file without
/// rows, a row the medicine shape cannot read, a repeated product number, or a row count that
/// differs from the file's own total is refused, as BioMCP's download refuses it.
pub fn to_authorizations(file: &[u8]) -> Result<Vec<Authorization>, crate::ConvertError> {
    let document: Value = crate::convert::json(file)?;
    let meta = document
        .get("meta")
        .filter(|meta| meta.is_object())
        .ok_or(crate::ConvertError::Decode)?;
    let rows = document
        .get("data")
        .and_then(Value::as_array)
        .filter(|rows| !rows.is_empty())
        .ok_or(crate::ConvertError::Decode)?;
    let mut seen = std::collections::BTreeSet::new();
    rows.iter()
        .map(|row| {
            let mut object = row.as_object().ok_or(crate::ConvertError::Decode)?.clone();
            if object.insert("_bundle_meta".into(), meta.clone()).is_some() {
                return Err(crate::ConvertError::Decode);
            }
            let medicine: super::raw::Medicine = serde_json::from_value(Value::Object(object))
                .map_err(|_| crate::ConvertError::Record)?;
            if medicine.meta.total_records != rows.len()
                || !seen.insert(medicine.id.to_string().to_ascii_lowercase())
            {
                return Err(crate::ConvertError::Record);
            }
            let mut problems = crate::mapped::Problems {
                source: biomcp_types::Source::Ema,
                record: Some(medicine.record.clone()),
                list: Vec::new(),
            };
            let event = super::map::event(&medicine, &mut problems);
            let roles = super::map::date_roles(&medicine, &mut problems, &event);
            let identity = super::map::header(&medicine, &mut problems).identity;
            Ok((identity, event, roles))
        })
        .collect()
}
