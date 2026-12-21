//! Local-bundle EMA medicine metadata needed to locate on-demand documents.
use super::{exact, fields, map};
use biodata::{Attribution, AuthorizationEvent, DrugId, Text};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::DrugHeader;

/// Local-bundle medicine metadata needed to locate on-demand EMA documents.
#[derive(Clone, Debug)]
pub struct MedicineRecord {
    /// Medicine identity header from the local EMA bundle (carries `url`).
    pub header: DrugHeader,
    /// Authorisation status, opinion kind and revision number from the local bundle.
    pub authorization: AuthorizationEvent,
}

impl MedicineRecord {
    /// EMA medicine page URL stated in the local bundle.
    pub fn medicine_url(&self) -> Option<&Text> {
        self.header.url.as_ref()
    }

    /// Medicine authorisation status (such as `Authorised`, `Opinion`, `Refused`, `Withdrawn`).
    pub fn medicine_status(&self) -> Option<&Text> {
        self.authorization.status.as_ref()
    }

    /// Opinion status (such as `Positive` or `Negative`), when stated.
    pub fn opinion_status(&self) -> Option<&Text> {
        self.authorization.kind.as_ref()
    }

    /// Product information revision number, when stated.
    pub fn revision_number(&self) -> Option<&Text> {
        self.authorization.attribution.version.as_ref()
    }
}

/// Exact native EMA medicine metadata from the local bundle, without fetching any web page.
pub fn medicine(
    leg: &Leg<'_>,
    id: &DrugId,
) -> Result<crate::Mapped<Option<MedicineRecord>>, RequestError> {
    let mut problems = fields(Some(id));
    let value = exact(leg, id)?.as_ref().map(|row| {
        let field = |name: &str, problems: &mut crate::mapped::Problems| {
            problems.optional(
                name,
                row.field(name)
                    .map(|value| value.and_then(crate::mapped::source_text)),
            )
        };
        let header = map::header(row, &mut problems);
        let medicine_status = field("medicine_status", &mut problems);
        let opinion_status = field("opinion_status", &mut problems);
        let revision_number = field("revision_number", &mut problems);
        let mut attribution = Attribution::new(row.source.clone());
        attribution.record = Some(row.record.clone());
        attribution.version = revision_number;
        attribution.url = header.url.clone();
        let mut authorization = AuthorizationEvent::new(row.id.clone(), attribution);
        authorization.status = medicine_status;
        authorization.kind = opinion_status;
        MedicineRecord {
            header,
            authorization,
        }
    });
    Ok(crate::Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: problems.list,
    })
}
