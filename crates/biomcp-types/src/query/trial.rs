mod biomarker;
mod capability;
mod condition;
mod continuation;
mod country;
mod drug_terms;
mod filters;
mod registry_filter;
use crate::{CtgovStudyType, CtgovTrialStatus, GeneInput, NctId, PartialDate, Text, TrialSex};
pub use biomarker::NciBiomarkerUse;
pub use capability::TrialFilter;
pub use country::near as country_near;
pub use filters::{PhaseFilter, SponsorRole, SponsorType, TrialPhaseFilter, TrialStatusFilter};
pub use registry_filter::{is_registry_expression, registry_filter};
use serde::{Deserialize, Serialize};
const MAX_ALTERNATIVES: usize = 5;
/// Search ClinicalTrials.gov or keyed NCI with native counts. NCI --facility matches exact organization names; a listed site is not necessarily enrolling.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields"))]
pub struct TrialSearch(Box<Fields>);
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    #[doc = "clinicaltrials/nci.\nExplicit provider; defaults to ClinicalTrials.gov and never falls back."]
    #[serde(default, skip_serializing_if = "TrialSource::is_default")]
    source: TrialSource,
    #[doc = "Text; OR.\n\
        Repeat for ClinicalTrials.gov general text alternatives joined with OR; different filters combine with AND. NCI accepts one keyword."]
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(length(max = MAX_ALTERNATIVES)))]
    keyword: Box<[Text]>,
    #[doc = "Trial text.\nClinicalTrials.gov general text. Total counts its matches. Use --acronym or --official-title to search those fields."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text", extend("x-positional" = 0)))]
    query: Option<Text>,
    #[doc = "Acronym.\nClinicalTrials.gov only: search the registry acronym field."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    acronym: Option<Text>,
    #[doc = "Official title text.\nClinicalTrials.gov only: search the registry official title field."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    official_title: Option<Text>,
    #[doc = "Disease; NCI needs NCIt.\nConditions joined with OR. NCI needs NCIt codes such as C3224 (melanoma); \
        use --condition-id for MONDO or DOID identifiers."]
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(length(max = MAX_ALTERNATIVES)))]
    condition: Box<[Text]>,
    #[doc = "Exact condition.\nRegistry match is case-sensitive; BioMCP also searches other letter cases and names them. Support is partial."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exact_condition: bool,
    #[doc = "Exact terms.\nSearch typed drug names and variant text as written, without other names or spellings."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exact_term: bool,
    #[doc = "Condition ID.\nMyDisease resolves exact MONDO or DOID CURIEs. NCI also takes codes such as NCIT:C3224 (melanoma)."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "biodata::Curie"))]
    condition_id: Option<biodata::Curie>,
    #[doc = "Intervention.\nClinicalTrials.gov only: repeat to join alternatives with OR."]
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(length(max = MAX_ALTERNATIVES)))]
    intervention: Box<[Text]>,
    #[doc = "Arms.\nClinicalTrials.gov only. Exact intervention name or alias, ignoring case."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    arms_for: Option<Text>,
    #[doc = "Gene symbol/ID.\nClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "GeneInput"))]
    gene: Option<GeneInput>,
    #[doc = "Variant text.\nClinicalTrials.gov only: general text or criteria, with other spellings, and the codon with --gene; no eligibility judgment."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    variant: Option<Text>,
    #[doc = "NCIt code.\nNCI only: exact biomarker in trial criteria such as C96022 (CD274 Gene, PD-L1). \
        Does not establish positivity or eligibility."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "biodata::NcitId"))]
    biomarker_code: Option<biodata::NcitId>,
    #[doc = "NCI criterion.\nFilter by NCI's native inclusion or exclusion criterion. Check each result's biomarker entry and reported problems."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "NciBiomarkerUse"))]
    biomarker_use: Option<NciBiomarkerUse>,
    #[doc = "Criteria text.\nClinicalTrials.gov only: search registry eligibility text with other variant spellings; no eligibility judgment."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    criteria: Option<Text>,
    #[doc = "Native status.\nExact source status. NCI: Active, Administratively Complete, Approved, Closed to Accrual, \
        Closed to Accrual and Intervention, Complete, INACTIVE, Enrolling by Invitation, \
        Temporarily Closed to Accrual, Temporarily Closed to Accrual and Intervention, Withdrawn. \
        ClinicalTrials.gov uses registry labels."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "TrialStatusFilter"))]
    status: Option<TrialStatusFilter>,
    #[doc = "Native phase.\n\
        ClinicalTrials.gov: 1–4, early-1, not-applicable, 1/2, 2/3 or PHASE3-style labels. \
        1–3 include combined phases. NCI: NA, 0, I, I_II, II, II_III, III, IV."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "TrialPhaseFilter"))]
    phase: Option<TrialPhaseFilter>,
    #[doc = "Study type.\nClinicalTrials.gov only: exact registry study type."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "CtgovStudyType"))]
    study_type: Option<CtgovStudyType>,
    #[doc = "Sex.\nClinicalTrials.gov only: registry sex facet."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "TrialSex"))]
    sex: Option<TrialSex>,
    #[doc = "Age in years.\nClinicalTrials.gov only; unstated source bounds count as no limit."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32"))]
    age: Option<u32>,
    #[doc = "Facility.\nFacility phrase; ClinicalTrials.gov broadens after zero exact matches. NCI matches exact names. Cannot combine with radius."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    facility: Option<Text>,
    #[doc = "Country label.\n\
        Exact ClinicalTrials.gov country label; repeat for OR. Trials must list a site in a named country. NCI uses its native country filter."]
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(schema_with = "country::schema"))]
    country: Box<[Box<str>]>,
    #[doc = "Latitude.\nClinicalTrials.gov only: radius center latitude in degrees."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    lat: Option<Text>,
    #[doc = "Longitude.\nClinicalTrials.gov only: radius center longitude in degrees."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    lon: Option<Text>,
    #[doc = "Radius.\nClinicalTrials.gov only: supply units (mi or km)."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    distance: Option<Text>,
    #[doc = "Sponsor.\nClinicalTrials.gov only. Lead name by default. Zero hits broaden. Rare lead matches may suggest a spelling."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    sponsor: Option<Text>,
    #[doc = "Sponsor role.\nClinicalTrials.gov only: lead (default) or any, which adds collaborators; needs --sponsor."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "SponsorRole"))]
    sponsor_role: Option<SponsorRole>,
    #[doc = "Funding class.\nClinicalTrials.gov only: registry sponsor funding category; use --sponsor for a sponsor name."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "SponsorType"))]
    sponsor_type: Option<SponsorType>,
    #[doc = "First date.\nClinicalTrials.gov only: first included registry update date."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PartialDate"))]
    updated_since: Option<PartialDate>,
    #[doc = "Last date.\nClinicalTrials.gov only: last included registry update date."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PartialDate"))]
    updated_until: Option<PartialDate>,
    #[doc = "NCT ID.\nClinicalTrials.gov only: exact ID, combined with other filters."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "NctId"))]
    id: Option<NctId>,
    #[doc = "Page token.\nClinicalTrials.gov: follow the returned token, selectors and offset unchanged; unbound tokens need a fresh first page."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    next_page: Option<Text>,
    #[doc = "Rows to skip.\nZero-based first row. ClinicalTrials.gov reaches at most 5000 by offset, reading the live \
registry each time; --next-page goes deeper and keeps pages consistent."]
    #[serde(default)]
    offset: u32,
    #[doc = "Total.\nSource total only; no returned study rows."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    count_only: bool,
    #[doc = "Site count.\nClinicalTrials.gov only: instead of rows, the --limit facilities in the most \
        matched trials, read over every page; names counted as registered, never merged."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    site_count: bool,
    #[doc = "Posted results.\nClinicalTrials.gov only: require posted source results. Each row carries has_results."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    has_results: bool,
    #[doc = "Stop words.\nClinicalTrials.gov only: keep trials whose registry stop reason contains every word. Each row carries why_stopped."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    why_stopped: Option<Text>,
    #[doc = "Page size.\nHeaders per page; NCI applies its own lower publisher limit."]
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 100)))]
    limit: u32,
}
fn default_limit() -> u32 {
    10
}
crate::query::validation::checked_query!(TrialSearch, Fields);
impl TrialSearch {
    /// Search trials that list the exact NCI biomarker concept.
    pub fn for_nci_biomarker(code: biodata::NcitId) -> Self {
        Self(Box::new(Fields {
            source: TrialSource::Nci,
            biomarker_code: Some(code),
            limit: default_limit(),
            ..Fields::default()
        }))
    }
    /// Exact source concept, without descendant expansion.
    pub fn biomarker_code(&self) -> Option<&biodata::NcitId> {
        self.0.biomarker_code.as_ref()
    }
    /// Native source criterion requested by the caller.
    pub fn biomarker_use(&self) -> Option<NciBiomarkerUse> {
        self.0.biomarker_use
    }
    /// Search NCI trials at the exact published organization name.
    pub fn for_nci_facility(name: Text) -> Self {
        Self(Box::new(Fields {
            source: TrialSource::Nci,
            facility: Some(name),
            limit: default_limit(),
            ..Fields::default()
        }))
    }
    /// Explicit source selected by the caller.
    pub fn source(&self) -> TrialSource {
        self.0.source
    }
    /// General text alternatives; NCI accepts one explicit keyword.
    pub fn keyword(&self) -> &[Text] {
        &self.0.keyword
    }
    /// General registry discovery text.
    pub fn query(&self) -> Option<&Text> {
        self.0.query.as_ref()
    }
    /// Phrase to search in the registry acronym field.
    pub fn acronym(&self) -> Option<&Text> {
        self.0.acronym.as_ref()
    }
    /// Phrase to search in the registry official title field.
    pub fn official_title(&self) -> Option<&Text> {
        self.0.official_title.as_ref()
    }
    /// Condition alternatives joined with OR; NCI requires NCIt codes.
    pub fn condition(&self) -> &[Text] {
        &self.0.condition
    }
    /// Exact caller-selected concept, without a source-name search.
    pub fn condition_id(&self) -> Option<&biodata::Curie> {
        self.0.condition_id.as_ref()
    }
    /// Intervention alternatives joined with OR; supported by ClinicalTrials.gov.
    pub fn intervention(&self) -> &[Text] {
        &self.0.intervention
    }
    /// ClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment.
    pub fn gene(&self) -> Option<&GeneInput> {
        self.0.gene.as_ref()
    }
    /// ClinicalTrials.gov only: variant text or the registry expression it was widened to.
    pub fn variant(&self) -> Option<&Text> {
        self.0.variant.as_ref()
    }
    /// ClinicalTrials.gov only: search exact registry eligibility text for discovery; no eligibility judgment.
    pub fn criteria(&self) -> Option<&Text> {
        self.0.criteria.as_ref()
    }
    /// Exact ClinicalTrials.gov status; NCI filters use nci_status().
    pub fn status(&self) -> Option<&CtgovTrialStatus> {
        match self.0.status.as_ref()? {
            TrialStatusFilter::Registry(value) => Some(value),
            TrialStatusFilter::Nci(_) => None,
        }
    }
    /// Exact ClinicalTrials.gov phase; NCI filters use nci_phase().
    pub fn phase(&self) -> Option<&PhaseFilter> {
        match self.0.phase.as_ref()? {
            TrialPhaseFilter::Registry(value) => Some(value),
            TrialPhaseFilter::Nci(_) => None,
        }
    }
    /// Exact NCI status selected by the caller.
    pub fn nci_status(&self) -> Option<biodata::NciTrialStatus> {
        match self.0.status.as_ref()? {
            TrialStatusFilter::Nci(value) => Some(*value),
            TrialStatusFilter::Registry(_) => None,
        }
    }
    /// Exact NCI phase selected by the caller.
    pub fn nci_phase(&self) -> Option<biodata::NciTrialPhase> {
        match self.0.phase.as_ref()? {
            TrialPhaseFilter::Nci(value) => Some(*value),
            TrialPhaseFilter::Registry(_) => None,
        }
    }
    /// ClinicalTrials.gov only: exact registry study type.
    pub fn study_type(&self) -> Option<&CtgovStudyType> {
        self.0.study_type.as_ref()
    }
    /// ClinicalTrials.gov only: registry sex facet.
    pub fn sex(&self) -> Option<&TrialSex> {
        self.0.sex.as_ref()
    }
    #[doc = "Age in years.\nClinicalTrials.gov only; unstated source bounds count as no limit."]
    pub fn age(&self) -> Option<&u32> {
        self.0.age.as_ref()
    }
    /// Requested facility phrase; a listed site is not necessarily enrolling.
    pub fn facility(&self) -> Option<&Text> {
        self.0.facility.as_ref()
    }
    /// Exact published country alternatives, without whitespace repair.
    pub fn country(&self) -> &[Box<str>] {
        &self.0.country
    }
    /// ClinicalTrials.gov only: radius center latitude in degrees.
    pub fn lat(&self) -> Option<&Text> {
        self.0.lat.as_ref()
    }
    /// ClinicalTrials.gov only: radius center longitude in degrees.
    pub fn lon(&self) -> Option<&Text> {
        self.0.lon.as_ref()
    }
    /// ClinicalTrials.gov only: source distance with explicit mi or km units.
    pub fn distance(&self) -> Option<&Text> {
        self.0.distance.as_ref()
    }
    /// Requested sponsor name.
    pub fn sponsor(&self) -> Option<&Text> {
        self.0.sponsor.as_ref()
    }
    /// Sponsor roles the sponsor name may match; lead when absent.
    pub fn sponsor_role(&self) -> Option<&SponsorRole> {
        self.0.sponsor_role.as_ref()
    }
    /// Requested sponsor funding category.
    pub fn sponsor_type(&self) -> Option<&SponsorType> {
        self.0.sponsor_type.as_ref()
    }
    /// ClinicalTrials.gov only: first included registry update date.
    pub fn updated_since(&self) -> Option<&PartialDate> {
        self.0.updated_since.as_ref()
    }
    /// ClinicalTrials.gov only: last included registry update date.
    pub fn updated_until(&self) -> Option<&PartialDate> {
        self.0.updated_until.as_ref()
    }
    /// ClinicalTrials.gov only: exact NCT identity in a conjunction with other filters.
    pub fn id(&self) -> Option<&NctId> {
        self.0.id.as_ref()
    }
    /// Opaque registry continuation; keep filters unchanged.
    pub fn next_page(&self) -> Option<&Text> {
        self.0.next_page.as_ref()
    }
    /// Zero-based offset carried by continuation queries.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
    /// The deepest ClinicalTrials.gov row an offset reaches without a page token (1061).
    ///
    /// The registry pages only by token, so an offset walks its pages of IDs first, about 1.1
    /// seconds per 1,000 rows (measured 2026-11-19); the 15-second deadline ran out near 14,000.
    pub const OFFSET_WALK_MAX: u32 = 5_000;
    /// Whether this ClinicalTrials.gov search asks for an offset the ID walk cannot reach in time.
    pub fn offset_too_deep(&self) -> bool {
        self.offset() > Self::OFFSET_WALK_MAX && self.next_page().is_none() && !self.count_only()
    }
    /// Source count without study rows.
    pub fn count_only(&self) -> bool {
        self.0.count_only
    }
    /// Posted results restriction.
    pub fn has_results(&self) -> bool {
        self.0.has_results
    }
    /// Text the registry stop reason must contain.
    pub fn why_stopped(&self) -> Option<&Text> {
        self.0.why_stopped.as_ref()
    }
    /// Each letter or digit run of the stop reason text, searched as its own word.
    pub fn why_stopped_words(&self) -> Vec<&str> {
        self.0
            .why_stopped
            .as_ref()
            .map_or_else(Vec::new, |text| words(text.as_str()))
    }
    /// Facility counts across every page instead of rows.
    pub fn site_count(&self) -> bool {
        self.0.site_count
    }
    /// Project arms for this registered intervention name or alias.
    pub fn arms_for(&self) -> Option<&Text> {
        self.0.arms_for.as_ref()
    }
    /// Bounded page size.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Explicit alternatives in order: remove variant, then move the resolved gene
    /// to eligibility text. Existing eligibility text and continuation remain intact.
    pub fn wider_searches(&self, symbol: Option<Text>) -> Vec<Self> {
        if self.source() != TrialSource::Ctgov || self.next_page().is_some() {
            return Vec::new();
        }
        let mut alternatives = Vec::new();
        if self.variant().is_some() {
            let mut next = self.clone();
            next.0.variant = None;
            alternatives.push(next);
        }
        if self.gene().is_some()
            && self.criteria().is_none()
            && let Some(symbol) = symbol
        {
            let mut next = self.clone();
            next.0.gene = None;
            next.0.criteria = Some(symbol);
            alternatives.push(next);
        }
        alternatives
    }
    /// Continue the identical source query with its opaque cursor.
    pub fn at_page(&self, token: Text, offset: u32) -> Self {
        let mut next = self.clone();
        next.0.next_page = Some(token);
        next.0.offset = offset;
        next
    }
}
biodata::wire_enum! {
    /// Independent trial providers; results are never folded or used as fallbacks.
    #[derive(Default)]
    TrialSource {
        /// ClinicalTrials.gov registry.
        #[default]
        Ctgov => "ctgov",
        /// NCI requires the user key; accepts NCIt condition, keyword and native phase/status filters.
        Nci => "nci",
    }
}

impl TrialSource {
    /// Native source identity for the selected provider.
    pub const fn source(self) -> crate::Source {
        match self {
            Self::Ctgov => crate::Source::ClinicalTrialsGov,
            Self::Nci => crate::Source::Nci,
        }
    }
    /// Whether the registry default can be omitted from a serialized query.
    pub fn is_default(&self) -> bool {
        *self == Self::Ctgov
    }
}

pub(super) mod validation;
fn words(text: &str) -> Vec<&str> {
    crate::alphanumeric_words(text).collect()
}
/// Check a --lat/--lon point in degrees, as trial search and trial get both read it.
pub(super) fn point(lat: &Text, lon: &Text) -> Result<(f64, f64), crate::QueryInvalid> {
    let lat = lat
        .as_str()
        .parse::<f64>()
        .ok()
        .filter(|v| (-90.0..=90.0).contains(v))
        .ok_or_else(|| crate::QueryInvalid::new(&["lat"]))?;
    let lon = lon
        .as_str()
        .parse::<f64>()
        .ok()
        .filter(|v| (-180.0..=180.0).contains(v))
        .ok_or_else(|| crate::QueryInvalid::new(&["lon"]))?;
    Ok((lat, lon))
}
