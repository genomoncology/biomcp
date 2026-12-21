//! Map native FDA products and submissions without inferring product applicability.
use super::raw::{Application as RawApplication, Product, Submission};
use biodata::{Attribution, AuthorizationDate, AuthorizationEvent};
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::RequestError;
#[cfg(feature = "fetch")]
use biomcp_types::{DrugFdaDocument, DrugFdaSubmission};
use biomcp_types::{DrugFdaIngredient, DrugFdaProduct, DrugFdaProperty};
/// One submission as BioData records: the submission and the application documents it lists,
/// `None` when the submission has no document list and empty when it lists none.
pub type SubmissionRecord = (
    biodata::DrugFdaSubmission,
    Option<Box<[biodata::DrugFdaDocument]>>,
);

impl Product {
    /// Map a native product without associating it with any submission.
    pub(super) fn mapped(&self) -> DrugFdaProduct {
        {
            let mut converted = DrugFdaProduct::new(self.product_number.clone());
            converted.brand_name = self.brand_name.clone();
            converted.active_ingredients = self
                .active_ingredients
                .iter()
                .map(|i| {
                    let mut record = DrugFdaIngredient::default();
                    record.name = i.name.clone();
                    record.strength = i.strength.clone().map(Into::into);
                    record
                })
                .collect();
            converted.dosage_form = self.dosage_form.clone();
            converted.route = self.route.clone();
            converted.marketing_status = self.marketing_status.clone();
            converted.reference_drug = self.reference_drug.clone();
            converted.reference_standard = self.reference_standard.clone();
            converted.te_code = self.te_code.clone();
            converted
        }
    }
}
impl Submission {
    /// The submission and its listed documents as BioData records, owned by their application,
    /// without assigning product applicability.
    pub(super) fn record(
        &self,
        application: &RawApplication,
    ) -> Result<SubmissionRecord, BadReply> {
        let submission = {
            let mut converted = biodata::DrugFdaSubmission::new(
                {
                    let mut record =
                        AuthorizationEvent::new(application.application_number.clone(), {
                            let mut record =
                                Attribution::new("drugsfda".parse().map_err(|_| BadReply)?);
                            record.record = Some(
                                application
                                    .application_number
                                    .to_string()
                                    .parse()
                                    .map_err(|_| BadReply)?,
                            );
                            record.submitter = application.sponsor_name.clone();
                            record
                        });
                    record.status = self.submission_status.clone();
                    record.kind = self.submission_type.clone();
                    record.dates = self
                        .submission_status_date
                        .clone()
                        .map(|date| {
                            Ok(AuthorizationDate::new(
                                "submission_status_date".parse().map_err(|_| BadReply)?,
                                date,
                            ))
                        })
                        .transpose()?
                        .into_iter()
                        .collect();
                    record
                },
                self.submission_number.clone(),
            );
            converted.review_priority = self.review_priority.clone();
            converted.submission_class_code = self.submission_class_code.clone();
            converted.submission_class_code_description = self
                .submission_class_code_description
                .clone()
                .map(Into::into);
            converted.submission_property_type = self.submission_property_type.as_ref().map(|p| {
                p.iter()
                    .map(|p| {
                        let mut record = DrugFdaProperty::default();
                        record.code = p.code.clone();
                        record
                    })
                    .collect()
            });
            converted
        };
        let documents = self.application_docs.as_ref().map(|docs| {
            docs.iter()
                .map(|d| {
                    let mut record = biodata::DrugFdaDocument::new(d.id.clone());
                    record.url = d.url.clone();
                    record.date = d.date.clone();
                    record.r#type = d.r#type.clone();
                    record
                })
                .collect()
        });
        Ok((submission, documents))
    }
    /// The submission as BioMCP's reply row, its documents not yet read.
    #[cfg(feature = "fetch")]
    pub(super) fn mapped(
        &self,
        application: &RawApplication,
    ) -> Result<DrugFdaSubmission, RequestError> {
        let (submission, documents) = self
            .record(application)
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Drugsfda, Some(200)))?;
        Ok(DrugFdaSubmission {
            submission,
            supplement_purpose: None,
            application_docs: documents.map(|documents| {
                documents
                    .into_vec()
                    .into_iter()
                    .map(|document| DrugFdaDocument {
                        document,
                        text: None,
                    })
                    .collect()
            }),
        })
    }
}
