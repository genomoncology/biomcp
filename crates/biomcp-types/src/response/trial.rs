use serde::{Deserialize, Serialize};
/// Registry page preserving source order and source processing time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialPage {
    /// Native study headers in registry order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Box<[crate::TrialHeader]>", extend("default" = [])))]
    pub items: Option<Box<[crate::TrialHeader]>>,
    /// Registry's source processing timestamp, independently of retrieval time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Unresolved gene identity, without a registry request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gene_resolution: Option<crate::GeneResolution>,
    /// Exact condition identity and source-provided mapping, absent for literal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_resolution: Option<crate::TrialConditionResolution>,
    /// With --site-count, in place of rows: facilities in the most matched trials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_counts: Option<TrialSiteCounts>,
    /// Publisher attribution.
    pub attribution: String,
}

/// Facilities counted across the matched trials read, each name exactly as the registry
/// writes it with its city and country; different spellings of one facility stay apart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialSiteCounts {
    /// Registry total of matched trials.
    pub trials_matched: u64,
    /// Number of trial records read across the returned registry pages.
    pub trials_read: u64,
    /// Distinct facility, city and country rows among the trials read.
    pub facilities_total: u64,
    /// Facilities by number of trials, most first, then by name.
    pub facilities: Box<[TrialSiteCount]>,
}

/// One registered facility and the number of trials read that list it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = site_count_fields))]
pub struct TrialSiteCount {
    /// The registry's facility name, city and country for the site; a counted site always
    /// names its facility.
    #[serde(flatten)]
    pub site: biodata::TrialLocation,
    /// Trials read that list this site.
    pub trials: u64,
}

/// A counted site fills only the facility, city and country, and always the facility, so the
/// schema offers only those of the registry's site fields, with the facility required.
#[cfg(feature = "schema")]
fn site_count_fields(schema: &mut schemars::Schema) {
    const FILLED: [&str; 4] = ["facility", "city", "country", "trials"];
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(|properties| properties.as_object_mut())
    {
        properties.retain(|name, _| FILLED.contains(&name.as_str()));
        properties.insert(
            "facility".into(),
            schemars::json_schema!({
                "description": "Facility name as registered; a counted site always names one.",
                "type": "string"
            })
            .to_value(),
        );
    }
    if let Some(required) = schema
        .get_mut("required")
        .and_then(|required| required.as_array_mut())
    {
        required.retain(|name| name.as_str().is_some_and(|name| FILLED.contains(&name)));
        if !required.iter().any(|name| name == "facility") {
            required.insert(0, "facility".into());
        }
    }
}
impl super::ResponseBody for TrialPage {
    const SCHEMA: &'static str = "biomcp.trial-page/21";
    type Query = crate::TrialSearch;
}

/// One exact source request parameter, in canonical name order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialParameter {
    /// Native parameter name.
    pub name: String,
    /// Exact unencoded parameter value.
    pub value: String,
}
