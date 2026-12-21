use crate::Text;
use biodata::License;
use serde::{Deserialize, Serialize};
/// Semantic Scholar's paper access record with what its license allows. Reading this section
/// never downloads the file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PdfLink {
    /// The provider's link, access category, license label and disclaimer, as written.
    #[serde(flatten)]
    pub access: biodata::AuthorPaperAccess,
    /// The license BioMCP recognizes in `license`; absent when the label is missing or one it
    /// does not recognize, which grants no reuse rights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recognized_license: Option<License>,
    /// What `recognized_license` allows, in plain words from its Creative Commons deed; when none is recognized, that free to read is not free to reuse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_terms: Option<Text>,
}
impl PdfLink {
    /// The publisher's PDF address; the adapter keeps a link only when it has one.
    pub fn url(&self) -> &str {
        self.access.url.as_ref().map_or("", |url| url.as_str())
    }
}
/// Receipt for one file explicitly saved by the caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PdfSaved {
    /// Absolute destination path.
    pub path: Text,
    /// Number of saved bytes.
    pub bytes: u64,
    /// SHA-256 of the saved file.
    pub sha256: Text,
    /// Source-reported metadata.
    #[serde(flatten)]
    pub pdf: PdfLink,
}
/// Result of an explicit publisher PDF download.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticlePdfResult {
    /// Saved receipt or the reason no file was saved.
    pub file: crate::Section<PdfSaved>,
}
impl super::super::ResponseBody for ArticlePdfResult {
    const SCHEMA: &'static str = "biomcp.article-pdf/8";
    type Query = crate::ArticlePdf;
}
