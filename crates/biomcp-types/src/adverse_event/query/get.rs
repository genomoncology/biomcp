//! Exact report identity and section paging for adverse-event reads.
use super::{default_limit, default_source};
use crate::{AdverseEventSection, AdverseEventSource, QueryInvalid};
use biodata::{ReportId, Text};
use serde::{Deserialize, Serialize};

/// Exact native report identity and an optional independently paged section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GetFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "GetFields"))]
pub struct AdverseEventGet(GetFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct GetFields {
    /// Published report ID with no source prefix.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    id: ReportId,
    /// FAERS by default; MAUDE is explicit.
    #[serde(default = "default_source")]
    #[cfg_attr(feature = "schema", schemars(with="str", extend("enum"=["faers", "maude"])))]
    source: AdverseEventSource,
    #[doc = "FAERS owns drugs, reactions and identifiers; MAUDE owns devices and narrative. \
        openFDA's public FAERS data carries no case narrative; the FAERS card's case_event_date \
        holds the case event date. Omitted means card only."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 1)))]
    section: Option<AdverseEventSection>,
    /// Checked retained report snapshot for provider-free continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    snapshot: Option<Text>,
    /// Absolute source-array index; required only for identifier sections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drug_index: Option<u32>,
    /// Whole source rows per section page.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::HELD_PAGE_MAX)))]
    section_limit: u32,
    /// Offset within the selected native section.
    #[serde(default)]
    section_offset: u32,
}
crate::query::validation::checked_query!(AdverseEventGet, GetFields);
impl TryFrom<GetFields> for AdverseEventGet {
    type Error = QueryInvalid;
    fn try_from(v: GetFields) -> Result<Self, Self::Error> {
        if v.source == AdverseEventSource::Vaers {
            return Err(QueryInvalid::new(&["source"]));
        }
        if v.source == AdverseEventSource::Maude
            && !v.id.as_str().bytes().all(|b| b.is_ascii_digit())
        {
            return Err(QueryInvalid::new(&["source", "id"]));
        }
        if !(1..=crate::HELD_PAGE_MAX).contains(&v.section_limit) {
            return Err(QueryInvalid::new(&["section_limit"]));
        }
        if v.section.is_some_and(|s| s.source() != v.source) {
            return Err(QueryInvalid::new(&["section", "source"]));
        }
        if v.drug_index.is_some() != v.section.is_some_and(AdverseEventSection::is_identifier) {
            return Err(QueryInvalid::new(&["drug_index", "section"]));
        }
        Ok(Self(v))
    }
}
impl AdverseEventGet {
    /// Check a source-owned report identity with the default card bounds.
    pub fn new(id: ReportId, source: AdverseEventSource) -> Result<Self, QueryInvalid> {
        Self::try_from(GetFields {
            id,
            source,
            section: None,
            snapshot: None,
            drug_index: None,
            section_limit: default_limit(),
            section_offset: 0,
        })
    }

    /// Exact published identity.
    pub fn id(&self) -> &ReportId {
        &self.0.id
    }
    /// Explicit family.
    pub fn source(&self) -> AdverseEventSource {
        self.0.source
    }
    /// Named section.
    pub fn section(&self) -> Option<AdverseEventSection> {
        self.0.section
    }
    /// Retained report identity, absent for an initial get.
    pub fn snapshot(&self) -> Option<&Text> {
        self.0.snapshot.as_ref()
    }
    /// Bind all subsequent section pages to this checked report.
    pub fn with_snapshot(&self, snapshot: Text) -> Self {
        let mut q = self.clone();
        q.0.snapshot = Some(snapshot);
        q
    }

    /// Absolute native drug index, only for identifier sections.
    pub fn drug_index(&self) -> Option<u32> {
        self.0.drug_index
    }
    /// Whole row limit.
    pub fn section_limit(&self) -> u32 {
        self.0.section_limit
    }
    /// Native section offset.
    pub fn section_offset(&self) -> u32 {
        self.0.section_offset
    }
    /// Continue while preserving source, identity and drug index.
    pub fn at_section_offset(&self, offset: u32) -> Self {
        let mut q = self.clone();
        q.0.section_offset = offset;
        q
    }
    /// Select a section through the same validation used at deserialization.
    pub fn with_section(
        &self,
        section: AdverseEventSection,
        drug_index: Option<u32>,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.section = Some(section);
        fields.drug_index = drug_index;
        fields.section_offset = 0;
        fields.try_into()
    }
}
impl crate::Paged for AdverseEventGet {
    type Offset = ();
    fn set_page_offset(&mut self, _offset: Self::Offset) {
        self.0.section_offset = 0;
    }
    fn clear_page_context(&mut self) {
        self.0.snapshot = None;
    }
}
