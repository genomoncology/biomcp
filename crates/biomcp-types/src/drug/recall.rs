use biodata::PartialDate;
pub use biodata::{DrugRecall as DrugRecallCard, DrugRecallClassification, DrugRecallHeader};
use serde::{Deserialize, Serialize};
biodata::canonical_enum! {
    /// The native unit counted by drug enforcement searches.
    DrugRecallCountUnit, SourceUnknown {
        /// Product recall records, independent of events and patient counts.
        RecallRecords => "recall-records",
    }
}
/// A bounded page; totals count recall records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugRecallPage {
    /// Native count unit; no event deduplication or patient count.
    pub count_unit: DrugRecallCountUnit,
    // Totals come before the rows (0939): an agent that reads only the start of a long reply
    // sees that the rows are one page of more.
    /// Number of native recall records.
    pub total: u64,
    /// Native source order, without event deduplication.
    #[serde(default)]
    pub items: Box<[DrugRecallHeader]>,
}
impl crate::ResponseBody for DrugRecallPage {
    const SCHEMA: &'static str = "biomcp.drug-recall-page/6";
    type Query = super::DrugSearch;
}
impl crate::ResponseBody for DrugRecallCard {
    const SCHEMA: &'static str = "biomcp.drug-recall-card/5";
    type Query = super::DrugGet;
}
pub(super) fn validate_search(
    source: super::DrugSource,
    query: bool,
    filters: bool,
    from: Option<PartialDate>,
    to: Option<PartialDate>,
) -> Result<(), crate::QueryInvalid> {
    if source == super::DrugSource::FdaWithdrawnApprovals && filters {
        return Err(crate::QueryInvalid::new(&[
            "source", "query", "limit", "offset",
        ]));
    }
    let recall = source == super::DrugSource::FdaDrugRecall;
    if source == super::DrugSource::Drugsfda && !filters && !query {
        return Err(crate::QueryInvalid::new(&[
            "query",
            "applicant",
            "approved_from",
            "approved_to",
        ])
        .with_message(crate::ErrorMessage::DrugsfdaSearchSelectors));
    }
    if !recall && (filters || !query) {
        return Err(crate::QueryInvalid::new(&[
            "source",
            "query",
            "firm",
            "classification",
            "status",
            "reason",
            "initiated_from",
            "initiated_to",
        ]));
    }
    for (name, date) in [("initiated_from", from), ("initiated_to", to)] {
        if date.is_some_and(|d| d.day().is_none()) {
            return Err(crate::QueryInvalid::new(&[name]));
        }
    }
    if from
        .zip(to)
        .is_some_and(|(a, b)| a.to_string() > b.to_string())
    {
        return Err(crate::QueryInvalid::new(&[
            "initiated_from",
            "initiated_to",
        ]));
    }
    Ok(())
}
