use biodata::License;
use biodata::{NctId, Pmid, Text, TrialDocument, TrialReference, TrialUploadTime};

use crate::{mapped::Problems, raw::Field};
use serde::Deserialize;
#[derive(Deserialize)]
pub(super) struct References {
    pub(super) references: Option<Field<Vec<Field<Reference>>>>,
}
#[derive(Deserialize)]
pub(super) struct Reference {
    pmid: Option<Field<Pmid>>,
    #[serde(rename = "type")]
    kind: Option<Field<Box<str>>>,
    citation: Option<Field<Box<str>>>,
}
impl Reference {
    pub(super) fn mapped(self, problems: &mut Problems) -> TrialReference {
        let (kind, unlisted_kind) = super::listed("references.kind", self.kind, problems);
        {
            let mut record = TrialReference::default();
            record.pmid = problems.field("references.pmid", self.pmid);
            record.kind = kind;
            record.unlisted_kind = unlisted_kind;
            record.citation = problems.required_native_text("references.citation", self.citation);
            record
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Documents {
    large_document_module: Option<Field<LargeDocuments>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LargeDocuments {
    large_docs: Option<Field<Vec<Field<Document>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    filename: Option<Field<Box<str>>>,
    type_abbrev: Option<Field<Box<str>>>,
    label: Option<Field<Box<str>>>,
    date: Option<Field<crate::source_date::InputDate>>,
    upload_date: Option<Field<TrialUploadTime>>,
    size: Option<Field<u64>>,
    has_protocol: Option<Field<bool>>,
    has_sap: Option<Field<bool>>,
    has_icf: Option<Field<bool>>,
}
impl References {
    pub(super) fn rows(
        self,
        problems: &mut Problems,
        refusals: &mut crate::Refusal,
    ) -> Box<[TrialReference]> {
        super::super::refusals::records(problems, refusals, "references", self.references)
            .into_vec()
            .into_iter()
            .map(|v| v.mapped(problems))
            .collect()
    }
}
impl Documents {
    pub(super) fn mapped(
        self,
        id: NctId,
        problems: &mut Problems,
        refusals: &mut crate::Refusal,
    ) -> Box<[TrialDocument]> {
        problems
            .field("largeDocumentModule", self.large_document_module)
            .map_or_else(Box::default, |m| {
                super::super::refusals::records(problems, refusals, "largeDocs", m.large_docs)
            })
            .into_vec()
            .into_iter()
            .filter_map(|d| d.mapped(id, problems, refusals))
            .collect()
    }
}
impl Document {
    fn mapped(
        self,
        id: NctId,
        problems: &mut Problems,
        refusals: &mut crate::Refusal,
    ) -> Option<TrialDocument> {
        let Some(name) = problems.required_checked_native_text("largeDocs.filename", self.filename)
        else {
            *refusals = crate::Refusal::Refused;
            return None;
        };
        let Some(name) = problems.optional(
            "largeDocs.filename",
            Some(if filename(&name) {
                Text::new(&name).map_err(|_| ())
            } else {
                Err(())
            }),
        ) else {
            *refusals = crate::Refusal::Refused;
            return None;
        };
        // Only the validated source manifest supplies the filename.
        let id = id.to_string();
        let suffix = id.get(9..).unwrap_or_default();
        let Some(url) = problems.optional(
            "largeDocs.filename",
            Some(Text::new(&format!(
                "{}/large-docs/{suffix}/{id}/{name}",
                super::super::DOCUMENT_ORIGIN
            ))),
        ) else {
            *refusals = crate::Refusal::Refused;
            return None;
        };
        Some({
            let mut record = TrialDocument::new(name, url, License::Other);
            record.kind =
                problems.required_checked_native_text("largeDocs.typeAbbrev", self.type_abbrev);
            record.label = problems.native_text("largeDocs.label", self.label);
            record.date = problems.field("largeDocs.date", self.date).map(Into::into);
            record.uploaded = problems.field("largeDocs.uploadDate", self.upload_date);
            record.size = problems.field("largeDocs.size", self.size);
            record.has_protocol = problems.field("largeDocs.hasProtocol", self.has_protocol);
            record.has_sap = problems.field("largeDocs.hasSap", self.has_sap);
            record.has_icf = problems.field("largeDocs.hasIcf", self.has_icf);
            record
        })
    }
}

fn filename(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && !value.starts_with('.')
        && value.ends_with(".pdf")
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
}
