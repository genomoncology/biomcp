//! Cellosaurus release information as BioData's release record.
use biodata::SourceRelease;
use biomcp_types::Source;
use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub(super) struct ReleaseReply {
    #[serde(rename = "Cellosaurus")]
    pub data: ReleaseData,
}
#[derive(Debug, Deserialize)]
pub(super) struct ReleaseData {
    pub header: ReleaseHeader,
}
#[derive(Debug, Deserialize)]
pub(super) struct ReleaseHeader {
    pub release: Release,
}
#[derive(Debug, Deserialize)]
pub(super) struct Release {
    pub version: Option<crate::raw::Field<biodata::Text>>,
    pub updated: Option<crate::raw::Field<crate::source_date::InputDate>>,
}
/// The release record and the required fields Cellosaurus left out or sent malformed.
pub(super) fn release(reply: ReleaseReply) -> crate::Mapped<SourceRelease> {
    let release = reply.data.header.release;
    let mut problems = crate::mapped::Problems {
        source: Source::Cellosaurus,
        record: None,
        list: Vec::new(),
    };
    let value = {
        let mut record = SourceRelease::default();
        record.version = problems.required_field("release.version", release.version);
        record.updated = problems
            .required_field("release.updated", release.updated)
            .map(Into::into);
        record
    };
    crate::Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: problems.list,
    }
}
/// Turn a saved Cellosaurus `/release-info?format=json` reply into BioData's release record, with
/// no network. BioMCP reads every cell line reply's release the same way.
pub fn to_release(reply: &[u8]) -> Result<SourceRelease, crate::ConvertError> {
    Ok(release(crate::convert::json(reply)?).value)
}
