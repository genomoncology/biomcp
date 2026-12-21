//! Explicit keyed NCI Clinical Trials Search access, without vocabulary translation.
mod biomarker_map;
mod biomarker_raw;
#[cfg(feature = "fetch")]
mod eligibility;
mod organization_map;
mod organization_raw;
mod sites;
mod trial_biomarker;
mod trial_map;
mod trial_protocol;
mod trial_raw;
use biodata::{NctId, TrialProtocol};
use biomcp_types::NciTrial;
use serde::{Deserialize, Serialize};
/// Compact card sample; the diseases section returns every original concept.
pub const CARD_DISEASES: usize = 3;
/// Card summary preview; complete text remains in the summary section.
pub const CARD_SUMMARY_CHARACTERS: usize = 500;
/// Source-native identity and card fields. Extra source fields remain adapter-owned.
#[derive(Debug, Deserialize)]
#[serde(from = "trial_raw::Trial")]
pub struct Trial {
    /// Actual refused native child records.
    pub refusals: crate::Refusal,
    /// Shared protocol and the registry's original values.
    pub protocol: TrialProtocol,
    #[cfg(feature = "fetch")]
    nct_id: Option<NctId>,
    diseases: Vec<biodata::TrialDisease>,
    biomarkers: Option<crate::raw::Field<Vec<crate::raw::Field<trial_biomarker::Biomarker>>>>,
    sites: Option<crate::raw::Field<Vec<crate::raw::Field<sites::Site>>>>,
    #[cfg(feature = "fetch")]
    eligibility: Option<eligibility::Sections>,
    #[cfg(feature = "fetch")]
    arms: Box<[biomcp_types::NciArmRecord]>,
    #[cfg(feature = "fetch")]
    outcome_measures: Box<[biodata::TrialCodedOutcome]>,
    problems: Vec<biomcp_types::Problem>,
}
/// Native sections and compact card from one validated source record.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Detail {
    /// Actual refused native child records persisted with the snapshot.
    #[serde(
        default = "crate::mapped::refusal_serde::none",
        with = "crate::mapped::refusal_serde"
    )]
    pub refusals: crate::Refusal,
    /// Rejected optional source fields.
    pub problems: Vec<biomcp_types::Problem>,
    /// Compact source-native card.
    pub card: NciTrial,
    /// Cross-reference used by the exact retrieval route and continuations.
    pub nct_id: NctId,
    /// Complete protocol, with the whole brief summary that the card leaves out.
    pub protocol: TrialProtocol,
    /// Original disease concepts, without deduplication or inferred ranking.
    pub diseases: Box<[biodata::TrialDisease]>,
    /// Structured eligibility fields, when the record supplied them.
    pub eligibility: Option<biodata::TrialStructuredEligibility>,
    /// Whole criteria in source order; absent when the record had no eligibility at all.
    pub criteria: Option<Box<[biodata::TrialCriterion]>>,
    /// Original outcomes in source order.
    pub outcomes: Box<[biodata::TrialCodedOutcome]>,
    /// Original arm and intervention records with preserved relationships.
    pub arms: Box<[biomcp_types::NciArmRecord]>,
}
impl Trial {
    /// An NCI record names itself by its NCI identifier.
    fn identity(&self) -> Result<(), biomcp_decode::BadReply> {
        if self.protocol.id.id.as_str().starts_with("NCI-") {
            Ok(())
        } else {
            Err(biomcp_decode::BadReply)
        }
    }
    /// Rejected native fields from this record.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.problems
    }
    /// Native publisher card, with no clinical interpretation or inferred fields.
    pub fn card(&self, summary: bool) -> NciTrial {
        let mut protocol = self.protocol.clone();
        protocol.brief_summary = None;
        protocol.conditions = Box::default();
        protocol.interventions = Box::default();
        NciTrial {
            protocol,
            matched_biomarkers: Box::default(),
            matched_site: None,
            matching_sites: None,
            summary: if summary {
                self.protocol
                    .brief_summary
                    .as_ref()
                    .map(biodata::Markdown::as_str)
                    .map(|s| biomcp_types::NciTextPage {
                        continuation: None,
                        text: s
                            .chars()
                            .take(CARD_SUMMARY_CHARACTERS)
                            .collect::<String>()
                            .into(),
                        offset: 0,
                        total_characters: s.chars().count() as u32,
                    })
            } else {
                None
            },
            diseases: biomcp_types::TrialRecords::new(
                0,
                self.diseases.len() as u32,
                self.diseases
                    .iter()
                    .take(CARD_DISEASES)
                    .map(|d| {
                        let mut record = biodata::TrialDiseaseRef::new(d.ncit_id.clone());
                        record.name = d.name.clone();
                        record
                    })
                    .collect(),
            ),
        }
    }
    #[cfg(feature = "fetch")]
    fn detail(self, nct_id: NctId) -> Detail {
        let card = self.card(true);
        let (eligibility, criteria) = match self.eligibility {
            Some(mapped) => (mapped.structured, Some(mapped.criteria)),
            None => (None, None),
        };
        Detail {
            refusals: self.refusals,
            problems: self.problems,
            card,
            nct_id,
            protocol: self.protocol,
            diseases: self.diseases.into(),
            eligibility,
            criteria,
            outcomes: self.outcome_measures,
            arms: self.arms,
        }
    }
}
/// Turn a saved NCI Clinical Trials Search trial reply (`/api/v2/trials/{id}`) into its BioData
/// protocol, with no network; BioMCP's NCI trial get decodes the same record the same way.
pub fn to_trial(reply: &[u8]) -> Result<TrialProtocol, crate::ConvertError> {
    let trial: Trial = crate::convert::json(reply)?;
    trial.identity()?;
    Ok(trial.protocol)
}
/// Turn a saved NCI Clinical Trials Search organization reply (`/api/v2/organizations`) into
/// BioData organization records, with no network; BioMCP's organization search maps it the same
/// way and refuses a page that lacks counted rows.
pub fn to_organizations(
    reply: &[u8],
) -> Result<Vec<biodata::TrialOrganization>, crate::ConvertError> {
    let page: organization_raw::Page = crate::convert::json(reply)?;
    if !page.complete() {
        return Err(crate::ConvertError::Record);
    }
    Ok(organization_map::page(page).value)
}
/// Turn a saved NCI Clinical Trials Search biomarker reply (`/api/v2/biomarkers`) into BioData
/// biomarker concepts, with no network; BioMCP's biomarker commands map it the same way.
pub fn to_biomarkers(
    reply: &[u8],
) -> Result<Vec<biodata::BiomarkerConceptDetail>, crate::ConvertError> {
    let page: biomarker_raw::Page = crate::convert::json(reply)?;
    if !page.complete() {
        return Err(crate::ConvertError::Record);
    }
    Ok(biomarker_map::page(page).value)
}
fetch! {
use biomcp_fetch::{Input, Read};
pub mod biomarker;
pub mod organization;
mod parameters;
use biomcp_fetch::{
    Arg, BadReply, Credential, Endpoint, Freshness, KeyPlace, KeyUse, Leg, Reply, RequestError,
    SecretName, SourceSpec,
};
pub use parameters::parameters;
use std::time::Duration;
/// NCI requires the user's own API key for every request, including health probes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Nci,
    base: "https://clinicaltrialsapi.cancer.gov/api/v2",
    key: KeyUse::Required(Credential {
        tier: biomcp_types::KeyTier::Fallback,
        secret: SecretName::NciApiKey,
        place: KeyPlace::Header("X-API-KEY"),
    }),
    quota: &crate::quotas::NCI,
    deadline: Duration::from_secs(15),
    command_budget: None,
    terms: biomcp_fetch::Terms {
        name: "NCI Clinical Trials Search publisher terms; user's API key required",
        url: "https://www.cancer.gov/syndication/api",
        usage: biomcp_types::Use::Open,
    },
};
/// Native trial search, also used for one bounded health request.
pub const PAGE_LIMIT: u32 = 50;
/// Native endpoint with shared transport policy.
pub const SEARCH: Endpoint = SPEC.get("/trials").fresh(Freshness::Days(1));
const DETAIL: Endpoint = SPEC.get("/trials").fresh(Freshness::Days(1));
/// Native page, preserving provider counts and order.
#[derive(Debug, Deserialize)]
#[serde(from = "trial_map::Page")]
pub struct Page {
    /// Actual refused native records in this collection.
    pub refusals: crate::Refusal,
    /// Native trial rows received before refused identities are filtered.
    pub received: u32,
    /// Publisher total, never a local count.
    pub total: u64,
    /// Checked publisher trial rows.
    pub data: Vec<Trial>,
    /// One identity problem when the page refused a trial row.
    pub problems: Vec<biomcp_types::Problem>,
}
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.received > PAGE_LIMIT || u64::from(self.received) > self.total {
            return Err(BadReply);
        }
        Ok(())
    }
}
impl Reply for Trial {
    fn check(&self) -> Result<(), BadReply> {
        self.identity()
    }
}
/// Retrieve and check one source-native search page before cache admission.
pub fn search(leg: &Leg<'_>, params: &[(String, String)]) -> Result<Page, RequestError> {
    let args: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), Arg::Text(v)))
        .collect();
    let limit = params
        .iter()
        .find_map(|(name, value)| {
            (name == "size")
                .then(|| value.parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(PAGE_LIMIT as usize);
    leg.call(
        &SEARCH,
        Input::Params(&args),
        Read::<Page>::json().check(&|page| {
            if page.received as usize <= limit {
                Ok(())
            } else {
                Err(BadReply)
            }
        }),
    )
    .map(|received| (received.value, received.meta))
    .map(|(page, _)| page)
}
/// Exact identity check runs before cache admission and on replay or cache hits.
pub fn get(
    leg: &Leg<'_>,
    id: NctId,
) -> Result<(Detail, biomcp_fetch::ReplyMetadata), RequestError> {
    let endpoint = DETAIL.clone().with_path(format!("/trials/{id}"))?;
    let (raw, metadata) = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<Trial>::json().check(&|r| {
                if r.nct_id == Some(id) {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?;
    Ok((raw.detail(id), metadata))
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
