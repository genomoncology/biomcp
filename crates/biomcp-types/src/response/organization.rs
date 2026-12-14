//! Organization rows hold the shared organization record without inventing an identity.
use serde::{Deserialize, Serialize};
/// One NCI organization search row and the trial search BioMCP offers for its exact name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Organization {
    /// Published organization details; names are not unique and counts cover every status.
    #[serde(flatten)]
    pub organization: biodata::TrialOrganization,
    /// Search trials at this exact organization name; names may identify several locations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<crate::Step>,
}
/// Local page of a complete bounded source observation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrganizationPage {
    /// Published organizations in source order, with optional source details.
    #[serde(default)]
    pub items: Box<[Organization]>,
}
impl crate::ResponseBody for OrganizationPage {
    const SCHEMA: &'static str = "biomcp.organization-page/7";
    type Query = crate::OrganizationSearch;
}
