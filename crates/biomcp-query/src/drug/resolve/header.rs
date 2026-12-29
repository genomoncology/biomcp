//! The drug header of a reply and the name resolution it carries.
use crate::Outcome;
use biomcp_types::{DrugHeader, DrugNameResolution, ReplyData};

pub(super) fn annotate(body: &mut ReplyData, resolution: DrugNameResolution) -> bool {
    let Some(header) = header_mut(body) else {
        return false;
    };
    header.name_resolution = Some(resolution);
    true
}

/// The name resolution on a reply's drug header, when it has one.
pub(in crate::drug) fn header_name_resolution(
    out: &mut Outcome,
) -> Option<&mut DrugNameResolution> {
    header_mut(&mut out.body)?.name_resolution.as_mut()
}

pub(in crate::drug) fn header_mut(body: &mut ReplyData) -> Option<&mut DrugHeader> {
    Some(match body {
        ReplyData::DrugCard {
            body: Some(body), ..
        } => &mut body.header,
        ReplyData::DrugApprovals {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugLabel {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugRegulatory {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugTargets {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugIndications {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugCivic {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugEssentialMedicines {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugInteractions {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugXrefs {
            body: Some(body), ..
        } => &mut body.identity,
        _ => return None,
    })
}
