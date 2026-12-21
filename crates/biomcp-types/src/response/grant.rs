//! NIH RePORTER award rows as RePORTER publishes them.
use super::ResponseBody;
use crate::GrantSearch;
use biodata::Grant;
use serde::{Deserialize, Serialize};

#[doc = " NIH RePORTER award rows in RePORTER's order: one per award and fiscal year, plus one per \
    component of a multi-part award. `page.total` counts these rows, not distinct projects."]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GrantPage {
    /// How to read the rows: what the total counts, how to add amounts and how names match.
    pub hint: Box<str>,
    /// Award rows on this page.
    #[serde(default)]
    pub items: Box<[Grant]>,
}

/// The hint every grant page carries.
pub const GRANT_HINT: &str = "page.total counts award rows: one per award and fiscal year, plus \
    one per component of a multi-part award (rows with subproject). A parent's award_amount \
    includes its components, so do not add both. Each investigator name word matches any part \
    of any investigator's name; check investigators[].profile_id and search again with \
    investigator_id (--investigator-id on the command line). RePORTER includes awards from NIH \
    and other agencies.";

impl ResponseBody for GrantPage {
    const SCHEMA: &'static str = "biomcp.grant-page/2";
    type Query = GrantSearch;
}
