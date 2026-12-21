#[cfg(feature = "fetch")]
use crate::openfda::Envelope;
use crate::openfda::Item;
#[cfg(feature = "fetch")]
pub(super) type Response = Envelope<Record>;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Record {
    pub k_number: biodata::DiagnosticDeviceId,
    pub device_name: Option<crate::raw::Field<Box<str>>>,
    pub applicant: Option<crate::raw::Field<Box<str>>>,
    pub decision_code: Option<crate::raw::Field<Box<str>>>,
    pub decision_description: Option<crate::raw::Field<Box<str>>>,
    pub decision_date: Option<crate::raw::Field<Box<str>>>,
    pub date_received: Option<crate::raw::Field<Box<str>>>,
    pub product_code: Option<crate::raw::Field<Box<str>>>,
}
impl Record {
    /// BioMCP's reply row for the clearance, with its field problems.
    #[cfg(feature = "fetch")]
    pub(super) fn mapped(self) -> crate::Mapped<biomcp_types::DiagnosticClearance> {
        let mapped = self.clearance();
        crate::Mapped {
            refusals: mapped.refusals,
            problems: mapped.problems,
            value: reply(mapped.value),
        }
    }
    /// The clearance as openFDA states it, with its field problems.
    pub(super) fn clearance(self) -> crate::Mapped<biodata::DeviceClearance> {
        let mut p = crate::mapped::Problems {
            source: biomcp_types::Source::Fda510k,
            record: crate::mapped::record(&self.k_number),
            list: Vec::new(),
        };
        let device_name = p.field("device_name", self.device_name);
        let applicant = p.field("applicant", self.applicant);
        let value = {
            let mut record = biodata::DeviceClearance::new(self.k_number);
            record.device_name = device_name;
            record.applicant = applicant;
            record.decision_code = p.field("decision_code", self.decision_code);
            record.decision_description =
                p.field("decision_description", self.decision_description);
            record.decision_date = p.field("decision_date", self.decision_date);
            record.date_received = p.field("date_received", self.date_received);
            record.product_code = p.field("product_code", self.product_code);
            record
        };
        crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems: p.list,
        }
    }
}

/// BioMCP's 510(k) reply row: the clearance with its decision reading.
#[cfg(feature = "fetch")]
pub(super) fn reply(clearance: biodata::DeviceClearance) -> biomcp_types::DiagnosticClearance {
    let decision_reading = (clearance.decision_code.as_deref() == Some("DENG"))
        .then_some(biomcp_types::DecisionReading::DeNovoGranted);
    let mut clearance = clearance;
    // openFDA describes every DENG grant as "Unknown"; the reading says what it was, so that
    // description is left out rather than read as the decision.
    if decision_reading.is_some() && clearance.decision_description.as_deref() == Some("Unknown") {
        clearance.decision_description = None;
    }
    biomcp_types::DiagnosticClearance {
        clearance,
        decision_reading,
    }
}

impl Item for Record {}
