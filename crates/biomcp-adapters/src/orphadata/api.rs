//! Single-disorder cross-referencing reads from Orphadata's JSON API when product 1 is not stored.
use super::mappings::{Native, Omim, push_omim_relations};
use crate::mapped::{Mapped, Problems};
use biodata::{Curie, DiseaseRelation};
use biomcp_decode::BadReply;
use biomcp_fetch::{
    Absent, Freshness, Input, Leg, PathSegment, Read, Reply, RequestError, SourceSpec,
};
use biomcp_types::{DiseaseCard, DiseaseSection};
use serde::Deserialize;

/// Orphadata's single-disorder JSON API host.
const API_BASE: &str = "https://api.orphadata.com";
/// Cross-referencing single-code endpoint path on the Orphadata API host.
const API_PATH: &str = "/rd-cross-referencing/orphacodes";

/// Orphadata's single-disorder JSON API under the same CC BY 4.0 terms and pacing.
pub static API_SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Orphadata,
    base: API_BASE,
    terms: super::SPEC.terms,
    quota: super::SPEC.quota,
    key: biomcp_fetch::KeyUse::None,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};
const API_CROSS_REF: biomcp_fetch::Endpoint = API_SPEC.get(API_PATH).fresh(Freshness::Days(7));

#[derive(Deserialize)]
struct ApiDocument {
    data: ApiData,
}

#[derive(Deserialize)]
struct ApiData {
    #[serde(rename = "__licence")]
    licence: ApiLicence,
    results: ApiDisorder,
}

#[derive(Deserialize)]
pub(super) struct ApiLicence {
    identifier: String,
}

impl ApiLicence {
    /// Refuse a reply under any other licence.
    pub(super) fn check(&self) -> Result<(), BadReply> {
        if self.identifier.trim() == super::xml::LICENCE {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

#[derive(Deserialize)]
struct ApiDisorder {
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "ORPHAcode")]
    orpha_code: u64,
    #[serde(rename = "Preferred term")]
    name: Option<String>,
    #[serde(rename = "Typology")]
    disorder_type: Option<String>,
    #[serde(rename = "ExternalReference")]
    references: Option<Vec<ApiExternalReference>>,
}

#[derive(Deserialize)]
struct ApiExternalReference {
    #[serde(rename = "Source")]
    source: Option<String>,
    #[serde(rename = "Reference")]
    reference: Option<String>,
    #[serde(rename = "DisorderMappingRelation")]
    relation: Option<String>,
}

impl Reply for ApiDocument {
    fn check(&self) -> Result<(), BadReply> {
        self.data.licence.check()?;
        if self.data.results.date.trim().is_empty() {
            return Err(BadReply);
        }
        if let Some(refs) = &self.data.results.references {
            let sourced = refs
                .iter()
                .filter(|item| {
                    item.source
                        .as_deref()
                        .is_some_and(|source| !source.trim().is_empty())
                })
                .count();
            if !refs.is_empty() && sourced == 0 {
                return Err(BadReply);
            }
        }
        Ok(())
    }

    fn data_date(&self) -> Option<String> {
        let date = self.data.results.date.trim();
        (!date.is_empty()).then(|| date.to_owned())
    }
}

pub(super) fn trimmed(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn api_disorder(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<(Curie, Option<Native>, String), RequestError> {
    let code = super::orpha_code(id.as_str()).ok_or(biomcp_fetch::InputError::Path)?;
    let canonical = format!("ORPHA:{code}")
        .parse()
        .map_err(|_| biomcp_fetch::InputError::Serialization)?;
    let endpoint = API_CROSS_REF
        .clone()
        .with_segments(&[PathSegment::new(code)?]);
    let url = format!("{API_BASE}{API_PATH}/{code}");
    let doc = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<ApiDocument>::json().check(&|doc| {
                if doc.data.results.orpha_code.to_string() == code {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .absent()?
        .map(|received| received.value);
    let row = doc.map(|doc| {
        let results = doc.data.results;
        let omim = results
            .references
            .into_iter()
            .flatten()
            .filter(|item| item.source.as_deref().map(str::trim) == Some("OMIM"))
            .map(|item| Omim {
                id: trimmed(item.reference),
                relation: trimmed(item.relation),
            })
            .collect();
        Native {
            code: Some(results.orpha_code.to_string()),
            name: trimmed(results.name),
            disorder_type: trimmed(results.disorder_type),
            date: results.date.trim().to_owned(),
            version: None,
            omim,
        }
    });
    Ok((canonical, row, url))
}

/// Read the disorder identity and classification from Orphadata's single-disorder API.
pub fn api_card(leg: &Leg<'_>, id: &Curie) -> Result<Mapped<Option<DiseaseCard>>, RequestError> {
    let (returned_id, row, url) = api_disorder(leg, id)?;
    let mut cx = Problems {
        source: API_SPEC.source,
        record: crate::mapped::record(&returned_id),
        list: Vec::new(),
    };
    let value = row.map(|row| DiseaseCard {
        requested_id: id.clone(),
        returned_id: returned_id.clone(),
        alias: None,
        disease: row.disease(returned_id.clone(), &url, &mut cx),
        sections: Box::new([DiseaseSection::Prevalence]),
        components: Box::default(),
    });
    Ok(Mapped {
        value,
        problems: cx.list,
        refusals: crate::Refusal::None,
    })
}

/// Read OMIM mappings for one ORPHA code from Orphadata's single-disorder API.
pub fn api_omim_xrefs(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<Mapped<Vec<DiseaseRelation>>, RequestError> {
    let (subject_id, row, url) = api_disorder(leg, id)?;
    let mut mapped = Mapped {
        value: Vec::new(),
        problems: Vec::new(),
        refusals: crate::Refusal::None,
    };
    if let Some(row) = row {
        push_omim_relations(&mut mapped, &subject_id, row, &url);
    }
    Ok(mapped)
}
