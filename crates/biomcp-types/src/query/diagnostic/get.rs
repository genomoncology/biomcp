use super::DiagnosticId;
use super::{DiagnosticGetSource, DiagnosticSection, QueryInvalid, limit};
use biodata::{GtrTestId, PmaSupplement, Text};
use serde::{Deserialize, Serialize};
/// Get one source record or supported section. A listing is not authorization; a companion row is not a treatment recommendation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GetFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "GetFields"))]
pub struct DiagnosticGet {
    #[serde(flatten)]
    fields: GetFields<DiagnosticId>,
    #[serde(skip)]
    record: Text,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "GetFields"))]
struct GetFields<I = Text> {
    /// Native identity. Omit the GTR version to look up the current version.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    id: I,
    /// Explicit source: GTR accession with optional version, WHO Product ID, PMA P number,
    /// 510(k) K or De Novo DEN number or device recall Z-NNNN-YYYY or Z-NNNN-YY.
    source: DiagnosticGetSource,
    /// GTR: genes, conditions, methods. PMA: regulatory, supplements, summary.
    /// WHO, 510(k) and device recalls have no sections; omit for the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 1)))]
    section: Option<DiagnosticSection>,
    /// Exact native PMA supplement; absent selects the base row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supplement: Option<PmaSupplement>,
    /// Maximum native rows; omitted means five rows, or one regulatory fragment.
    #[serde(
        default,
        deserialize_with = "super::super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32", range(min = 1, max = crate::HELD_PAGE_MAX)))]
    section_limit: Option<u32>,
    /// Zero-based native row or fragment offset.
    #[serde(default)]
    section_offset: u32,
    /// PMA summary: case-insensitive literal text to find; section offset then counts passages.
    #[serde(
        default,
        deserialize_with = "super::super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    find: Option<Text>,
    /// Immutable stored bundle revision retained by a continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bundle_revision: Option<Text>,
}
crate::query::validation::checked_query!(DiagnosticGet, GetFields);
impl TryFrom<GetFields> for DiagnosticGet {
    type Error = QueryInvalid;
    fn try_from(v: GetFields) -> Result<Self, Self::Error> {
        let invalid = || QueryInvalid::new(&["id", "source"]);
        let id = match v.source {
            DiagnosticGetSource::Gtr => DiagnosticId::gtr(&v.id).ok_or_else(invalid)?,
            DiagnosticGetSource::WhoIvd => {
                DiagnosticId::Who(v.id.as_str().parse().map_err(|_| invalid())?)
            }
            DiagnosticGetSource::FdaPma => {
                let input = v.id.as_str();
                match DiagnosticId::humanitarian_device(input) {
                    Some(id) => DiagnosticId::HumanitarianDevice(id),
                    None => DiagnosticId::Pma(input.parse().map_err(|_| invalid())?),
                }
            }
            DiagnosticGetSource::FdaDeviceRecall => {
                DiagnosticId::Recall(v.id.as_str().parse().map_err(|_| invalid())?)
            }
            DiagnosticGetSource::Fda510k => {
                // openFDA's 510(k) endpoint holds K numbers and De Novo DEN numbers.
                if !["K", "DEN"].iter().any(|p| v.id.as_str().starts_with(p)) {
                    return Err(invalid());
                }
                DiagnosticId::Clearance(v.id.as_str().parse().map_err(|_| invalid())?)
            }
        };
        validate_source(&v)?;
        if v.section_limit
            .is_some_and(|v| !(1..=crate::HELD_PAGE_MAX).contains(&v))
        {
            return Err(QueryInvalid::new(&["section_limit"]));
        }
        Ok(Self {
            record: v.id,
            fields: GetFields {
                id,
                source: v.source,
                section: v.section,
                supplement: v.supplement,
                section_limit: v.section_limit,
                section_offset: v.section_offset,
                find: v.find,
                bundle_revision: v.bundle_revision,
            },
        })
    }
}
impl DiagnosticGet {
    /// Check a source record and optional PMA supplement with the card defaults.
    pub fn new(
        id: Text,
        source: DiagnosticGetSource,
        supplement: Option<PmaSupplement>,
    ) -> Result<Self, QueryInvalid> {
        Self::try_from(GetFields {
            id,
            source,
            section: None,
            supplement,
            section_limit: None,
            section_offset: 0,
            find: None,
            bundle_revision: None,
        })
    }

    /// Checked source identity or GTR accession.
    pub fn id(&self) -> &DiagnosticId {
        &self.fields.id
    }
    /// Original edge-admitted spelling for source record attribution.
    pub fn record(&self) -> &Text {
        &self.record
    }
    /// Native recall identity parsed once by the checked input boundary.
    pub fn recall_number(&self) -> Option<&biodata::DeviceRecallNumber> {
        match self.id() {
            DiagnosticId::Recall(id) => Some(id),
            _ => None,
        }
    }
    /// Explicit selected source.
    pub fn source(&self) -> DiagnosticGetSource {
        self.fields.source
    }
    /// One supported named page.
    pub fn section(&self) -> Option<DiagnosticSection> {
        self.fields.section
    }
    /// Explicit selected supplement, absent for the base.
    pub fn supplement(&self) -> Option<&PmaSupplement> {
        self.fields.supplement.as_ref()
    }
    /// Maximum rows or fragments per section page.
    pub fn section_limit(&self) -> u32 {
        self.fields.section_limit.unwrap_or_else(|| {
            if self.fields.section == Some(DiagnosticSection::Regulatory) {
                1
            } else {
                limit()
            }
        })
    }
    /// Native row or text-fragment offset.
    pub fn section_offset(&self) -> u32 {
        self.fields.section_offset
    }
    /// Literal PMA summary text to find, absent for fragment reading.
    pub fn find(&self) -> Option<&Text> {
        self.fields.find.as_ref()
    }
    /// Stored source snapshot.
    pub fn bundle_revision(&self) -> Option<&Text> {
        self.fields.bundle_revision.as_ref()
    }
    /// Continue the exact selected section and record.
    pub fn at_section_offset(&self, offset: u32) -> Self {
        let mut q = self.clone();
        q.fields.section_offset = offset;
        q
    }
    /// Select a supported section; invalid source combinations remain refused.
    pub fn with_section(&self, section: DiagnosticSection) -> Result<Self, QueryInvalid> {
        let mut q = self.fields.clone();
        q.section = Some(section);
        q.section_offset = 0;
        q.find = None;
        validate_source(&q)?;
        Ok(Self {
            fields: q,
            record: self.record.clone(),
        })
    }
    /// Open a base or supplemental card with the original constructor defaults.
    pub fn with_supplement(&self, supplement: Option<PmaSupplement>) -> Result<Self, QueryInvalid> {
        let fields = GetFields {
            id: self.fields.id.clone(),
            source: self.source(),
            section: None,
            supplement,
            section_limit: None,
            section_offset: 0,
            find: None,
            bundle_revision: None,
        };
        validate_source(&fields)?;
        Ok(Self {
            fields,
            record: self.record.clone(),
        })
    }
    /// Use an exact version of the requested GTR accession in a follow-up.
    pub fn with_gtr_version(&self, id: &GtrTestId) -> Self {
        let mut q = self.clone();
        if matches!(&q.fields.id, DiagnosticId::GtrAccession(accession)
            if id.as_str().split_once('.').is_some_and(|(base, _)| base == accession.as_str()))
        {
            q.fields.id = DiagnosticId::Gtr(id.clone());
        }
        q
    }

    /// Bind the selected record to one immutable stored revision.
    pub fn with_bundle_revision(&self, revision: Text) -> Self {
        let mut q = self.clone();
        q.fields.bundle_revision = Some(revision);
        q
    }
}

fn validate_source<I>(v: &GetFields<I>) -> Result<(), QueryInvalid> {
    let valid_section = v
        .section
        .is_none_or(|section| v.source.sections().contains(&section));

    if !valid_section {
        return Err(QueryInvalid::new(&["section", "source"]));
    }
    if v.find.is_some() && v.section != Some(DiagnosticSection::Summary) {
        return Err(QueryInvalid::new(&["find", "section"]));
    }
    if v.source != DiagnosticGetSource::FdaPma && v.supplement.is_some() {
        return Err(QueryInvalid::new(&["supplement", "source"]));
    }
    if v.supplement.is_some()
        && matches!(
            v.section,
            Some(DiagnosticSection::Supplements | DiagnosticSection::Summary)
        )
    {
        return Err(QueryInvalid::new(&["supplement", "section"]));
    }
    if matches!(
        v.source,
        DiagnosticGetSource::WhoIvd
            | DiagnosticGetSource::Fda510k
            | DiagnosticGetSource::FdaDeviceRecall
    ) {
        if v.section_limit.is_some() {
            return Err(QueryInvalid::new(&["section_limit", "source"]));
        }
        if v.section_offset != 0 {
            return Err(QueryInvalid::new(&["section_offset", "source"]));
        }
    }
    if matches!(
        v.source,
        DiagnosticGetSource::Fda510k | DiagnosticGetSource::FdaDeviceRecall
    ) && v.bundle_revision.is_some()
    {
        return Err(QueryInvalid::new(&["bundle_revision", "source"]));
    }
    Ok(())
}
