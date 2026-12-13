//! NCI trial cards hold BioData trial records; BioMCP adds the site match, previews and paging.
use crate::{NctId, TrialGet, TrialSearch};
use serde::{Deserialize, Serialize};
/// NCI trial card without registry status or phase coercion.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = nci_fills))]
pub struct NciTrial {
    /// Registry identity and native protocol values.
    #[serde(flatten)]
    pub protocol: biodata::TrialProtocol,
    /// First site with an exact case-insensitive organization name, in source order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_site: Option<biodata::TrialSiteSummary>,
    /// Number of sites with that name, without deduplication; present only for facility searches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matching_sites: Option<u32>,
    /// Entries with the exact searched biomarker code, preserving source order and native fields.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub matched_biomarkers: Box<[biodata::TrialBiomarker]>,
    /// Native short summary: the brief summary's first characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<crate::NciTextPage>,
    /// Publisher-provided disease concepts in source order.
    pub diseases: crate::TrialRecords<biodata::TrialDiseaseRef>,
}
impl NciTrial {
    /// Fields NCI fills only on `get trial`: search requests only its row fields, so search rows
    /// never carry these and search help does not list them.
    pub const GET_ONLY: [&'static str; 8] = [
        "acronym",
        "official_title",
        "primary_purpose",
        "why_stopped",
        "start",
        "completion",
        "study_type",
        "summary",
    ];
}
/// Protocol fields no NCI row fills, so its schemas do not list them. NCI's trial reply has no
/// results flag, enrollment count, results-posted date, primary completion date, last-update
/// date or its qualifiers, and no sponsor (its lead organization is a different role). Its cards
/// carry the brief summary, conditions and interventions as `summary`, `diseases` and the
/// arms section instead.
#[cfg(feature = "schema")]
const NEVER_FILLED: [&str; 11] = [
    "has_results",
    "enrollment",
    "results_first_posted",
    "updated_unlisted_kind",
    "sponsor",
    "primary_completion",
    "updated",
    "updated_kind",
    "brief_summary",
    "conditions",
    "interventions",
];

#[cfg(feature = "schema")]
fn nci_fills(schema: &mut schemars::Schema) {
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(|properties| properties.as_object_mut())
    {
        properties.retain(|name, _| !NEVER_FILLED.contains(&name.as_str()));
        for name in NciTrial::GET_ONLY {
            let Some(description) = properties
                .get_mut(name)
                .and_then(|property| property.get_mut("description"))
            else {
                continue;
            };
            let noted = description
                .as_str()
                .map(|text| format!("{text} {GET_ONLY_NOTE}"));
            if let Some(noted) = noted {
                *description = noted.into();
            }
        }
    }
}
/// What the schema adds to each of `NciTrial::GET_ONLY`.
#[cfg(feature = "schema")]
const GET_ONLY_NOTE: &str = "NCI fills it only on get trial; its search rows leave it out.";
/// NCI search page in native order with native count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialPage {
    /// Source rows, never merged with another provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Box<[NciTrial]>", extend("default" = [])))]
    pub items: Option<Box<[NciTrial]>>,
    /// Exact source parameters, excluding credentials.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub request: Box<[crate::TrialParameter]>,
    /// Exact condition identity and source-provided mapping, absent for literal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_resolution: Option<crate::TrialConditionResolution>,
    /// Publisher attribution.
    pub attribution: Box<str>,
}
impl super::ResponseBody for NciTrialPage {
    const SCHEMA: &'static str = "biomcp.nci-trial-page/17";
    type Query = TrialSearch;
}
/// Independent exact NCI answers in caller order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialCards {
    /// One independent answer per requested identity.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub items: Box<[NciTrialItem]>,
    /// Publisher attribution.
    pub attribution: Box<str>,
}
impl super::ResponseBody for NciTrialCards {
    const SCHEMA: &'static str = "biomcp.nci-trial-cards/15";
    type Query = TrialGet;
}
/// An exact NCI card and its source state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialItem {
    /// Exact caller identity.
    pub input: NctId,
    /// Independent retrieval state.
    pub status: crate::Status,
    /// Native source card, absent after failure or confirmed absence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<NciTrial>,
    /// Original reply retrieval time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched: Option<u64>,
    /// Explicitly requested, source-native sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sections: Option<crate::NciTrialSections>,
    /// Proven sections omitted from this request.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub more: Box<[crate::TrialSection]>,
    /// Requested sections without proven public-tier support.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unsupported_sections: Box<[crate::TrialSection]>,
}
