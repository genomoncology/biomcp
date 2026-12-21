use serde::{Deserialize, Serialize};
/// GenCC records in published order without merged classifications.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GenccGene {
    /// Individual submissions in source order.
    pub submissions: Box<[biodata::GenccSubmission]>,
}
