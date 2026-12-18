use crate::openfda::Item;
#[cfg(feature = "fetch")]
pub(super) type Response = crate::openfda::Envelope<Record>;
use biodata::DeviceSubmission;
use serde::Deserialize;

// pma_number and supplement_number must stay the only strictly typed fields of Record:
// a search page reads any row that fails them as a declined SearchRecord, whose problem
// names the failing field.
#[derive(Debug, Deserialize)]
pub(super) struct Record {
    pub pma_number: biodata::PmaNumber,
    pub supplement_number: Option<biodata::PmaSupplementCell>,
    pub trade_name: Option<crate::raw::Field<Box<str>>>,
    pub applicant: Option<crate::raw::Field<Box<str>>>,
    pub generic_name: Option<crate::raw::Field<Box<str>>>,
    pub decision_date: Option<crate::raw::Field<Box<str>>>,
    pub decision_code: Option<crate::raw::Field<Box<str>>>,
    pub date_received: Option<crate::raw::Field<Box<str>>>,
    pub fed_reg_notice_date: Option<crate::raw::Field<Box<str>>>,
    pub advisory_committee: Option<crate::raw::Field<Box<str>>>,
    pub advisory_committee_description: Option<crate::raw::Field<Box<str>>>,
    pub product_code: Option<crate::raw::Field<Box<str>>>,
    pub supplement_type: Option<crate::raw::Field<Box<str>>>,
    pub supplement_reason: Option<crate::raw::Field<Box<str>>>,
    pub ao_statement: Option<crate::raw::Field<Box<str>>>,
    pub docket_number: Option<crate::raw::Field<Box<str>>>,
    pub expedited_review_flag: Option<crate::raw::Field<Box<str>>>,
}
impl Record {
    pub(super) fn mapped(self) -> crate::Mapped<DeviceSubmission> {
        let mut p = crate::mapped::Problems {
            source: biomcp_types::Source::FdaPma,
            record: crate::mapped::record(&self.pma_number),
            list: Vec::new(),
        };
        let value = {
            let mut record = DeviceSubmission::new(self.pma_number);
            record.supplement_number = self.supplement_number;
            record.trade_name = p.field("trade_name", self.trade_name);
            record.applicant = p.field("applicant", self.applicant);
            record.generic_name = p.field("generic_name", self.generic_name);
            record.decision_date = p.field("decision_date", self.decision_date);
            record.decision_code = p.field("decision_code", self.decision_code);
            record.date_received = p.field("date_received", self.date_received);
            record.fed_reg_notice_date = p.field("fed_reg_notice_date", self.fed_reg_notice_date);
            record.advisory_committee = p.field("advisory_committee", self.advisory_committee);
            record.advisory_committee_description = p.field(
                "advisory_committee_description",
                self.advisory_committee_description,
            );
            record.product_code = p.field("product_code", self.product_code);
            record.supplement_type = p.field("supplement_type", self.supplement_type);
            record.supplement_reason = p.field("supplement_reason", self.supplement_reason);
            record.ao_statement = p.field("ao_statement", self.ao_statement);
            record.docket_number = p.field("docket_number", self.docket_number);
            record.expedited_review_flag =
                p.field("expedited_review_flag", self.expedited_review_flag);
            record
        };
        crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems: p.list,
        }
    }
}

impl Item for Record {}
