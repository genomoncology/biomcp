//! Product summaries retain presentation-level differences and the reference identity evidence.
pub use biodata::{PurpleBookDesignationCount, PurpleBookProduct, PurpleBookReference};
use serde::{Deserialize, Serialize};

/// One complete roster of matching applications from the active FDA release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugPurpleBookProducts {
    /// FDA release month.
    pub release_month: biodata::SourceReleaseDate,
    /// Number of matching applications.
    pub total: u64,
    /// Reference names and application evidence shared by this roster.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub references: Box<[PurpleBookReference]>,
    /// Products in BLA order.
    #[serde(default)]
    pub items: Box<[PurpleBookProduct]>,
}

impl crate::ResponseBody for DrugPurpleBookProducts {
    const SCHEMA: &'static str = "biomcp.drug-purple-book-products/2";
    type Query = super::DrugSearch;
}
