//! Checked drug reads and their selectors.
use super::query_validation::{validate_civic, validate_sections};
use super::source::{civic_id, inferred_source};
use super::{DrugSection, DrugSource, label_find};
use crate::{CivicClaimKind, QueryInvalid};
use biodata::{DrugId, Text};
use serde::{Deserialize, Serialize};
/// Retrieve a native ID or a complete source name.
/// Brands rank first; Drugs@FDA then prefers original applications and earliest approval, otherwise source search order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GetFields")]
pub struct DrugGet {
    #[serde(flatten)]
    fields: GetFields,
    #[serde(skip)]
    native_id: NativeDrugId,
    #[serde(skip)]
    implicit_source: bool,
    /// When a mixed-section call clamps a part's section_limit to that section's cap, remember
    /// the caller's original value for accurate reduction notices.
    #[serde(skip)]
    requested_section_limit: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum NativeDrugId {
    Recall(biodata::DrugRecallNumber),
    Civic(std::num::NonZeroU32),
    Other,
    NameOrKey,
    Name,
    LabelBatch(Box<[DrugId]>),
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub(super) struct GetFields {
    /// Published source-native identifier or complete brand or generic name.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    input: Text,
    /// Source inferred from an unambiguous requested section; otherwise MyChem.
    #[serde(default, deserialize_with = "selected_source")]
    #[cfg_attr(feature = "schema", schemars(with = "DrugSource", extend("default" = "mychem")))]
    pub(super) source: Option<DrugSource>,
    /// Sections; omit for card; label-history lists versions or searches with --find.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(title = "Source sections.", extend("x-positional" = 1)))]
    pub(super) section: Box<[DrugSection]>,
    /// Page size. Max 200: approvals, interactions, label, regulatory, xrefs, essential-medicines, CIViC claims (or mixed).
    /// Else 1–50; label-history opens at most 10 PDFs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::HELD_PAGE_MAX)))]
    pub(super) section_limit: Option<u32>,
    /// Zero-based offset. History search needs --every-version or --limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) section_offset: Option<u32>,
    /// Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers).
    /// Comma-separated. Omit to list fields.
    /// Current subsections take :NUMBER or :TITLE, e.g. dosage_and_administration:2.1.
    /// warnings_and_precautions reads warnings_and_cautions.
    /// For Drugs@FDA history: boxed_warning, indications_and_usage, dosage_forms_and_strengths,
    /// contraindications, warnings_and_cautions, adverse_reactions, drug_interactions or
    /// use_in_specific_populations (comma-separated).
    /// Only with section label or label-history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-comma-separated" = true)))]
    pub(super) label_section: Option<Text>,
    /// Application product number. Only with --source drugsfda. Only with section approvals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) product_number: Option<Text>,
    /// From YYYY[-MM[-DD]]. Inclusive. Approvals, label-history or fda-crl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = [crate::Source::Drugsfda, crate::Source::FdaCrl])))]
    pub(super) decision_from: Option<biodata::PartialDate>,
    /// To YYYY[-MM[-DD]]. Inclusive. Approvals, label-history or fda-crl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = [crate::Source::Drugsfda, crate::Source::FdaCrl])))]
    pub(super) decision_to: Option<biodata::PartialDate>,
    /// FDA Letter PDF ID only (not Label PDFs). Use label-history for Label PDFs. Limits: 25 MiB, 100 pages and 6144 escaped bytes per fragment. Reports scans without text.
    /// Only with --source drugsfda. Only with section approvals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) document_id: Option<Text>,
    /// CIViC profile. Selects a molecular profile for this drug. Only with --source civic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 2147483647)))]
    pub(super) civic_profile: Option<u64>,
    /// CIViC collection. Evidence or assertions in this profile. Only with --source civic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) civic_kind: Option<CivicClaimKind>,
    /// CIViC cursor. Continue this drug, profile and collection. Only with --source civic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) civic_cursor: Option<Text>,
    #[serde(flatten)]
    pub(super) evidence_filter: crate::CivicEvidenceFilter,
    /// Exact label text. Repeat for OR. Ignore case and whitespace breaks. History also ignores hyphenation.
    /// Label: search all fields if no section. Two excerpts per section, up to five named sections and five SPL sets.
    /// Only with section label or label-history.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(length(max = DrugGet::MAX_FIND)))]
    pub(super) find: Box<[Text]>,
    /// All label-history versions; omit for binary-halving.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) every_version: bool,
    /// Interaction partner. Keep pairs matching a DDInter ID or full name (any case). Retry missing names with aliases.
    /// Only with section interactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Ddinter)))]
    pub(super) partner: Option<Text>,
}
crate::query::validation::checked_query!(DrugGet, GetFields);
fn allows_implicit_label_section(source: Option<DrugSource>) -> bool {
    matches!(
        source,
        None | Some(DrugSource::OpenfdaLabel | DrugSource::Ema)
    )
}

impl TryFrom<GetFields> for DrugGet {
    type Error = QueryInvalid;
    fn try_from(mut fields: GetFields) -> Result<Self, Self::Error> {
        if fields.section.is_empty()
            && fields.label_section.is_some()
            && allows_implicit_label_section(fields.source)
        {
            fields.section = Box::new([DrugSection::Label]);
        }
        // CIViC serves one disclosure, so a CIViC get with no section reads it; otherwise a
        // name such as vemurafenib resolved to its therapy and then read nothing (1405).
        if fields.section.is_empty() && fields.source == Some(DrugSource::Civic) {
            fields.section = Box::new([DrugSection::Civic]);
        }
        let implicit_source = fields.source.is_none();
        let source = fields
            .source
            .unwrap_or_else(|| inferred_source(&fields.section));
        (fields.source, fields.input) = (Some(source), source.listed_case(fields.input));
        validate_sections(&fields)?;
        if source == DrugSource::OpenfdaLabel
            && fields.section.contains(&DrugSection::Label)
            && let Some(sections) = fields.label_section.as_mut()
        {
            super::normalize_label_numbers(sections, fields.find.is_empty())?;
        }
        let native_id =
            if let Some(ids) = label_find::batch(&fields.input, &fields.find, &fields.section)? {
                NativeDrugId::LabelBatch(ids)
            } else if !fields
                .input
                .as_str()
                .parse::<DrugId>()
                .is_ok_and(|id| source.native_id(&id))
            {
                NativeDrugId::Name
            } else {
                match source {
                    DrugSource::FdaDrugRecall => NativeDrugId::Recall(
                        fields
                            .input
                            .to_string()
                            .parse()
                            .map_err(|_| QueryInvalid::new(&["source", "input"]))?,
                    ),
                    DrugSource::Civic => NativeDrugId::Civic(
                        civic_id(&fields.input.to_string())
                            .ok_or_else(|| QueryInvalid::new(&["source", "input"]))?,
                    ),
                    source => {
                        if !fields
                            .input
                            .as_str()
                            .parse::<DrugId>()
                            .is_ok_and(|id| source.accepts(&id))
                        {
                            return Err(QueryInvalid::new(&["source", "input"]));
                        }
                        if source.name_or_key(fields.input.as_str()) {
                            NativeDrugId::NameOrKey
                        } else {
                            NativeDrugId::Other
                        }
                    }
                }
            };
        if source == DrugSource::FdaDsc && native_id == NativeDrugId::Name {
            return Err(QueryInvalid::new(&["input"]));
        }
        validate_civic(&fields)?;
        Ok(Self {
            fields,
            native_id,
            implicit_source,
            requested_section_limit: None,
        })
    }
}
impl DrugGet {
    /// The most --find values one call takes; the schema and help state it.
    pub const MAX_FIND: usize = 5;
    fn with_fields(&self, fields: GetFields) -> Result<Self, QueryInvalid> {
        validate_sections(&fields)?;
        validate_civic(&fields)?;
        Ok(Self {
            fields,
            native_id: self.native_id.clone(),
            implicit_source: self.implicit_source,
            requested_section_limit: self.requested_section_limit,
        })
    }
    /// Whether this input can require exact source name resolution.
    pub fn is_name(&self) -> bool {
        matches!(self.native_id, NativeDrugId::Name | NativeDrugId::NameOrKey)
    }
    /// Interpret an unresolved MyChem key candidate as the original, literal name.
    pub fn name_candidate(&self) -> Option<Self> {
        (self.native_id == NativeDrugId::NameOrKey).then(|| Self {
            native_id: NativeDrugId::Name,
            ..self.clone()
        })
    }
    /// Whether the caller requested a drug identity by name without selecting a source.
    pub fn uses_default_identity_source(&self) -> bool {
        self.implicit_source && self.sections().is_empty() && self.is_name()
    }
    /// Whether an openFDA label get names an FDA application number, as Drugs@FDA and label
    /// replies print it, rather than a drug name.
    pub fn is_label_application(&self) -> bool {
        self.is_name()
            && self.source() == DrugSource::OpenfdaLabel
            && self
                .fields
                .input
                .as_str()
                .parse::<DrugId>()
                .is_ok_and(|id| DrugSource::Drugsfda.accepts(&id))
    }
    /// Preserve section selectors while replacing a resolved name with its native ID.
    pub fn with_native_id(&self, input: DrugId) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.input = Text::new(&input.to_string()).map_err(|_| QueryInvalid::new(&["input"]))?;
        let mut get = Self::try_from(fields)?;
        if get.native_id == NativeDrugId::NameOrKey {
            get.native_id = NativeDrugId::Other;
        }
        get.requested_section_limit = self.requested_section_limit;
        Ok(get)
    }
    /// FDA recall identity retained by the checked boundary.
    pub fn recall_number(&self) -> Option<&biodata::DrugRecallNumber> {
        match &self.native_id {
            NativeDrugId::Recall(id) => Some(id),
            _ => None,
        }
    }
    /// CIViC therapy number retained by the checked boundary.
    pub fn civic_id(&self) -> Option<std::num::NonZeroU32> {
        match self.native_id {
            NativeDrugId::Civic(id) => Some(id),
            _ => None,
        }
    }
    /// Select one exact native identity, with no sections requested.
    pub fn new(input: DrugId, source: DrugSource) -> Result<Self, QueryInvalid> {
        Self::named(
            Text::new(&input.to_string()).map_err(|_| QueryInvalid::new(&["input"]))?,
            source,
        )
    }
    /// Resolve a complete source name through the same checked boundary as CLI input.
    pub fn named(input: Text, source: DrugSource) -> Result<Self, QueryInvalid> {
        GetFields {
            input,
            source: Some(source),
            section: Box::default(),
            section_limit: None,
            section_offset: None,
            label_section: None,
            product_number: None,
            decision_from: None,
            decision_to: None,
            document_id: None,
            civic_profile: None,
            civic_kind: None,
            civic_cursor: None,
            evidence_filter: Default::default(),
            find: Box::default(),
            every_version: false,
            partner: None,
        }
        .try_into()
    }
    /// Retry a source-stated alias while preserving the requested sections and filters.
    pub fn with_name(&self, input: Text) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.input = input;
        let mut get = Self::try_from(fields)?;
        get.requested_section_limit = self.requested_section_limit;
        Ok(get)
    }
    /// Start a newly requested ingredient at its first page, keeping the filters.
    pub fn for_ingredient(&self, name: Text, partner: bool) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section_offset = None;
        fields.civic_cursor = None;
        if partner {
            fields.partner = Some(name);
        } else {
            fields.input = name;
        }
        let mut query = Self::try_from(fields)?;
        query.requested_section_limit = self.requested_section_limit;
        Ok(query)
    }
    /// Continue one native claim collection while preserving selected drug, source and section paging.
    pub fn with_civic_page(
        &self,
        profile: u64,
        kind: CivicClaimKind,
        cursor: Option<Text>,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.civic_profile = Some(profile);
        fields.civic_kind = Some(kind);
        fields.civic_cursor = cursor;
        self.with_fields(fields)
    }
    /// Continue a therapy-wide claim stream without selecting a molecular profile.
    pub fn with_civic_stream(
        &self,
        kind: CivicClaimKind,
        cursor: Option<Text>,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.civic_kind = Some(kind);
        fields.civic_cursor = cursor;
        self.with_fields(fields)
    }
    /// Selected native drug-scoped CIViC molecular profile.
    pub fn civic_profile(&self) -> Option<u64> {
        self.fields.civic_profile
    }
    /// Selected independent native claim collection.
    pub fn civic_kind(&self) -> Option<CivicClaimKind> {
        self.fields.civic_kind
    }
    /// Native evidence selectors retained across pages.
    pub fn evidence_filter(&self) -> &crate::CivicEvidenceFilter {
        &self.fields.evidence_filter
    }
    /// Original native cursor for that selected claim collection.
    pub fn civic_cursor(&self) -> Option<&Text> {
        self.fields.civic_cursor.as_ref()
    }
    /// Selected native approval document ID.
    pub fn document_id(&self) -> Option<&Text> {
        self.fields.document_id.as_ref()
    }
    /// Unchanged published identifier.
    pub fn input(&self) -> &Text {
        &self.fields.input
    }
    /// Source-native identity after name resolution.
    pub fn native_input(&self) -> Result<DrugId, QueryInvalid> {
        self.fields
            .input
            .as_str()
            .parse()
            .map_err(|_| QueryInvalid::new(&["input"]))
    }
    /// Required selected source.
    pub fn source(&self) -> DrugSource {
        self.fields.source.unwrap_or(DrugSource::Mychem)
    }
    /// Whether the source was inferred or defaulted rather than named by the caller.
    pub fn is_implicit_source(&self) -> bool {
        self.implicit_source
    }
    /// Explicit page bound; command handlers apply their existing default when absent.
    pub fn section_limit(&self) -> Option<u32> {
        self.fields.section_limit
    }
    /// Original page bound before mixed-section splitting clamped a lower-cap part.
    pub fn asked_section_limit(&self) -> Option<u32> {
        self.requested_section_limit.or(self.fields.section_limit)
    }
    /// Set a checked section page size without changing the selected source or disclosure.
    pub fn with_section_limit(&self, limit: u32) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section_limit = Some(limit);
        let mut updated = self.with_fields(fields)?;
        updated.requested_section_limit = None;
        Ok(updated)
    }
    /// Explicit section continuation offset.
    pub fn section_offset(&self) -> Option<u32> {
        self.fields.section_offset
    }
    /// Literal texts to find in the selected current-label headings.
    pub fn label_find(&self) -> &[Text] {
        &self.fields.find
    }
    /// Known openFDA SPL sets to read together, in caller order.
    pub fn label_batch(&self) -> &[DrugId] {
        match &self.native_id {
            NativeDrugId::LabelBatch(ids) => ids,
            _ => &[],
        }
    }
    /// A label history's texts, whether it reads every version, and any requested sections.
    pub fn label_history(&self) -> (&[Text], bool, Vec<super::LabelHistorySection>) {
        let sections =
            super::history::sections(self.fields.label_section.as_ref()).unwrap_or_default();
        (&self.fields.find, self.fields.every_version, sections)
    }
    /// The DDInter drug whose pairs with this drug the interactions section keeps.
    pub fn partner(&self) -> Option<&Text> {
        self.fields.partner.as_ref()
    }
}

impl DrugGet {
    /// Whether the selected source serves every requested disclosure.
    pub fn supports_sections(&self) -> bool {
        self.sections()
            .iter()
            .all(|section| self.source().sections().contains(section))
    }
    /// One request per named section and label heading, in caller order, each keeping this
    /// request's source, identity and section paging; one part for a single section.
    pub fn parts(&self) -> Result<Vec<Self>, QueryInvalid> {
        let mut parts = Vec::new();
        for section in self.sections() {
            let headings = match (section, &self.fields.label_section) {
                (DrugSection::Label, Some(headings)) => headings
                    .as_str()
                    .split(',')
                    .map(|heading| Text::new(heading.trim()).map(Some))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| QueryInvalid::new(&["label_section"]))?,
                (DrugSection::LabelHistory, heading) => vec![heading.clone()],
                _ => vec![None],
            };
            for heading in headings {
                let mut fields = self.fields.clone();
                fields.section = vec![*section].into();
                fields.label_section = heading;
                if !matches!(section, DrugSection::Label | DrugSection::LabelHistory) {
                    fields.find = Box::default();
                    fields.every_version = false;
                }
                if *section != DrugSection::Approvals {
                    fields.product_number = None;
                }
                let mut requested = self.requested_section_limit;
                if let Some(limit) = fields.section_limit {
                    let cap = super::query_validation::section_cap(&fields);
                    if limit > cap {
                        requested = requested.or(Some(limit));
                        fields.section_limit = Some(cap);
                    }
                }
                let mut part = self.with_fields(fields)?;
                part.requested_section_limit = requested;
                parts.push(part);
            }
        }
        if parts.len() <= 1 {
            return Ok(vec![self.clone()]);
        }
        Ok(parts)
    }
    /// Explicit requested disclosures.
    pub fn sections(&self) -> &[DrugSection] {
        &self.fields.section
    }

    /// Continue the same named section without changing source, identity or section selectors.
    pub fn at_section_offset(&self, offset: u32) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section_offset = Some(offset);
        self.with_fields(fields)
    }
    /// The same label-history search in another label section, read by the usual search.
    pub fn history_in(&self, label_section: Text) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.label_section = Some(label_section);
        (fields.every_version, fields.section_offset) = (false, None);
        self.with_fields(fields)
    }
    /// One worked label-history search inside a section for this application.
    pub fn history_search(&self, label_section: Text, find: Text) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section = vec![DrugSection::LabelHistory].into();
        fields.label_section = Some(label_section);
        fields.find = vec![find].into();
        fields.every_version = false;
        fields.section_limit = None;
        fields.section_offset = None;
        self.with_fields(fields)
    }
    /// Label history read in order from version `offset`, continuing a call that stopped.
    pub fn every_version_from(&self, offset: u32) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        (fields.every_version, fields.section_offset) = (true, Some(offset));
        self.with_fields(fields)
    }
    /// Exact selected native label heading.
    pub fn label_section(&self) -> Option<&Text> {
        self.fields.label_section.as_ref()
    }
    /// Inclusive Drugs@FDA submission status date window.
    pub fn decision_window(&self) -> (Option<biodata::PartialDate>, Option<biodata::PartialDate>) {
        (self.fields.decision_from, self.fields.decision_to)
    }
    /// Restrict a complete response letter lookup to one letter date, keeping the source and input.
    pub fn on_decision_date(&self, date: biodata::PartialDate) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.decision_from = Some(date);
        fields.decision_to = Some(date);
        fields.section_offset = None;
        self.with_fields(fields)
    }
    /// Exact application product selector.
    pub fn product_number(&self) -> Option<&Text> {
        self.fields.product_number.as_ref()
    }

    /// Select one named disclosure without changing the exact source identity.
    pub fn for_section(&self, section: DrugSection) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section = vec![section].into();
        self.with_fields(fields)
    }

    /// Select an explicit native label heading for the same source identity.
    pub fn for_label(&self, heading: Text) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        fields.section = vec![DrugSection::Label].into();
        fields.label_section = Some(heading);
        self.with_fields(fields)
    }
}

fn selected_source<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<DrugSource>, D::Error> {
    DrugSource::deserialize(d).map(Some)
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for DrugGet {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DrugGet".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = GetFields::json_schema(generator);
        schema.insert(
            "description".into(),
            "A source-selected drug request echoed with a native ID after name resolution, otherwise with the name as given.".into(),
        );
        // A name can stay in the echo, so the echo admits every input the parser admits.
        let text = <Text as schemars::JsonSchema>::json_schema(generator);
        if let Some(properties) = schema.get_mut("properties").and_then(|p| p.as_object_mut()) {
            properties.insert(
                "input".into(),
                schemars::json_schema!({
                    "description": "Native source ID after name resolution, otherwise the requested name as given, spaces included.",
                    "pattern": text.get("pattern"),
                    "type": "string",
                })
                .to_value(),
            );
            properties.insert(
                "source".into(),
                generator.subschema_for::<DrugSource>().to_value(),
            );
        }
        if let Some(required) = schema.get_mut("required").and_then(|r| r.as_array_mut()) {
            required.push("source".into());
        }
        schema
    }
}

/// Retrieve 2–20 drugs in caller order with bounded reply bytes and pagination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BatchFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "BatchFields"))]
pub struct DrugBatchGet {
    #[serde(flatten)]
    fields: BatchFields,
    #[serde(skip)]
    implicit_source: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct BatchFields {
    /// 2–20 published source-native identifiers or complete brand or generic names in caller order.
    #[cfg_attr(
        feature = "schema",
        schemars(length(min = 2, max = DrugBatchGet::MAX_BATCH), extend("x-positional" = 0))
    )]
    input: Box<[Text]>,
    /// Source inferred from an unambiguous requested section; otherwise MyChem. Omitted for all-markets reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<DrugSource>,
    /// Named disclosures of the selected source; empty means identity only.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-trailing-section" = true)))]
    section: Box<[DrugSection]>,
    /// Page size per item's requested section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::HELD_PAGE_MAX)))]
    section_limit: Option<u32>,
    /// Single-item section offset; rejected on multi-drug batches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    section_offset: Option<u32>,
    /// Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers), comma-separated. Only with section label or label-history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-comma-separated" = true)))]
    label_section: Option<Text>,
    /// Single-application product number; rejected on multi-drug batches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    product_number: Option<Text>,
    /// From YYYY[-MM[-DD]], inclusive. Approvals or label-history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision_from: Option<biodata::PartialDate>,
    /// To YYYY[-MM[-DD]], inclusive. Approvals or label-history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision_to: Option<biodata::PartialDate>,
    /// Single-application FDA letter PDF ID; rejected on multi-drug batches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    document_id: Option<Text>,
    /// Single-drug CIViC molecular profile; rejected on multi-drug batches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 2147483647)))]
    civic_profile: Option<u64>,
    /// CIViC collection. Evidence or assertions. Only with --source civic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    civic_kind: Option<CivicClaimKind>,
    /// Single-drug CIViC cursor; rejected on multi-drug batches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    civic_cursor: Option<Text>,
    #[serde(flatten)]
    evidence_filter: crate::CivicEvidenceFilter,
    /// Exact label text. Repeat for OR. Only with section label or label-history.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(length(max = DrugGet::MAX_FIND)))]
    find: Box<[Text]>,
    /// All label-history versions; omit for binary-halving.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    every_version: bool,
    /// Interaction partner. Only with section interactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    partner: Option<Text>,
}

crate::query::validation::checked_query!(DrugBatchGet, BatchFields);

impl TryFrom<BatchFields> for DrugBatchGet {
    type Error = QueryInvalid;

    fn try_from(mut fields: BatchFields) -> Result<Self, Self::Error> {
        if !(2..=Self::MAX_BATCH).contains(&fields.input.len()) {
            return Err(QueryInvalid::new(&["input"]));
        }
        for (present, option) in [
            (fields.document_id.is_some(), "document_id"),
            (fields.product_number.is_some(), "product_number"),
            (fields.section_offset.is_some(), "section_offset"),
            (fields.civic_profile.is_some(), "civic_profile"),
            (fields.civic_cursor.is_some(), "civic_cursor"),
        ] {
            if present {
                return Err(QueryInvalid::new(&[option, "input"]));
            }
        }
        if fields.section.is_empty()
            && fields.label_section.is_some()
            && allows_implicit_label_section(fields.source)
        {
            fields.section = Box::new([DrugSection::Label]);
        }
        if fields.section.is_empty() && fields.source == Some(DrugSource::Civic) {
            fields.section = Box::new([DrugSection::Civic]);
        }
        if fields.section.contains(&DrugSection::Markets) {
            if fields.section.as_ref() != [DrugSection::Markets] {
                return Err(QueryInvalid::new(&["section"]));
            }
            if fields
                .source
                .is_some_and(|source| !super::DrugMarketsGet::SOURCES.contains(&source))
            {
                return Err(QueryInvalid::new(&["source"])
                    .with_message(crate::ErrorMessage::DrugMarketsSourceUnknown));
            }
            if let Some(refused) = fields.extra_for_markets() {
                return Err(QueryInvalid::new(&[refused])
                    .with_message(crate::ErrorMessage::DrugMarketsSource));
            }
            return Ok(Self {
                fields,
                implicit_source: false,
            });
        }
        if fields.source == Some(DrugSource::WhoPq) {
            if !fields.section.is_empty() {
                return Err(QueryInvalid::new(&["source", "section"]));
            }
            if let Some(refused) = fields.extra_for_markets() {
                return Err(QueryInvalid::new(&[refused, "source"]));
            }
            return Ok(Self {
                fields,
                implicit_source: false,
            });
        }
        let implicit_source = fields.source.is_none();
        let source = fields
            .source
            .unwrap_or_else(|| inferred_source(&fields.section));
        fields.source = Some(source);
        fields.input = fields
            .input
            .into_vec()
            .into_iter()
            .map(|item| source.listed_case(item))
            .collect();
        if source == DrugSource::OpenfdaLabel
            && fields.section.contains(&DrugSection::Label)
            && let Some(sections) = fields.label_section.as_mut()
        {
            super::normalize_label_numbers(sections, fields.find.is_empty())?;
        }
        let batch = Self {
            fields,
            implicit_source,
        };
        for index in 0..batch.fields.input.len() {
            let _ = batch.item_request(index)?;
        }
        Ok(batch)
    }
}

impl BatchFields {
    fn extra_for_markets(&self) -> Option<&'static str> {
        if self.section_limit.is_some() {
            Some("section_limit")
        } else if self.label_section.is_some() {
            Some("label_section")
        } else if self.decision_from.is_some() {
            Some("decision_from")
        } else if self.decision_to.is_some() {
            Some("decision_to")
        } else if self.civic_kind.is_some() {
            Some("civic_kind")
        } else if !self.evidence_filter.evidence_level.is_empty() {
            Some("evidence_level")
        } else if self.evidence_filter.evidence_significance.is_some() {
            Some("evidence_significance")
        } else if self.evidence_filter.evidence_status.is_some() {
            Some("evidence_status")
        } else if !self.find.is_empty() {
            Some("find")
        } else if self.every_version {
            Some("every_version")
        } else if self.partner.is_some() {
            Some("partner")
        } else {
            None
        }
    }
}

impl DrugBatchGet {
    /// Maximum drug IDs or names accepted in one batch `get drug` call.
    pub const MAX_BATCH: usize = 20;

    /// Requested drug identifiers or names in caller order.
    pub fn input(&self) -> &[Text] {
        &self.fields.input
    }

    /// Selected or inferred drug source, if fixed across the batch (`None` for all-markets reads).
    pub fn source(&self) -> Option<DrugSource> {
        self.fields.source
    }

    /// Primary source for batch-level notices when the source is fixed, or Drugs@FDA for markets.
    pub fn primary_source(&self) -> crate::Source {
        self.fields
            .source
            .unwrap_or(if self.fields.section.as_ref() == [DrugSection::Markets] {
                DrugSource::Drugsfda
            } else {
                DrugSource::Mychem
            })
            .source()
    }

    /// Requested sections shared by every drug in the batch.
    pub fn sections(&self) -> &[DrugSection] {
        &self.fields.section
    }

    /// Whether the caller requested drug identities without selecting a source.
    pub fn uses_default_identity_source(&self) -> bool {
        self.implicit_source && self.fields.section.is_empty()
    }

    /// Build the exact scalar request for item `index`, preserving all selectors and source rules.
    pub fn item_request(&self, index: usize) -> Result<crate::Request, QueryInvalid> {
        let input = self
            .fields
            .input
            .get(index)
            .cloned()
            .ok_or_else(|| QueryInvalid::new(&["input"]))?;
        if self.fields.section.as_ref() == [DrugSection::Markets] {
            let mut query = super::DrugMarketsGet::new(input);
            if let Some(source) = self.fields.source {
                query = query.for_source(source)?;
            }
            return Ok(crate::Request::GetDrugMarkets(query));
        }
        if self.fields.source == Some(DrugSource::WhoPq) {
            return Ok(crate::Request::GetWhoMedicine(super::DrugWhoGet::new(
                input,
            )));
        }
        let single = DrugGet::try_from(GetFields {
            input,
            source: if self.implicit_source {
                None
            } else {
                self.fields.source
            },
            section: self.fields.section.clone(),
            section_limit: self.fields.section_limit,
            section_offset: None,
            label_section: self.fields.label_section.clone(),
            product_number: None,
            decision_from: self.fields.decision_from,
            decision_to: self.fields.decision_to,
            document_id: None,
            civic_profile: None,
            civic_kind: self.fields.civic_kind,
            civic_cursor: None,
            evidence_filter: self.fields.evidence_filter.clone(),
            find: self.fields.find.clone(),
            every_version: self.fields.every_version,
            partner: self.fields.partner.clone(),
        })?;
        Ok(crate::Request::GetDrug(single))
    }

    /// Build the same batch request for a checked subset of its own inputs (at least 2 items).
    pub fn with_input(&self, input: Vec<Text>) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        if self.implicit_source {
            fields.source = None;
        }
        fields.input = input.into();
        Self::try_from(fields)
    }

    /// Select one named disclosure while preserving all batch inputs and source.
    pub fn for_section(&self, section: DrugSection) -> Result<Self, QueryInvalid> {
        let mut fields = self.fields.clone();
        if self.implicit_source {
            fields.source = None;
        }
        fields.section = vec![section].into();
        Self::try_from(fields)
    }
}
