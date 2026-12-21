#[cfg(feature = "schema")]
use crate::query::command_source::SharedSource;
use crate::{ErrorMessage, QueryInvalid};
use biodata::{HpId, Text};
use serde::{Deserialize, Serialize};
biodata::wire_enum! { described
    /// One independent term publisher.
    PhenotypeSource {
        /// Direct HPO term metadata.
        Hpo => "hpo",
        /// Monarch term search and associations.
        Monarch => "monarch",
        /// OLS ancestor lists for HP terms.
        Ols => "ols",
    }
}
biodata::wire_enum! { described
    /// A named source term section.
    PhenotypeSection {
        /// Native synonyms.
        Synonyms => "synonyms",
        /// Native cross references.
        Xrefs => "xrefs",
        /// Native direct parent and child links.
        Hierarchy => "hierarchy",
        /// Direct disease links.
        Diseases => "diseases",
        /// Direct human gene links.
        Genes => "genes",
        /// Every ancestor term up to the ontology root, from OLS.
        Ancestors => "ancestors",
    }
}
biodata::wire_enum! { described
    /// The Monarch entity group ranked against a set of HP terms.
    PhenotypeGroup {
        /// Monarch's Human Genes group.
        Genes => "genes",
        /// Monarch's Human Diseases group.
        Diseases => "diseases",
    }
}
biodata::wire_enum! { described
    /// A Monarch similarity metric for ranking against a set of HP terms.
    PhenotypeMetric {
        /// Information content of the most informative shared ancestor, Monarch's default.
        AncestorInformationContent => "ancestor-information-content",
        /// Jaccard similarity of the ancestor sets.
        JaccardSimilarity => "jaccard-similarity",
        /// Phenodigm score, the geometric mean of the other two.
        PhenodigmScore => "phenodigm-score",
    }
}
biodata::wire_enum! { described
    /// Which Monarch entities are scored against a set of HP terms.
    PhenotypeSearchMode {
        /// Monarch's default: score only a shortlist prefiltered by Jaccard overlap.
        Hybrid => "hybrid",
        /// Score every entity in the group; slower.
        Full => "full",
    }
}
/// Monarch returns at most this many ranked rows for a set of HP terms, with no further pages.
pub const PHENOTYPE_MATCH_MAX: u32 = 50;
fn monarch() -> PhenotypeSource {
    PhenotypeSource::Monarch
}
fn five() -> u32 {
    5
}
#[doc = " Search literal human HP term candidates through Monarch with bounded native pages, or give only HP \
    IDs, comma-separated, to get Monarch's one ranked list of genes or diseases most similar to that set. A term \
    lookup answers terminology and a ranking orders source candidates; neither establishes a diagnosis."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SearchFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "SearchFields"))]
pub struct PhenotypeSearch(SearchFields);

/// The phenotype search command's source choices.
#[cfg(feature = "schema")]
#[derive(Debug)]
pub struct PhenotypeSearchCommand;

#[cfg(feature = "schema")]
impl schemars::JsonSchema for PhenotypeSearchCommand {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        PhenotypeSearch::schema_name()
    }
    fn schema_id() -> std::borrow::Cow<'static, str> {
        "biomcp.PhenotypeSearchCommand".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        crate::query::command_source::scoped::<PhenotypeSearch>(
            generator,
            SharedSource::<PhenotypeSource>::schema_name().as_ref(),
            "PhenotypeSource",
            &[monarch().as_str()],
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SearchFields {
    /// Unchanged literal term search text, or HP IDs separated by commas to rank genes or diseases for the set.
    #[cfg_attr(feature = "schema", schemars(length(min=1), extend("x-positional" = 0)))]
    text: Box<str>,
    /// Monarch only; HPO search is unsupported.
    #[serde(default = "monarch")]
    #[cfg_attr(feature = "schema", schemars(with = "SharedSource<PhenotypeSource>"))]
    source: PhenotypeSource,
    /// Maximum native headers, default five.
    #[serde(default = "five")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 50)))]
    limit: u32,
    /// Source row offset; a ranked HP ID set has no further pages.
    #[serde(default)]
    offset: u32,
    /// HP IDs only: rank genes, the default, or diseases.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PhenotypeGroup"))]
    group: Option<PhenotypeGroup>,
    /// HP IDs only: the Monarch similarity metric to rank by.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PhenotypeMetric"))]
    metric: Option<PhenotypeMetric>,
    /// HP IDs only: hybrid (default) or slower full.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PhenotypeSearchMode"))]
    search_mode: Option<PhenotypeSearchMode>,
}
crate::query::validation::checked_query!(PhenotypeSearch, SearchFields);
impl TryFrom<SearchFields> for PhenotypeSearch {
    type Error = QueryInvalid;
    fn try_from(v: SearchFields) -> Result<Self, Self::Error> {
        if v.source != monarch() {
            return Err(QueryInvalid::new(&["source"]));
        }
        if v.text.trim().is_empty() {
            return Err(QueryInvalid::new(&["text"]));
        }
        if !(1..=50).contains(&v.limit) {
            return Err(QueryInvalid::new(&["limit"]));
        }
        if terms(&v.text).is_some() {
            if v.offset != 0 {
                return Err(QueryInvalid::new(&["offset"])
                    .with_message(crate::ErrorMessage::PhenotypeSetOffset));
            }
        } else if v.group.is_some() || v.metric.is_some() || v.search_mode.is_some() {
            let field = if v.group.is_some() {
                "group"
            } else if v.metric.is_some() {
                "metric"
            } else {
                "search_mode"
            };
            return Err(
                QueryInvalid::new(&[field]).with_message(crate::ErrorMessage::PhenotypeSetOptions)
            );
        }
        Ok(Self(v))
    }
}
/// HP IDs when every comma- or space-separated word is one, in caller order.
fn terms(text: &str) -> Option<Vec<HpId>> {
    let ids = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .map(|word| word.parse::<HpId>().ok())
        .collect::<Option<Vec<_>>>()?;
    (!ids.is_empty()).then_some(ids)
}
#[doc = " Read an exact HP term from HPO or Monarch, or page native source sections. A term lookup \
    answers terminology; an association answers what its publisher asserts. Neither \
    establishes a diagnosis."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GetFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "GetFields"))]
pub struct PhenotypeGet(GetFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct GetFields {
    /// Exact HP identifier.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    id: HpId,
    #[doc = " HPO or Monarch for cards, synonyms and xrefs; Monarch only for hierarchy, diseases and \
        genes; OLS only for ancestors. Defaults to HPO for cards, synonyms and xrefs, OLS for \
        ancestors, otherwise Monarch."]
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "SharedSource<PhenotypeSource>"))]
    source: Option<PhenotypeSource>,
    /// Absent means the source identity card.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "PhenotypeSection", extend("x-positional" = 1)))]
    section: Option<PhenotypeSection>,
    /// Default five text/link rows, one complete association row or 50 ancestors.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32", range(min = 1, max = 50)))]
    section_limit: Option<u32>,
    /// Native section row offset.
    #[serde(default)]
    section_offset: u32,
    /// Retained exact source reply for local text and link pages; unsupported for diseases, genes and ancestors.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    snapshot: Option<Text>,
}
crate::query::validation::checked_query!(PhenotypeGet, GetFields);
impl TryFrom<GetFields> for PhenotypeGet {
    type Error = QueryInvalid;
    fn try_from(mut v: GetFields) -> Result<Self, Self::Error> {
        let (source, _) = defaults(v.section);
        if let Some(chosen) = v.source {
            let served = match v.section {
                Some(section) => section.sources().contains(&chosen.source()),
                None => chosen != PhenotypeSource::Ols,
            };
            if !served {
                let cause = QueryInvalid::new(&["source", "section"]);
                return Err(match (chosen, v.section) {
                    (PhenotypeSource::Hpo, Some(PhenotypeSection::Diseases)) => {
                        cause.with_message(ErrorMessage::PhenotypeHpoDiseases)
                    }
                    (PhenotypeSource::Hpo, Some(PhenotypeSection::Hierarchy)) => {
                        cause.with_message(ErrorMessage::PhenotypeHpoHierarchy)
                    }
                    (PhenotypeSource::Hpo, Some(PhenotypeSection::Genes)) => {
                        cause.with_message(ErrorMessage::PhenotypeHpoGenes)
                    }
                    _ => cause,
                });
            }
        }
        if v.section_limit.is_some_and(|n| !(1..=50).contains(&n)) {
            return Err(QueryInvalid::new(&["section_limit"]));
        }
        if matches!(
            v.section,
            Some(
                PhenotypeSection::Diseases | PhenotypeSection::Genes | PhenotypeSection::Ancestors
            )
        ) && v.snapshot.is_some()
        {
            return Err(QueryInvalid::new(&["section", "snapshot"]));
        }
        v.source.get_or_insert(source);
        Ok(Self(v))
    }
}
fn defaults(section: Option<PhenotypeSection>) -> (PhenotypeSource, u32) {
    match section {
        Some(PhenotypeSection::Diseases | PhenotypeSection::Genes) => (PhenotypeSource::Monarch, 1),
        Some(PhenotypeSection::Hierarchy) => (PhenotypeSource::Monarch, five()),
        Some(PhenotypeSection::Ancestors) => (PhenotypeSource::Ols, 50),
        _ => (PhenotypeSource::Hpo, five()),
    }
}
impl PhenotypeSearch {
    /// Look up one literal sign using the default Monarch page.
    pub fn from_text(text: &str) -> Result<Self, QueryInvalid> {
        SearchFields {
            text: text.into(),
            source: monarch(),
            limit: five(),
            offset: 0,
            group: None,
            metric: None,
            search_mode: None,
        }
        .try_into()
    }

    /// Literal caller text without normalization.
    pub fn text(&self) -> &str {
        &self.0.text
    }
    /// Selected source.
    pub fn source(&self) -> PhenotypeSource {
        self.0.source
    }
    /// Bounded native page size.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Native offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
    /// HP IDs in caller order, repetitions kept, when the text is only HP IDs.
    pub fn terms(&self) -> Option<Vec<HpId>> {
        terms(&self.0.text)
    }
    /// Ranked group for an HP ID set.
    pub fn group(&self) -> PhenotypeGroup {
        self.0.group.unwrap_or(PhenotypeGroup::Genes)
    }
    /// Ranking metric for an HP ID set.
    pub fn metric(&self) -> PhenotypeMetric {
        self.0
            .metric
            .unwrap_or(PhenotypeMetric::AncestorInformationContent)
    }
    /// Which entities Monarch scores for an HP ID set.
    pub fn search_mode(&self) -> PhenotypeSearchMode {
        self.0.search_mode.unwrap_or(PhenotypeSearchMode::Hybrid)
    }
    /// The same ranking with another search mode.
    pub fn with_search_mode(&self, mode: PhenotypeSearchMode) -> Self {
        let mut q = self.clone();
        q.0.search_mode = Some(mode);
        q
    }
}
impl crate::Paged for PhenotypeSearch {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
}

impl PhenotypeGet {
    /// Publisher selected when the caller omits the source flag for this section.
    pub fn default_source(&self) -> PhenotypeSource {
        defaults(self.section()).0
    }
    /// Page size selected when the caller omits the section limit.
    pub fn default_section_limit(&self) -> u32 {
        defaults(self.section()).1
    }

    /// Construct a default direct HPO card request from a checked identity.
    pub fn new(id: HpId) -> Self {
        Self(GetFields {
            id,
            source: Some(PhenotypeSource::Hpo),
            section: None,
            section_limit: None,
            section_offset: 0,
            snapshot: None,
        })
    }
    /// Checked term identity.
    pub fn id(&self) -> &HpId {
        &self.0.id
    }
    /// Resolved independent publisher.
    pub fn source(&self) -> PhenotypeSource {
        self.0.source.unwrap_or(PhenotypeSource::Hpo)
    }
    /// Selected section or the card.
    pub fn section(&self) -> Option<PhenotypeSection> {
        self.0.section
    }
    /// Checked bounded section size.
    pub fn section_limit(&self) -> u32 {
        self.0
            .section_limit
            .unwrap_or_else(|| defaults(self.section()).1)
    }
    /// Section offset.
    pub fn section_offset(&self) -> u32 {
        self.0.section_offset
    }
    /// Retained exact source reply selector.
    pub fn snapshot(&self) -> Option<&Text> {
        self.0.snapshot.as_ref()
    }
    /// Bind a card or local section to the same source reply.
    pub fn with_snapshot(&self, snapshot: Text) -> Self {
        let mut q = self.clone();
        q.0.snapshot = Some(snapshot);
        q
    }
    /// Select a source-available section without replacing the retained reply.
    pub fn with_section(&self, section: PhenotypeSection) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.section = Some(section);
        fields.section_offset = 0;
        if matches!(
            section,
            PhenotypeSection::Diseases | PhenotypeSection::Genes | PhenotypeSection::Ancestors
        ) {
            fields.snapshot = None;
        }
        if section == PhenotypeSection::Ancestors {
            // Only OLS serves ancestors, whichever publisher served the card or section.
            fields.source = None;
            fields.section_limit = None;
        }
        Self::try_from(fields)
    }

    /// Read the same section and publisher for a replacement term.
    pub fn with_replacement_id(&self, id: HpId) -> Self {
        let mut q = crate::Paged::restart(self);
        q.0.id = id;
        q
    }

    /// Continue the same section and publisher.
    pub fn at_section_offset(&self, offset: u32) -> Self {
        let mut q = self.clone();
        q.0.section_offset = offset;
        q
    }
}
impl crate::Paged for PhenotypeGet {
    type Offset = ();
    fn set_page_offset(&mut self, _offset: Self::Offset) {
        self.0.section_offset = 0;
    }
    fn clear_page_context(&mut self) {
        self.0.snapshot = None;
    }
}

impl PhenotypeSection {
    /// Publishers implementing this term section, including nondefault choices.
    pub const fn sources(self) -> &'static [crate::Source] {
        use crate::Source;
        match self {
            Self::Synonyms | Self::Xrefs => &[Source::Hpo, Source::Monarch],
            Self::Hierarchy | Self::Diseases | Self::Genes => &[Source::Monarch],
            Self::Ancestors => &[Source::Ols],
        }
    }
}
impl PhenotypeSource {
    /// The publisher this selector names.
    pub const fn source(self) -> crate::Source {
        match self {
            Self::Hpo => crate::Source::Hpo,
            Self::Monarch => crate::Source::Monarch,
            Self::Ols => crate::Source::Ols,
        }
    }
}
