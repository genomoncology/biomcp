//! Reading the registry's enrollment and the reason a study stopped.
use super::Problems;
use crate::raw::Field;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Enrollment {
    count: Option<Field<u64>>,
    #[serde(rename = "type")]
    kind: Option<Field<Box<str>>>,
}
impl Enrollment {
    /// A qualifier without a count says nothing, so the count is required. A qualifier other
    /// than actual or estimated is kept as published.
    pub(super) fn mapped(self, problems: &mut Problems) -> Option<biodata::TrialEnrollment> {
        let count = problems.required_field("enrollmentInfo.count", self.count)?;
        let (kind, unlisted_kind) = super::listed("enrollmentInfo.type", self.kind, problems);
        Some({
            let mut record = biodata::TrialEnrollment::new(count);
            record.kind = kind;
            record.unlisted_kind = unlisted_kind;
            record
        })
    }
}
/// The registry escapes this plain sentence as Markdown; readers get the sentence.
pub(in crate::ctgov) fn why_stopped(
    value: Option<Field<Box<str>>>,
    problems: &mut Problems,
) -> Option<Box<str>> {
    let escaped = problems.field("whyStopped", value)?;
    let plain = crate::source_text::unescape_markdown(&escaped);
    problems
        .text("whyStopped", Some(plain.as_ref()))
        .map(|text| text.as_str().into())
}
