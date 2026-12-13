//! The paper record supplies a link, never credentials for the publisher.

use crate::{mapped::Problems, native_text::NativeText, raw::Field};
use biodata::{AuthorPaperAccess, License, Text};
use serde::Deserialize;
/// Source PDF-link fields with absence preserved.
#[derive(Debug, Deserialize)]
#[serde(from = "RawRecord")]
pub struct PdfRecord {
    /// The paper's access record when it holds a usable link; BioData keeps one record for
    /// Semantic Scholar's `openAccessPdf`, shared with author paper details.
    pub open_access_pdf: Option<AuthorPaperAccess>,
    /// Rejected source access metadata.
    pub problems: Vec<biomcp_types::Problem>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRecord {
    open_access_pdf: Option<Field<RawLink>>,
}
#[derive(Deserialize)]
struct RawLink {
    url: String,
    status: Option<Field<Text>>,
    license: Option<Field<Text>>,
    disclaimer: Option<Field<NativeText>>,
}
impl From<RawRecord> for PdfRecord {
    fn from(raw: RawRecord) -> Self {
        let mut p = Problems {
            source: biomcp_types::Source::SemanticScholar,
            record: None,
            list: Vec::new(),
        };
        let open_access_pdf = p
            .field("open_access_pdf", raw.open_access_pdf)
            .and_then(|link| {
                // The access category and license stay as written, so a new one keeps the link.
                let status = p.required_field("open_access_pdf.status", link.status);
                let malformed_license = matches!(link.license, Some(Field::Invalid(_)));
                let license = p.field("open_access_pdf.license", link.license);
                let disclaimer = p.source_field("open_access_pdf.disclaimer", link.disclaimer);
                if malformed_license || link.url.trim().is_empty() {
                    return None;
                }
                let url = p.optional("open_access_pdf.url", Some(Text::new(&link.url)))?;
                Some({
                    let mut record = AuthorPaperAccess::default();
                    record.url = Some(url);
                    record.status = status;
                    record.license = license;
                    record.disclaimer = disclaimer;
                    record
                })
            });
        Self {
            open_access_pdf,
            problems: p.list,
        }
    }
}
/// BioMCP's reading of a license label; `None` when the label is absent or not one it
/// recognizes, which asserts no reuse rights. The label itself stays as written.
pub fn recognized_license(label: Option<&str>) -> Option<License> {
    match label?.to_ascii_uppercase().as_str() {
        "CCBY" | "CC-BY" => Some(License::CcBy),
        "CCBYNC" | "CC-BY-NC" => Some(License::CcByNc),
        "CCBYSA" | "CC-BY-SA" => Some(License::CcBySa),
        "CCBYNCSA" | "CC-BY-NC-SA" => Some(License::CcByNcSa),
        "CCBYND" | "CC-BY-ND" => Some(License::CcByNd),
        "CCBYNCND" | "CC-BY-NC-ND" => Some(License::CcByNcNd),
        "CC0" => Some(License::Cc0),
        _ => None,
    }
}
/// Turn a saved Semantic Scholar paper reply (field `openAccessPdf`) into its BioData paper
/// access record, with no network; `None` when the paper has no usable link.
pub fn to_pdf_link(reply: &[u8]) -> Result<Option<AuthorPaperAccess>, crate::ConvertError> {
    let record: PdfRecord = crate::convert::json(reply)?;
    Ok(record.open_access_pdf)
}
fetch! {
use biomcp_fetch::Input;
use biomcp_fetch::{Arg, BadReply, Leg, Reply, RequestError};
use biomcp_types::ArticleInput;
impl Reply for PdfRecord {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
/// Read only the open-access PDF fields using the shared paper path and API quota.
pub fn pdf(leg: &Leg<'_>, input: &ArticleInput) -> Result<PdfRecord, RequestError> {
    leg.call(
        &super::paper_endpoint(input)?,
        Input::Params(&[("fields", Arg::Text("openAccessPdf"))]),
        biomcp_fetch::Read::json(),
    )
    .map(|received| received.value)
}

/// Credential-free publisher declaration, distinct from the optional-key API.
pub static PUBLISHER: biomcp_fetch::SourceSpec = biomcp_fetch::SourceSpec {
    destinations: biomcp_fetch::Destinations::PublisherPdf,
    user_agent: None,
    source: biomcp_types::Source::SemanticScholar,
    terms: biomcp_fetch::Terms {
        name: "Publisher PDF; article-specific source license",
        url: "https://api.semanticscholar.org/api-docs/graph#tag/Paper-Data",
        usage: biomcp_types::Use::PerRecord,
    },
    base: "",
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::PUBLISHER_PDF,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};
}
