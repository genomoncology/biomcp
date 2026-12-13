use crate::{
    ComponentLabel, DiseaseGet, DiseaseOntology, DiseaseSearch, DiseaseSection, ResponseBody,
};
use biodata::{
    Attribution, Curie, Disease, DiseaseAssociation, DiseaseConcept, DiseaseRelation, DiseaseSite,
    DiseaseStatistic, DiseaseSynonym, DiseaseXref, OrphanetEpidemiology,
};
use serde::{Deserialize, Serialize};
/// One source candidate without a selected identity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseHeader {
    /// Native concept and optional exact ID.
    pub concept: DiseaseConcept,
    /// The explicit queried ontology.
    pub ontology: DiseaseOntology,
    /// Publisher obsolete flag when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obsolete: Option<bool>,
    /// Source record and version.
    pub attribution: Attribution,
}

impl DiseaseHeader {
    /// Project the publisher record into the fields available in search.
    pub fn from_record(disease: Disease, ontology: DiseaseOntology) -> Self {
        Self {
            concept: disease.concept,
            ontology,
            obsolete: disease.obsolete,
            attribution: disease.attribution,
        }
    }
}
/// Exact identity and available pages without hidden enrichment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseCard {
    /// Exact requested identifier.
    pub requested_id: Curie,
    /// Actual returned identifier.
    pub returned_id: Curie,
    /// Native relation proving a source-accepted alternate identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<DiseaseRelation>,
    /// Native disease content and its attribution.
    #[serde(flatten)]
    pub disease: Disease,
    /// Available named sections.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[DiseaseSection]>,
    /// Applicable component terms.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
}
impl ResponseBody for DiseaseCard {
    const SCHEMA: &'static str = "biomcp.disease-card/8";
    type Query = DiseaseGet;
}
/// One native association and the component terms governing that row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseAssociationItem {
    /// Complete neutral association, including requested and actual endpoints.
    pub association: DiseaseAssociation,
    /// Independently attributed annotation components for this row.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
}
/// One synonym text, stated by its first source row and by any other rows listed with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseSynonymItem {
    /// The first source row stating this text, with its own scope and record.
    #[serde(flatten)]
    pub synonym: DiseaseSynonym,
    /// Other source rows stating the same text, ignoring letter case, each with its own spelling, scope and record.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub also_stated_by: Box<[DiseaseSynonym]>,
}
impl From<DiseaseSynonym> for DiseaseSynonymItem {
    fn from(synonym: DiseaseSynonym) -> Self {
        Self {
            synonym,
            also_stated_by: Box::default(),
        }
    }
}

/// One Orphanet disorder's epidemiology from the synchronized Orphadata files, with the
/// provenance of each export and the statement Orphanet asks results to carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrphanetEpidemiologyItem {
    /// Orphanet's estimates, ages of onset and types of inheritance for one disorder.
    #[serde(flatten)]
    pub epidemiology: OrphanetEpidemiology,
    /// The version and release date of each export that contributed to this item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export_attributions: Option<OrphadataExportAttributions>,
    /// Statement Orphanet's legal notice asks every result from its data to carry.
    pub notice: Box<str>,
}

/// Publisher attribution for each contributing Orphadata export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrphadataExportAttributions {
    /// Provenance of the prevalence and incidence estimates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prevalence: Option<Attribution>,
    /// Provenance of ages of onset and types of inheritance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onset_and_inheritance: Option<Attribution>,
}

page!(
    disease,
    DiseasePage,
    DiseaseHeader,
    DiseaseSearch,
    "biomcp.disease-page/7",
    "One source-ordered disease candidate page."
);
page!(
    disease,
    DiseaseSynonyms,
    DiseaseSynonymItem,
    DiseaseGet,
    "biomcp.disease-synonyms/7",
    "One publisher synonym page with scope and language."
);
page!(
    disease,
    DiseaseXrefs,
    DiseaseXref,
    DiseaseGet,
    "biomcp.disease-xrefs/7",
    "Native cross-reference predicates without equivalence promotion."
);
page!(
    disease,
    DiseaseHierarchy,
    DiseaseRelation,
    DiseaseGet,
    "biomcp.disease-hierarchy/7",
    "Native parent relations with both endpoints."
);
page!(
disease,
DiseaseGenes,
DiseaseAssociationItem,
DiseaseGet,
"biomcp.disease-genes/11",
"Native association rows, not a unique-gene count.",
[
        /// Original response retrieval Unix seconds, independent of local delivery.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseasePhenotypes,
DiseaseAssociationItem,
DiseaseGet,
"biomcp.disease-phenotypes/11",
"Native phenotype association rows without diagnostic inference.",
[
        /// Original response retrieval Unix seconds, independent of local delivery.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseaseSites,
DiseaseSite,
DiseaseSearch,
"biomcp.disease-sites/7",
"Publisher site catalog without an ontology-to-site mapping.",
[
        /// Original response retrieval time in Unix seconds, distinct from publisher version/date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
        /// Publisher labels for required dataset, incidence-period and survival-interval choices.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        pub selectors: Box<[biodata::StatisticSelector]>,
    ]
);
page!(
disease,
DiseaseIncidence,
DiseaseStatistic,
DiseaseGet,
"biomcp.disease-incidence/9",
"Native incidence rows preserving requested and returned dimensions.",
[
        /// Original response retrieval time in Unix seconds, distinct from dataset publication.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseaseSurvival,
DiseaseStatistic,
DiseaseGet,
"biomcp.disease-survival/9",
"Native annual survival rows with separate observed and modeled values.",
[
        /// Original response retrieval time in Unix seconds, distinct from dataset publication.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseasePrevalence,
OrphanetEpidemiologyItem,
DiseaseGet,
"biomcp.disease-prevalence/3",
"Orphanet epidemiology for each linked Orphanet disorder, without pooling or ranking estimates.",
[
        /// Orphanet links of a MONDO or DOID concept; empty when an Orphanet code was requested.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        pub links: Box<[DiseaseRelation]>,
    ]
);
