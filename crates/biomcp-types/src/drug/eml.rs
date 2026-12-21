//! WHO Model List of Essential Medicines listings as the WHO eEML publishes them.
use super::{DrugGet, DrugHeader, DrugRecords};
use crate::{ResponseBody, Section};
use biodata::Text;
pub use biodata::{DrugEssentialMedicineDecision, DrugEssentialMedicineListing};
use serde::{Deserialize, Serialize};

/// One medicine's listings on the WHO Model List of Essential Medicines, read from the WHO eEML.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugEssentialMedicines {
    /// The eEML medicine: its eEML number, name and page.
    pub identity: DrugHeader,
    /// One listing per eEML recommendation (one indication each), in eEML number order; empty
    /// when the eEML names the medicine but lists it for nothing.
    pub listings: Section<DrugRecords<DrugEssentialMedicineListing>>,
    /// What the eEML is and is not: WHO says the PDF lists are the binding versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
}

impl ResponseBody for DrugEssentialMedicines {
    const SCHEMA: &'static str = "biomcp.drug-essential-medicines/2";
    type Query = DrugGet;
}
