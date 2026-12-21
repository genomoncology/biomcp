//! Native summary documents preserve independently valid source fields.
use crate::native_text::NativeText;
use crate::{mapped::Problems, raw::Field};
use biodata::{
    AssertionCondition, AssertionDetail, AssertionKind, Attribution, ClassificationType, Text,
    VariantAssertion, VariantRef,
};
use biomcp_decode::BadReply;
use biomcp_types::Source;
use serde::Deserialize;
#[derive(Deserialize)]
pub(super) struct ReplyBody {
    pub data: Option<Vec<Field<Record>>>,
    status: Status,
}
#[derive(Deserialize)]
struct Status {
    code: u16,
    name: String,
    msg: Option<String>,
}
impl ReplyBody {
    /// A page of records, or the repository's own no-records answer; anything else is no reply.
    pub(super) fn answered(&self) -> Result<(), BadReply> {
        match self.status.code {
            200 if self.data.is_some() => Ok(()),
            404 if self.status.name == "Not Found"
                && self.status.msg.as_deref() == Some("No records were found for given query")
                && self.data.as_ref().is_none_or(Vec::is_empty) =>
            {
                Ok(())
            }
            _ => Err(BadReply),
        }
    }
}
#[cfg(feature = "fetch")]
impl biomcp_fetch::Reply for ReplyBody {
    fn check(&self) -> Result<(), BadReply> {
        self.answered()
    }
    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        if status == self.status.code {
            self.check()
        } else {
            Err(BadReply)
        }
    }
}
#[derive(Deserialize)]
pub(super) struct Record {
    #[serde(rename = "caId")]
    pub ca_id: String,
    #[serde(rename = "PCERDocID")]
    pub id: Option<String>,
    #[serde(rename = "docVersion")]
    pub version: String,
    classification: Option<Field<NativeText>>,
    pub uuid: Option<Field<String>>,
    condition: Option<Field<NativeText>>,
    #[serde(rename = "mondoId")]
    mondo: Option<Field<biodata::Curie>>,
    ep: Option<Field<NativeText>>,
    gene: Option<Field<Text>>,
    #[serde(rename = "metCodes")]
    criteria: Option<Field<Vec<Field<Text>>>>,
    #[serde(rename = "unMetCodes")]
    unmet: Option<Field<Vec<Field<NativeText>>>>,
    #[serde(rename = "summaryDesc")]
    summary: Option<Field<NativeText>>,
    #[serde(rename = "approvedDate")]
    approved: Option<Field<crate::source_date::InputDate>>,
    #[serde(rename = "publishedDate")]
    published: Option<Field<crate::source_date::InputDate>>,
    #[serde(rename = "versionsList")]
    pub versions: Option<Field<Vec<Field<Text>>>>,
}
impl Record {
    #[cfg(feature = "fetch")]
    pub(super) fn matches(&self, caid: &str) -> bool {
        self.ca_id == caid
            && self.ca_id.parse::<biodata::VariantId>().is_ok()
            && self.id.as_ref().is_none_or(|id| !id.trim().is_empty())
            && !self.version.trim().is_empty()
    }
    pub(super) fn map(mut self, caid: &str, cx: &mut Problems) -> Option<VariantAssertion> {
        cx.record = cx.text("PCERDocID", self.id.as_deref());
        let id = cx.record.clone();
        let version = cx.text("docVersion", Some(&self.version))?;
        let allele = cx.optional("caId", Some(self.ca_id.parse::<biodata::VariantId>()))?;
        if self.ca_id != caid {
            cx.required::<()>("caId", None);
            return None;
        }
        let uuid = cx.field("uuid", self.uuid.take());
        let url = id.as_ref().and(uuid.as_deref()).and_then(|uuid| {
            cx.text(
                "uuid",
                Some(&format!(
                    "https://erepo.clinicalgenome.org/evrepo/ui/classification/{uuid}?version={}",
                    self.version
                )),
            )
        });
        let attribution = {
            let mut record = Attribution::new(Source::Erepo.text());
            record.record = id;
            record.version = Some(version);
            record.submitter = cx.source_field("ep", self.ep.take());
            record.url = url;
            record
        };
        let conditions = self.conditions(cx);
        let detail = {
            let mut record = AssertionDetail::default();
            record.conditions = conditions;
            record.summary = cx.source_field("summaryDesc", self.summary);
            record.unmet_criteria = cx
                .fields("unMetCodes", self.unmet)
                .into_vec()
                .into_iter()
                .map(Into::into)
                .collect();
            record.published = cx.field("publishedDate", self.published).map(Into::into);
            record.approved = cx.field("approvedDate", self.approved).map(Into::into);
            record.versions = cx.fields("versionsList", self.versions);
            record
        };
        let classification = cx.source_field("classification", self.classification);
        let mut row = match classification {
            Some(label) => crate::assertion::row(
                AssertionKind::Erepo,
                ClassificationType::Germline,
                label,
                attribution,
                VariantRef::allele(allele),
                detail,
                None,
            ),
            None => crate::assertion::missing(
                AssertionKind::Erepo,
                ClassificationType::Germline,
                attribution,
                detail,
            ),
        };
        let criteria = cx.fields("metCodes", self.criteria);
        let gene = cx.field("gene", self.gene).and_then(|label| {
            cx.optional(
                "gene",
                Some(biodata::SourceGeneRef::new(label, None, None, None)),
            )
        });
        if let Some(statement) = &mut row.statement {
            statement.criteria = criteria;
            statement.gene_context = gene;
        } else if let Some(detail) = &mut row.detail {
            detail.met_criteria = criteria;
            detail.gene_context = gene;
        }
        Some(row)
    }
    fn conditions(&mut self, cx: &mut Problems) -> Box<[AssertionCondition]> {
        let condition = {
            let mut record = AssertionCondition::default();
            record.id = cx.field("mondoId", self.mondo.take());
            record.label = cx.source_field("condition", self.condition.take());
            record
        };
        if condition.id.is_some() || condition.label.is_some() {
            vec![condition].into()
        } else {
            Box::default()
        }
    }
}
