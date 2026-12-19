#[cfg(feature = "fetch")]
pub(super) type Response<T> = crate::openfda::Envelope<T>;
use crate::raw::Field;
use serde::Deserialize;

/// One openFDA Complete Response Letter record; `company_address` is intentionally omitted, and
/// `company_rep` is read only to redact later repetitions from served letter text.
#[derive(Debug, Deserialize)]
pub(super) struct Record {
    pub application_number: Option<Field<Vec<Field<String>>>>,
    pub letter_date: Option<Field<String>>,
    pub letter_type: Option<Field<String>>,
    pub approval_status: Option<Field<String>>,
    pub company_name: Option<Field<String>>,
    pub company_rep: Option<Field<String>>,
    pub file_name: Option<Field<String>>,
    pub approver_name: Option<Field<String>>,
    pub approver_title: Option<Field<String>>,
    pub approver_center: Option<Field<Vec<Field<String>>>>,
    pub text: Option<Field<String>>,
}

impl crate::openfda::Item for Record {}
