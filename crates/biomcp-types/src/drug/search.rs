use super::DrugSource;
use crate::QueryInvalid;
use biodata::Text;
use serde::{Deserialize, Serialize};

fn default_limit() -> u32 {
    10
}
/// Drugs@FDA application order; omitted keeps the source's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "str", extend("enum" = ["newest", "original-approval"])))]
pub enum DrugFdaSort {
    /// Latest submission status date first, ties by application number; applications with no
    /// dated submission last.
    Newest,
    /// Original approval date first, ties by application number; applications with no approved
    /// original submission last. BioMCP reads the whole match set and orders it.
    OriginalApproval,
}
/// An FDA application type, read from the prefix of openFDA's application_number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "str", extend("enum" = ["nda", "anda", "bla"])))]
pub enum LabelApplicationType {
    /// New Drug Application.
    Nda,
    /// Abbreviated New Drug Application, the generics.
    Anda,
    /// Biologics License Application.
    Bla,
}
impl LabelApplicationType {
    /// The application_number prefix openFDA prints for this type.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Nda => "NDA",
            Self::Anda => "ANDA",
            Self::Bla => "BLA",
        }
    }
}
biodata::wire_enum! {
    /// Whether openFDA stated an application type for a label kept by an application-type filter.
    LabelApplicationTypeStatus {
        /// openFDA omitted application numbers on this label, so BioMCP kept it without inferring its type.
        NotStated => "not-stated"
    }
}
#[doc = " Search one drug source. FDA drug recalls accept a name or native firm, classification, \
    status, reason and initiation dates; counts are recall records. \
    WHO prequalification accepts a name, area or date range. openFDA labels also accept literal indication or mechanism wording. \
    Drugs@FDA accepts a name, applicant or approval dates. FDA signals take a drug or report text. \
    FDA withdrawals take a drug, indication or withdrawal date (YYYY, YYYY-MM or YYYY-MM-DD). \
    Purple Book takes a proprietary name, proper name or BLA and lists FDA licenses."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SearchFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "SearchFields"))]
pub struct DrugSearch(SearchFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SearchFields {
    /// Drug name or text. FDA signals match report text. FDA withdrawals match indications or dates (YYYY, YYYY-MM or YYYY-MM-DD).
    /// Optional for safety communications or with recall, WHO, label, applicant or approval date filters.
    /// Labels and Drugs@FDA try exact names, then words. Labels also search label text.
    /// Recall aliases keep display names.
    /// Safety communications match titles, linked names and text.
    /// Zero matches does not establish that FDA issued no communication about this drug.
    /// FDA index: https://www.fda.gov/drugs/drug-safety-and-availability/drug-safety-communications
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    query: Option<Text>,
    /// Use only typed text. Name widening applies to labels, Drugs@FDA, FDA recalls and safety communications, and EMA.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exact_term: bool,
    /// Reuse the first page’s name token with unchanged filters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name_snapshot: Option<Text>,
    /// Exact Indications and Usage wording. No disease synonyms. Drug names narrow results.
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::OpenfdaLabel)))]
    indication: Option<Text>,
    /// Exact Mechanism of Action wording. No synonyms or drug class inference.
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::OpenfdaLabel)))]
    mechanism_of_action: Option<Text>,
    /// Filter by application type. For example, nda,bla excludes generics (ANDA).
    /// On openFDA labels, matching labels with no application numbers follow marked not-stated.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-comma-separated" = true)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = [crate::Source::OpenfdaLabel, crate::Source::Drugsfda])))]
    application_type: Box<[LabelApplicationType]>,
    /// Case-insensitive sponsor_name prefix. Matches listed sponsors. A drug name narrows results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    applicant: Option<Text>,
    /// Drugs@FDA order. newest uses the latest submission status date, including supplements.
    /// original-approval uses original_approval. Recent first, then application number, with undated last. Default: FDA order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    sort: Option<DrugFdaSort>,
    /// Earliest original_approval (inclusive, YYYY, YYYY-MM or YYYY-MM-DD). Counts matches in range.
    /// Without a name or applicant, lists every approval in range, newest first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    approved_from: Option<biodata::PartialDate>,
    /// Latest original_approval. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    approved_to: Option<biodata::PartialDate>,
    /// Exact phrase in the published recall firm name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    firm: Option<Text>,
    /// FDA recall classification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    classification: Option<super::DrugRecallClassification>,
    /// Literal recall status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    status: Option<Text>,
    /// Recall reason phrase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    reason: Option<Text>,
    /// Earliest recall initiation day, inclusive (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    initiated_from: Option<biodata::PartialDate>,
    /// Latest recall initiation day, inclusive (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    initiated_to: Option<biodata::PartialDate>,

    /// First WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    prequalified_from: Option<biodata::PartialDate>,
    /// Last WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    prequalified_to: Option<biodata::PartialDate>,
    /// WHO therapeutic area. Match whole words, ignoring case (e.g. Oncology).
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    therapeutic_area: Option<Text>,

    /// Return presentation rows, as do --strength and --device.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    presentations: bool,
    /// FDA presentation strength. Ignores case and spaces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    strength: Option<Text>,
    /// FDA presentation device. Ignores case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    device: Option<Text>,
    /// Drug source. An empty name search may retry names from other sources.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "DrugSource", extend("default" = "mychem")))]
    source: SearchSource,
    /// ChEMBL name to match. Default: preferred name.
    #[serde(
        default,
        deserialize_with = "selected_name",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "super::DrugNameSelector"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Chembl)))]
    name_selector: Option<super::DrugNameSelector>,
    /// Rows per page. Purple Book product summaries always return the full roster.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 50)))]
    limit: u32,
    /// Rows to skip. Purple Book applies this only to presentation rows.
    #[serde(default)]
    offset: u32,
}
crate::query::validation::checked_query!(DrugSearch, SearchFields);
impl TryFrom<SearchFields> for DrugSearch {
    type Error = QueryInvalid;
    fn try_from(fields: SearchFields) -> Result<Self, Self::Error> {
        let source = fields.source.effective();
        if !(1..=50).contains(&fields.limit) {
            return Err(QueryInvalid::new(&["limit"]));
        }
        if fields.indication.is_some() && source != DrugSource::OpenfdaLabel {
            return Err(QueryInvalid::new(&["indication", "source"]));
        }
        if fields.mechanism_of_action.is_some() && source != DrugSource::OpenfdaLabel {
            return Err(QueryInvalid::new(&["mechanism_of_action", "source"]));
        }
        if !fields.application_type.is_empty()
            && !matches!(source, DrugSource::OpenfdaLabel | DrugSource::Drugsfda)
        {
            return Err(QueryInvalid::new(&["application_type", "source"]));
        }
        if fields.name_selector.is_some() && source != DrugSource::Chembl {
            return Err(QueryInvalid::new(&["name_selector", "source"]));
        }
        if fields.applicant.is_some() && source != DrugSource::Drugsfda {
            return Err(QueryInvalid::new(&["applicant", "source"]));
        }
        if fields.sort.is_some() && source != DrugSource::Drugsfda {
            return Err(QueryInvalid::new(&["sort", "source"]));
        }
        validate_purple_book_selection(&fields, source)?;
        validate_approved(&fields, source)?;
        let who_dates = fields.prequalified_from.is_some() || fields.prequalified_to.is_some();
        if who_dates && source != DrugSource::WhoPq {
            return Err(QueryInvalid::new(&[
                "prequalified_from",
                "prequalified_to",
                "source",
            ]));
        }
        if fields.therapeutic_area.is_some() && source != DrugSource::WhoPq {
            return Err(QueryInvalid::new(&["therapeutic_area", "source"]));
        }
        let who_filters = who_dates || fields.therapeutic_area.is_some();
        if source == DrugSource::WhoPq && fields.query.is_none() && !who_filters {
            return Err(QueryInvalid::new(&[
                "query",
                "therapeutic_area",
                "prequalified_from",
                "prequalified_to",
            ])
            .with_message(crate::ErrorMessage::WhoSearchFilters));
        }
        if fields
            .prequalified_from
            .zip(fields.prequalified_to)
            .is_some_and(|(a, b)| {
                (a.year(), a.month().unwrap_or(1), a.day().unwrap_or(1))
                    > (b.year(), b.month().unwrap_or(12), b.day().unwrap_or(31))
            })
        {
            return Err(QueryInvalid::new(&["prequalified_from", "prequalified_to"]));
        }
        super::recall::validate_search(
            source,
            fields.query.is_some()
                || fields.indication.is_some()
                || fields.mechanism_of_action.is_some()
                || fields.applicant.is_some()
                || (source == DrugSource::WhoPq && who_filters)
                // validate_approved keeps the approval window to Drugs@FDA.
                || fields.approved_from.is_some()
                || fields.approved_to.is_some()
                // FDA's safety communications list newest first with no name.
                || matches!(source, DrugSource::FdaDsc | DrugSource::FdaWithdrawnApprovals),
            fields.firm.is_some()
                || fields.classification.is_some()
                || fields.status.is_some()
                || fields.reason.is_some()
                || fields.initiated_from.is_some()
                || fields.initiated_to.is_some(),
            fields.initiated_from,
            fields.initiated_to,
        )?;
        let query = Self(fields);
        validate_names(&query)?;
        Ok(query)
    }
}
impl DrugSearch {
    /// Retry a source-stated name while preserving every native filter and page selector.
    pub fn with_name(&self, name: Text) -> Self {
        let mut query = self.clone();
        query.0.query = Some(name);
        query
    }
    /// Select the native ChEMBL synonym filter without changing the request's other fields.
    pub fn with_name_selector(
        &self,
        selector: super::DrugNameSelector,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.name_selector = Some(selector);
        fields.try_into()
    }
    /// Whether the caller chose a literal ChEMBL name filter.
    pub fn explicit_name_selector(&self) -> bool {
        self.0.name_selector.is_some()
    }
    /// Inclusive WHO prequalification lower bound.
    pub fn prequalified_from(&self) -> Option<biodata::PartialDate> {
        self.0.prequalified_from
    }
    /// Inclusive WHO prequalification upper bound.
    pub fn prequalified_to(&self) -> Option<biodata::PartialDate> {
        self.0.prequalified_to
    }
    /// Words of WHO's own Therapeutic Area column.
    pub fn therapeutic_area(&self) -> Option<&Text> {
        self.0.therapeutic_area.as_ref()
    }
    /// Construct a literal name search through the same checked fields as every input surface.
    pub fn named(query: Text, source: DrugSource, limit: u32) -> Result<Self, QueryInvalid> {
        SearchFields {
            query: Some(query),
            exact_term: false,
            name_snapshot: None,
            indication: None,
            mechanism_of_action: None,
            application_type: Box::default(),
            source: SearchSource(Some(source)),
            limit,
            offset: 0,
            applicant: None,
            sort: None,
            approved_from: None,
            approved_to: None,
            firm: None,
            classification: None,
            status: None,
            reason: None,
            initiated_from: None,
            initiated_to: None,
            prequalified_from: None,
            prequalified_to: None,
            therapeutic_area: None,
            presentations: false,
            strength: None,
            device: None,
            name_selector: None,
        }
        .try_into()
    }
    /// Checked native selector, with preferred name as the ChEMBL default.
    pub fn name_selector(&self) -> super::DrugNameSelector {
        self.0
            .name_selector
            .unwrap_or(super::DrugNameSelector::Preferred)
    }
}
fn validate_purple_book_selection(
    fields: &SearchFields,
    source: DrugSource,
) -> Result<(), QueryInvalid> {
    if (fields.presentations || fields.strength.is_some() || fields.device.is_some())
        && source != DrugSource::PurpleBook
    {
        return Err(QueryInvalid::new(&[
            "presentations",
            "strength",
            "device",
            "source",
        ]));
    }
    Ok(())
}
/// The original approval window: Drugs@FDA only, and never ending before it starts.
fn validate_approved(fields: &SearchFields, source: DrugSource) -> Result<(), QueryInvalid> {
    let window = fields.approved_from.is_some() || fields.approved_to.is_some();
    if window && source != DrugSource::Drugsfda {
        return Err(QueryInvalid::new(&[
            "approved_from",
            "approved_to",
            "source",
        ]));
    }
    if fields
        .approved_from
        .zip(fields.approved_to)
        .is_some_and(|(a, b)| {
            (a.year(), a.month().unwrap_or(1), a.day().unwrap_or(1))
                > (b.year(), b.month().unwrap_or(12), b.day().unwrap_or(31))
        })
    {
        return Err(QueryInvalid::new(&["approved_from", "approved_to"]));
    }
    Ok(())
}
fn present_query<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Text>, D::Error> {
    Text::deserialize(d).map(Some)
}

// The command needs to know whether the caller supplied a source. Public JSON names the effective source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SearchSource(Option<DrugSource>);

impl SearchSource {
    fn effective(self) -> DrugSource {
        self.0.unwrap_or(DrugSource::Mychem)
    }
}

impl Serialize for SearchSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.effective().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SearchSource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        DrugSource::deserialize(d).map(|source| Self(Some(source)))
    }
}

fn selected_name<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<super::DrugNameSelector>, D::Error> {
    super::DrugNameSelector::deserialize(d).map(Some)
}
impl DrugSearch {
    /// Whether the Purple Book search returns presentation rows.
    pub fn purple_book_presentations(&self) -> bool {
        self.0.presentations || self.0.strength.is_some() || self.0.device.is_some()
    }
    /// Switch a Purple Book summary to the first page of its FDA presentation rows.
    pub fn purple_book_details(&self) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.presentations = true;
        fields.offset = 0;
        fields.try_into()
    }
    /// Exact Purple Book strength cell.
    pub fn strength(&self) -> Option<&Text> {
        self.0.strength.as_ref()
    }
    /// Exact Purple Book device or other product presentation.
    pub fn device(&self) -> Option<&Text> {
        self.0.device.as_ref()
    }
    /// Literal source query, without rewriting.
    pub fn query(&self) -> Option<&Text> {
        self.0.query.as_ref()
    }
    /// Literal native Indications and Usage phrase; never an inferred indication.
    pub fn indication(&self) -> Option<&Text> {
        self.0.indication.as_ref()
    }
    /// Literal native Mechanism of Action phrase; never an inferred drug class.
    pub fn mechanism_of_action(&self) -> Option<&Text> {
        self.0.mechanism_of_action.as_ref()
    }
    /// Application types to keep in openFDA labels or Drugs@FDA; empty keeps every type.
    pub fn application_type(&self) -> &[LabelApplicationType] {
        &self.0.application_type
    }
    /// Start of a Drugs@FDA sponsor name, matched by the source without letter case.
    pub fn applicant(&self) -> Option<&Text> {
        self.0.applicant.as_ref()
    }
    /// Requested Drugs@FDA application order; none keeps the source order.
    pub fn sort(&self) -> Option<DrugFdaSort> {
        self.0.sort
    }
    /// Inclusive lower bound on a Drugs@FDA application's original approval date.
    pub fn approved_from(&self) -> Option<biodata::PartialDate> {
        self.0.approved_from
    }
    /// Inclusive upper bound on a Drugs@FDA application's original approval date.
    pub fn approved_to(&self) -> Option<biodata::PartialDate> {
        self.0.approved_to
    }
    /// Selected native recall filter.
    pub fn firm(&self) -> Option<&Text> {
        self.0.firm.as_ref()
    }
    /// Selected native recall filter.
    pub fn classification(&self) -> Option<super::DrugRecallClassification> {
        self.0.classification
    }
    /// Selected native recall filter.
    pub fn status(&self) -> Option<&Text> {
        self.0.status.as_ref()
    }
    /// Selected native recall filter.
    pub fn reason(&self) -> Option<&Text> {
        self.0.reason.as_ref()
    }
    /// Selected native recall filter.
    pub fn initiated_from(&self) -> Option<biodata::PartialDate> {
        self.0.initiated_from
    }
    /// Selected native recall filter.
    pub fn initiated_to(&self) -> Option<biodata::PartialDate> {
        self.0.initiated_to
    }

    /// Single selected native source.
    pub fn source(&self) -> DrugSource {
        self.0.source.effective()
    }
    /// Default discovery promotes complete names; explicit sources retain native order.
    pub fn ranks_default_names(&self) -> bool {
        self.0.source.0.is_none()
    }
    /// Native page bound.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Native page offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
}
impl crate::Paged for DrugSearch {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
    fn clear_page_context(&mut self) {
        self.0.name_snapshot = None;
    }
}

/// Sources that search a typed drug name together with the drug's other names by default.
const WIDENING: [DrugSource; 5] = [
    DrugSource::OpenfdaLabel,
    DrugSource::Drugsfda,
    DrugSource::FdaDrugRecall,
    DrugSource::Ema,
    DrugSource::FdaDsc,
];

fn widens(fields: &SearchFields) -> bool {
    let source = fields.source.effective();
    !fields.exact_term
        && WIDENING.contains(&source)
        && fields.query.as_ref().is_some_and(|name| {
            // A native record identifier names one record, never a drug with other names.
            match name.as_str().parse::<biodata::DrugId>() {
                Ok(id) => !DrugSource::Drugsfda.accepts(&id) && !source.accepts(&id),
                Err(_) => true,
            }
        })
}

fn validate_names(query: &DrugSearch) -> Result<(), QueryInvalid> {
    let fields = &query.0;
    if fields.name_snapshot.is_some() && !widens(fields) {
        return Err(QueryInvalid::new(&["exact_term", "name_snapshot"]));
    }
    Ok(())
}

impl DrugSearch {
    /// Whether the caller asked for the typed name only.
    pub fn exact_term(&self) -> bool {
        self.0.exact_term
    }
    /// Whether this search takes the typed name together with the drug's other names, as the
    /// widening sources do unless the caller asked for the typed name only.
    pub fn widens_drug_names(&self) -> bool {
        widens(&self.0)
    }
    /// Caller-authorized retained names and native discovery step.
    pub fn name_snapshot(&self) -> Option<&Text> {
        self.0.name_snapshot.as_ref()
    }
    /// Freeze the resolved names and discovery step in subsequent native pages.
    pub fn with_name_snapshot(&self, snapshot: Text) -> Self {
        let mut query = self.clone();
        query.0.name_snapshot = Some(snapshot);
        query
    }
}
