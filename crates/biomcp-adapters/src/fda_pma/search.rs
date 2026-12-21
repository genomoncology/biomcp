//! Source-owned FDA device search and document access.
use biodata::DiagnosticDeviceId;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{DiagnosticCandidate, DiagnosticId, DiagnosticSearch, Problem, Source};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
enum SearchRecord {
    Humanitarian {
        #[serde(rename = "pma_number", deserialize_with = "humanitarian_number")]
        _id: DiagnosticDeviceId,
    },
    Premarket(Box<super::raw::Record>),
    Declined(DeclinedKey),
}
impl crate::openfda::Item for SearchRecord {}

#[derive(Debug, Deserialize)]
struct DeclinedKey {
    pma_number: Option<crate::raw::Field<String>>,
    supplement_number: Option<crate::raw::Field<String>>,
}
impl DeclinedKey {
    fn declined(&self) -> Problem {
        let valid_pma = self
            .pma_number
            .as_ref()
            .and_then(crate::raw::Field::as_ref)
            .is_some_and(|v| v.parse::<biodata::PmaNumber>().is_ok());
        if valid_pma {
            crate::mapped::declined(
                Source::FdaPma,
                "supplement_number",
                self.supplement_number.as_ref(),
                "pma_number",
                self.pma_number.as_ref(),
            )
        } else {
            crate::mapped::declined(
                Source::FdaPma,
                "pma_number",
                self.pma_number.as_ref(),
                "supplement_number",
                self.supplement_number.as_ref(),
            )
        }
    }
}

fn humanitarian_number<'de, D>(deserializer: D) -> Result<DiagnosticDeviceId, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let id = String::deserialize(deserializer)?;
    DiagnosticId::humanitarian_device(&id).ok_or_else(|| {
        serde::de::Error::custom("expected an FDA humanitarian device exemption number")
    })
}
/// Native field the name filter matches.
const NAME: &str = "trade_name";
/// Exact openFDA search expression sent for this request; it names the field each filter matched.
pub fn expression(q: &DiagnosticSearch) -> String {
    crate::device_search::expression(q, NAME)
}
/// Search native FDA submission records, reporting how many native rows are HDEs.
pub fn search(
    leg: &Leg<'_>,
    q: &DiagnosticSearch,
) -> Result<(super::SearchPage, u32), RequestError> {
    let (rows, total) = crate::device_search::page::<SearchRecord>(leg, &super::SPEC, q, NAME)?;
    let consumed = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    let mut problems = Vec::new();
    let mut items = Vec::new();
    let mut skipped = 0;
    let mut refusals = crate::Refusal::None;
    for row in rows {
        match row {
            SearchRecord::Humanitarian { .. } => skipped += 1,
            SearchRecord::Premarket(row) => {
                let row = row.mapped();
                crate::mapped::page_problems(&mut problems, row.problems);
                items.push(DiagnosticCandidate::PmaSubmission {
                    header: super::header(&row.value)?,
                });
            }
            SearchRecord::Declined(key) => {
                problems.push(key.declined());
                refusals = crate::Refusal::Refused;
            }
        }
    }
    Ok((
        crate::device_search::Page {
            items: items.into(),
            total,
            problems,
            refusals,
            consumed,
        },
        skipped,
    ))
}
