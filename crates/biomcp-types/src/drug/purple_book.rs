//! FDA Purple Book rows keep the agency's designation at presentation level.
pub use biodata::{PurpleBookLicense, PurpleBookPresentation};
use serde::{Deserialize, Serialize};
/// Paged presentations from one release, including the date on a zero-match search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugPurpleBookPage {
    /// FDA release month, not the download or import date.
    pub release_month: biodata::SourceReleaseDate,
    /// Number of matching presentation rows.
    pub total: u64,
    /// FDA rows in BLA and product number order.
    #[serde(default)]
    pub items: Box<[PurpleBookPresentation]>,
}

impl crate::ResponseBody for DrugPurpleBookPage {
    const SCHEMA: &'static str = "biomcp.drug-purple-book-page/2";
    type Query = super::DrugSearch;
}
