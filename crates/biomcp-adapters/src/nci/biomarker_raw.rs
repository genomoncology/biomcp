//! Complete native biomarker observations reject cut collections and source errors.
use crate::native_text::NativeText;
use crate::raw::Field;
use biodata::{NcitId, Text};
use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub(super) struct Page {
    pub total: u64,
    error: Option<serde::de::IgnoredAny>,
    pub data: Vec<Biomarker>,
}
impl Page {
    /// A page is whole when it carries no error, every counted row, and codes on each row.
    pub(super) fn complete(&self) -> bool {
        self.error.is_none()
            && self.total == self.data.len() as u64
            && self.data.iter().all(|row| !row.codes.is_empty())
    }
}
#[cfg(feature = "fetch")]
impl biomcp_fetch::Reply for Page {
    fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
        if self.complete() {
            Ok(())
        } else {
            Err(biomcp_fetch::BadReply)
        }
    }
}
#[derive(Debug, Deserialize)]
pub(super) struct Biomarker {
    pub name: Option<Field<NativeText>>,
    pub codes: Box<[NcitId]>,
    pub r#type: Option<Field<Vec<Field<Text>>>>,
    pub count: Option<Field<u64>>,
    pub parent_ids: Option<Field<Vec<Field<NcitId>>>>,
    pub ancestor_ids: Option<Field<Vec<Field<NcitId>>>>,
    pub synonyms: Option<Field<Vec<Field<NativeText>>>>,
    pub eligibility_criterion: Option<Field<Vec<Field<Text>>>>,
}
