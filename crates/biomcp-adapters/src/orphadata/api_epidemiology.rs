//! One disorder's estimates, onset and inheritance from Orphadata's JSON API, for a read with no
//! stored copy of the whole files (1665).
use super::api::{API_SPEC, ApiLicence, trimmed};
use super::raw::{Native, NativePrevalence};
use crate::Mapped;
use biodata::Curie;
use biomcp_decode::BadReply;
use biomcp_fetch::{Absent, Freshness, Input, Leg, PathSegment, Read, Reply, RequestError};
use biomcp_types::OrphanetEpidemiologyItem;
use serde::Deserialize;

const PREVALENCE: biomcp_fetch::Endpoint = API_SPEC
    .get("/rd-epidemiology/orphacodes")
    .fresh(Freshness::Days(7));
const AGES: biomcp_fetch::Endpoint = API_SPEC
    .get("/rd-natural_history/orphacodes")
    .fresh(Freshness::Days(7));

#[derive(Deserialize)]
struct Document {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "__licence")]
    licence: ApiLicence,
    results: Disorder,
}

#[derive(Deserialize)]
struct Disorder {
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "ORPHAcode")]
    code: u64,
    #[serde(rename = "Preferred term")]
    name: Option<String>,
    #[serde(rename = "Typology")]
    disorder_type: Option<String>,
    #[serde(rename = "Prevalence")]
    prevalence: Option<Vec<Estimate>>,
    #[serde(rename = "AverageAgeOfOnset")]
    onset: Option<Vec<String>>,
    #[serde(rename = "TypeOfInheritance")]
    inheritance: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct Estimate {
    #[serde(rename = "Source")]
    source: Option<String>,
    #[serde(rename = "PrevalenceType")]
    kind: Option<String>,
    #[serde(rename = "PrevalenceQualification")]
    qualification: Option<String>,
    #[serde(rename = "PrevalenceClass")]
    class: Option<String>,
    #[serde(rename = "ValMoy")]
    value: Option<String>,
    #[serde(rename = "PrevalenceGeographic")]
    geography: Option<String>,
    #[serde(rename = "PrevalenceValidationStatus")]
    validation: Option<String>,
}

impl Reply for Document {
    fn check(&self) -> Result<(), BadReply> {
        self.data.licence.check()?;
        let disorder = &self.data.results;
        let estimates = disorder.prevalence.as_deref().unwrap_or_default();
        // As in the files: estimates that all came without a value were not read.
        let unread = !estimates.is_empty()
            && estimates
                .iter()
                .all(|row| row.kind.is_none() && row.class.is_none() && row.value.is_none());
        if disorder.date.trim().is_empty() || unread {
            return Err(BadReply);
        }
        Ok(())
    }

    fn data_date(&self) -> Option<String> {
        let date = self.data.results.date.trim();
        (!date.is_empty()).then(|| date.to_owned())
    }
}

impl From<Estimate> for NativePrevalence {
    fn from(row: Estimate) -> Self {
        Self {
            id: None,
            source: trimmed(row.source),
            kind: trimmed(row.kind),
            qualification: trimmed(row.qualification),
            class: trimmed(row.class),
            value: trimmed(row.value),
            geography: trimmed(row.geography),
            validation: trimmed(row.validation),
        }
    }
}

impl From<Disorder> for Native {
    fn from(row: Disorder) -> Self {
        let list = |values: Option<Vec<String>>| {
            values
                .into_iter()
                .flatten()
                .filter_map(|value| trimmed(Some(value)))
                .collect()
        };
        Self {
            code: Some(row.code.to_string()),
            name: trimmed(row.name),
            disorder_type: trimmed(row.disorder_type),
            date: row.date.trim().to_owned(),
            version: None,
            prevalence: row
                .prevalence
                .into_iter()
                .flatten()
                .map(Into::into)
                .collect(),
            onset: list(row.onset),
            inheritance: list(row.inheritance),
        }
    }
}

/// Read one Orphanet record: one request for its estimates and one for its onset and
/// inheritance. A record the API holds in neither has no item.
pub fn api_epidemiology(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<Mapped<Option<OrphanetEpidemiologyItem>>, RequestError> {
    let mut mapped = Mapped {
        value: None,
        problems: Vec::new(),
        refusals: crate::Refusal::None,
    };
    let Some(code) = super::read::orpha_code(id.as_str()) else {
        return Ok(mapped);
    };
    let prevalence = disorder(leg, &PREVALENCE, code)?;
    let ages = disorder(leg, &AGES, code)?;
    if prevalence.is_some() || ages.is_some() {
        mapped.value = Some(super::read::item(
            super::read::stored_id(code)?,
            prevalence.as_ref(),
            ages.as_ref(),
            &mut mapped.problems,
        ));
    }
    Ok(mapped)
}

fn disorder(
    leg: &Leg<'_>,
    endpoint: &biomcp_fetch::Endpoint,
    code: &str,
) -> Result<Option<Native>, RequestError> {
    let endpoint = endpoint.clone().with_segments(&[PathSegment::new(code)?]);
    let document = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<Document>::json().check(&|document| {
                if document.data.results.code.to_string() == code {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .absent()?;
    Ok(document.map(|received| received.value.data.results.into()))
}
