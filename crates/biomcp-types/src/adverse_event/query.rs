use super::{
    AdverseEventAggregate, AdverseEventDrugRole, AdverseEventSerious, AdverseEventSource,
    MaudeEventType,
};
use crate::QueryInvalid;
use biodata::{PartialDate, Text};
use serde::{Deserialize, Serialize};
mod get;
mod names;
pub use get::AdverseEventGet;
fn default_source() -> AdverseEventSource {
    AdverseEventSource::Faers
}
fn default_search_source() -> Option<AdverseEventSource> {
    Some(default_source())
}
fn first_page_offset() -> Option<u32> {
    Some(0)
}
fn default_limit() -> u32 {
    5
}
#[doc = " Search five report headers by default. MAUDE accepts device text or a manufacturer, \
    product-code, problem or event-type filter. One report may list several devices; filters may match \
    different devices. VAERS accepts MMR, COVID19, COVID-19 vaccine or \
    one exact qualified native influenza code, matched without case; use influenza to list \
    codes and labels. Tables remain separate and are never summed. One report may list \
    several vaccines. VAERS returns five reported symptom rows by default; seriousness and \
    age select independent tables. Counts are reports, not people. Reports do not show that a \
    vaccine caused an event and cannot measure risk or compare vaccine safety."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SearchFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "SearchFields"))]
pub struct AdverseEventSearch(SearchFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SearchFields {
    #[doc = "Drug, device or vaccine.\nFAERS drug name, searched with the drug's other names unless --exact-term; \
        MAUDE device phrase or exact supported VAERS vaccine, both searched as typed."]
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    text: Option<Text>,
    #[doc = "FAERS drug names; OR.\nFAERS: repeat --drug to OR names. Each value takes one name. \
        Other filters AND with the name group. FAERS_QUERY_MAX_BYTES caps the escaped query at 4096 bytes."]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    drug: Vec<Text>,
    #[doc = "FAERS drug role.\nAny (default) counts all roles, including concomitant. \
        Suspect checks whole names on suspect entries. Narrow by receipt date. Report searches only for suspect."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drug_role: Option<AdverseEventDrugRole>,
    #[doc = "Search typed drug names only.\nFAERS searches other names by default. This keeps the typed names, as MAUDE and VAERS always do."]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exact_term: bool,
    #[doc = "FAERS name snapshot.\nKeep the returned FAERS name resolution and filters."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name_snapshot: Option<Text>,
    #[doc = "MAUDE manufacturer.\n\
        MAUDE manufacturer phrase on device.manufacturer_d_name. A report may list several devices; filters may match different devices."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = super::AdverseEventSource::Maude.required_search_component())))]
    manufacturer: Option<Text>,
    #[doc = "MAUDE product codes; OR.\nMAUDE exact native device.device_report_product_code; repeated codes join with OR."]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = super::AdverseEventSource::Maude.required_search_component())))]
    product_code: Vec<Text>,
    #[doc = "MAUDE product problem.\nMAUDE phrase on native product_problems."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = super::AdverseEventSource::Maude.required_search_component())))]
    problem: Option<Text>,
    #[doc = "MAUDE event type.\nMAUDE report event type on native event_type: malfunction, injury, death or other. \
        Reports with an empty or \"No answer provided\" event type match no value and fall outside every event-type count."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = super::AdverseEventSource::Maude.required_search_component())))]
    event_type: Option<MaudeEventType>,
    #[doc = "Source; default FAERS.\nVAERS requires an exact supported vaccine name."]
    #[serde(
        default = "default_search_source",
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "AdverseEventSource", extend("x-required-components" = super::AdverseEventSource::search_components())))]
    source: Option<AdverseEventSource>,
    #[doc = "Report counts.\nreactions: FAERS reaction-term buckets; needs MedDRA. \
        received-year or received-month: FAERS or MAUDE reports per FDA receipt period between \
        --received-from and --received-to, same names and filters as the search; partly covered periods are marked partial. \
        Counts are reports, not rates or causes. Requires offset zero."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aggregate: Option<AdverseEventAggregate>,
    /// Independent VAERS table; omitted means reported symptoms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(title = "VAERS table.", extend("x-positional" = 1)))]
    section: Option<super::VaersSection>,
    #[doc = "VAERS order.\nreports sorts the whole table by decreasing event count, preserving source order for ties. \
        Default: source order (alphabetical for symptoms)."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Vaers)))]
    sort: Option<super::VaersSort>,
    #[doc = "VAERS snapshot.\nRetained VAERS table for provider-free continuation."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot: Option<Text>,
    #[doc = "FAERS MedDRA phrase.\nFAERS MedDRA term phrase match, not exact equality."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = super::AdverseEventSection::Reactions.required_component())))]
    reaction: Option<Text>,
    #[doc = "FAERS seriousness flag.\nFAERS report flag: any uses the source seriousness flag; the specific flags can overlap. Never a reaction outcome."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    serious: Option<AdverseEventSerious>,
    #[doc = "First date, YYYY-MM[-DD].\nInclusive FAERS or MAUDE FDA receipt lower bound, \
        YYYY-MM-DD, YYYY-MM or YYYY; a month or year starts on its first day."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "date")))]
    received_from: Option<PartialDate>,
    #[doc = "Last date, YYYY-MM[-DD].\nInclusive FAERS or MAUDE FDA receipt upper bound, \
        YYYY-MM-DD, YYYY-MM or YYYY; a month or year ends on its last day."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "date")))]
    received_to: Option<PartialDate>,
    /// Report headers, reaction terms or VAERS rows; default five.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::SEARCH_PAGE_MAX)))]
    limit: u32,
    /// Report row offset; counts need zero. VAERS needs its snapshot.
    #[serde(
        default = "first_page_offset",
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32"))]
    offset: Option<u32>,
}
impl SearchFields {
    fn source(&self) -> AdverseEventSource {
        self.source.unwrap_or_else(default_source)
    }

    fn offset(&self) -> u32 {
        self.offset.unwrap_or_default()
    }

    fn compact_faers_defaults(&mut self) {
        if self.source() == AdverseEventSource::Faers && self.drug_role.is_some() {
            self.source = None;
            if self.offset() == 0 {
                self.offset = None;
            }
        }
    }

    fn validate_drug_names(&self) -> Result<(), QueryInvalid> {
        if self.source() == AdverseEventSource::Faers
            && self.drug.iter().any(|name| {
                let mut words = name.as_str().split_whitespace();
                let _ = words.next();
                let _ = words.next_back();
                words.any(|word| word.eq_ignore_ascii_case("OR"))
            })
        {
            return Err(
                QueryInvalid::new(&["drug"]).with_message(crate::ErrorMessage::FaersDrugNames)
            );
        }
        Ok(())
    }
    fn validate_aggregate(&self) -> Result<(), QueryInvalid> {
        if self.aggregate.is_some() && self.drug_role == Some(AdverseEventDrugRole::Suspect) {
            return Err(QueryInvalid::new(&["aggregate", "drug_role"]));
        }
        let received = self
            .aggregate
            .is_some_and(AdverseEventAggregate::is_received);
        if self.aggregate.is_some()
            && self.source() != AdverseEventSource::Faers
            && !(received && self.source() == AdverseEventSource::Maude)
        {
            return Err(QueryInvalid::new(&["source", "aggregate"]));
        }
        if received && (self.received_from.is_none() || self.received_to.is_none()) {
            return Err(
                QueryInvalid::new(&["aggregate", "received_from", "received_to"])
                    .with_message(crate::ErrorMessage::AdverseReceivedCounts),
            );
        }
        if self.aggregate.is_some() && self.offset() != 0 {
            return Err(QueryInvalid::new(&["aggregate", "offset"]));
        }
        Ok(())
    }
    fn validate_scope(&self) -> Result<(), QueryInvalid> {
        self.validate_aggregate()?;
        names::validate(self)?;
        if self.source() == AdverseEventSource::Faers && self.offset() > 25_000 {
            return Err(
                QueryInvalid::new(&["offset"]).with_message(crate::ErrorMessage::FaersOffset)
            );
        }
        let maude_filter = self.manufacturer.is_some()
            || !self.product_code.is_empty()
            || self.problem.is_some()
            || self.event_type.is_some();
        if self.source() != AdverseEventSource::Maude && maude_filter {
            return Err(QueryInvalid::new(&[
                "source",
                "manufacturer",
                "product_code",
                "problem",
                "event_type",
            ]));
        }
        if self.text.is_none()
            && self.drug.is_empty()
            && !(self.source() == AdverseEventSource::Maude && maude_filter)
        {
            return Err(QueryInvalid::new(&[
                "text",
                "manufacturer",
                "product_code",
                "problem",
                "event_type",
            ]));
        }
        if self.source() != AdverseEventSource::Faers && self.drug_role.is_some() {
            return Err(QueryInvalid::new(&["source", "drug_role"]));
        }
        if self.source() != AdverseEventSource::Faers && !self.drug.is_empty() {
            return Err(QueryInvalid::new(&["source", "drug"]));
        }
        if !(1..=crate::SEARCH_PAGE_MAX).contains(&self.limit) {
            return Err(QueryInvalid::new(&["limit"]));
        }
        Ok(())
    }
    fn validate_source_filters(&self) -> Result<(), QueryInvalid> {
        if self.source() != AdverseEventSource::Vaers
            && (self.section.is_some() || self.snapshot.is_some() || self.sort.is_some())
        {
            return Err(QueryInvalid::new(&[
                "source", "section", "snapshot", "sort",
            ]));
        }
        if self.source() == AdverseEventSource::Vaers
            && self
                .text
                .as_ref()
                .and_then(|text| super::vaers::vaers_vaccine_code(text.as_str()))
                .is_none()
        {
            return Err(QueryInvalid::new(&["source", "text"]));
        }
        if self.source() != AdverseEventSource::Faers
            && (self.reaction.is_some() || self.serious.is_some())
        {
            return Err(QueryInvalid::new(&[
                "source",
                "reaction",
                "serious",
                "received_from",
                "received_to",
            ]));
        }
        if self.source() == AdverseEventSource::Vaers
            && (self.received_from.is_some() || self.received_to.is_some())
        {
            return Err(QueryInvalid::new(&[
                "source",
                "received_from",
                "received_to",
            ]));
        }
        Ok(())
    }
}
crate::query::validation::checked_query!(AdverseEventSearch, SearchFields);
impl TryFrom<SearchFields> for AdverseEventSearch {
    type Error = QueryInvalid;
    fn try_from(mut v: SearchFields) -> Result<Self, Self::Error> {
        v.validate_scope()?;
        v.received_from = super::receipt::day(v.received_from, false, "received_from")?;
        v.received_to = super::receipt::day(v.received_to, true, "received_to")?;
        if v.received_from
            .zip(v.received_to)
            .is_some_and(|(a, b)| a.to_string() > b.to_string())
        {
            return Err(QueryInvalid::new(&["received_from", "received_to"]));
        }
        v.validate_source_filters()?;
        v.validate_drug_names()?;
        v.compact_faers_defaults();
        let query = Self(v);
        if query.source() == AdverseEventSource::Faers
            && query.faers_expression().len() > super::faers::FAERS_QUERY_MAX_BYTES
        {
            return Err(QueryInvalid::new(&[
                "text",
                "drug",
                "reaction",
                "received_from",
                "received_to",
            ])
            .with_message(crate::ErrorMessage::FaersQueryLength));
        }
        Ok(query)
    }
}
impl AdverseEventSearch {
    /// Discover MAUDE reports for one source-listed native product code.
    pub fn maude_product(code: Text) -> Result<Self, QueryInvalid> {
        Self::try_from(SearchFields {
            text: None,
            drug: Vec::new(),
            drug_role: None,
            exact_term: false,
            name_snapshot: None,
            manufacturer: None,
            product_code: vec![code],
            problem: None,
            event_type: None,
            source: Some(AdverseEventSource::Maude),
            aggregate: None,
            section: None,
            sort: None,
            snapshot: None,
            reaction: None,
            serious: None,
            received_from: None,
            received_to: None,
            limit: default_limit(),
            offset: first_page_offset(),
        })
    }

    /// Requested source-native aggregation, distinct from report discovery.
    pub fn aggregate(&self) -> Option<AdverseEventAggregate> {
        self.0.aggregate
    }

    /// Selected VAERS grouping.
    pub fn vaers_section(&self) -> super::VaersSection {
        self.0.section.unwrap_or(super::VaersSection::Symptoms)
    }
    /// Requested local VAERS row order; none keeps the source's order.
    pub fn vaers_sort(&self) -> Option<super::VaersSort> {
        self.0.sort
    }
    /// Order the same VAERS table by native count.
    pub fn with_vaers_sort(&self, sort: super::VaersSort) -> Self {
        let mut q = self.clone();
        q.0.sort = Some(sort);
        q.0.offset = first_page_offset();
        q
    }
    /// Checked retained table identity.
    pub fn snapshot(&self) -> Option<&Text> {
        self.0.snapshot.as_ref()
    }
    /// Bind navigation to one native table.
    pub fn with_snapshot(&self, snapshot: Text) -> Self {
        let mut q = self.clone();
        q.0.snapshot = Some(snapshot);
        q
    }
    /// Begin a separate grouping without borrowing its sibling denominator.
    pub fn with_vaers_section(&self, section: super::VaersSection) -> Self {
        let mut q = self.clone();
        q.0.section = Some(section);
        q.0.snapshot = None;
        q.0.offset = first_page_offset();
        q
    }

    /// Exact supported vaccine code, never an inferred code bridge.
    pub fn vaccine(&self) -> Option<&'static str> {
        self.0
            .text
            .as_ref()
            .and_then(|text| super::vaers::vaers_vaccine_code(text.as_str()))
    }
    /// Literal source text.
    pub fn text(&self) -> Option<&Text> {
        self.0.text.as_ref()
    }
    /// Explicit FAERS literal drug names, ORed with any positional text.
    pub fn drug(&self) -> &[Text] {
        &self.0.drug
    }
    /// Effective FAERS role. An omitted role searches any role.
    pub fn drug_role(&self) -> AdverseEventDrugRole {
        self.0.drug_role.unwrap_or(AdverseEventDrugRole::Any)
    }
    /// Echo the effective FAERS role. Source and first-page defaults are already in the reply.
    pub fn with_reported_drug_role(&self) -> Self {
        let mut query = self.clone();
        if self.source() == AdverseEventSource::Faers {
            query.0.drug_role = Some(self.drug_role());
            query.0.compact_faers_defaults();
        }
        query
    }
    /// Native MAUDE manufacturer phrase.
    pub fn manufacturer(&self) -> Option<&Text> {
        self.0.manufacturer.as_ref()
    }
    /// Exact native MAUDE product codes joined with OR.
    pub fn product_code(&self) -> &[Text] {
        &self.0.product_code
    }
    /// Native MAUDE product problem phrase.
    pub fn problem(&self) -> Option<&Text> {
        self.0.problem.as_ref()
    }
    /// Native MAUDE report event type.
    pub fn event_type(&self) -> Option<MaudeEventType> {
        self.0.event_type
    }
    /// Selected source.
    pub fn source(&self) -> AdverseEventSource {
        self.0.source()
    }
    /// Reaction phrase.
    pub fn reaction(&self) -> Option<&Text> {
        self.0.reaction.as_ref()
    }
    /// Report flag.
    pub fn serious(&self) -> Option<AdverseEventSerious> {
        self.0.serious
    }
    /// Inclusive lower first-receipt date.
    pub fn received_from(&self) -> Option<PartialDate> {
        self.0.received_from
    }
    /// Inclusive upper first-receipt date.
    pub fn received_to(&self) -> Option<PartialDate> {
        self.0.received_to
    }
    /// Restart this search for an inclusive, checked receipt-date window.
    pub fn on_receipt_window(
        &self,
        from: PartialDate,
        to: PartialDate,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = crate::Paged::restart(self).0;
        fields.received_from = Some(from);
        fields.received_to = Some(to);
        Self::try_from(fields)
    }
    /// The same search at the same offset with a smaller page, without its paging context.
    pub fn with_limit(&self, limit: u32) -> Result<Self, QueryInvalid> {
        let mut page = self.clone();
        crate::Paged::clear_page_context(&mut page);
        let mut fields = page.0;
        fields.limit = limit;
        Self::try_from(fields)
    }

    /// Probe whether this drug search has any FAERS reports without its reaction filter.
    pub fn without_reaction(&self) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.reaction = None;
        fields.drug_role = None;
        fields.aggregate = None;
        fields.offset = first_page_offset();
        fields.limit = 1;
        Self::try_from(fields)
    }

    /// List this drug's reported MedDRA reactions without an unmatched reaction filter.
    pub fn reported_reactions(&self) -> Result<Self, QueryInvalid> {
        let mut fields = crate::Paged::restart(self).0;
        fields.reaction = None;
        fields.drug_role = None;
        fields.aggregate = Some(AdverseEventAggregate::Reactions);
        fields.limit = fields.limit.max(20);
        Self::try_from(fields)
    }

    /// Report page size.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Report offset.
    pub fn offset(&self) -> u32 {
        self.0.offset()
    }
}
impl crate::Paged for AdverseEventSearch {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = Some(offset);
    }
    fn clear_page_context(&mut self) {
        self.0.snapshot = None;
        self.0.name_snapshot = None;
    }
}
