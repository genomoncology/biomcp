use crate::{Build, VariantInput, VariantNamespace};
use serde::{Deserialize, Serialize};
#[doc = " Read an rsID, CAid, clinvar:N, ClinVar accession, reference-qualified HGVS or \
    VCF-style coordinates such as 7-140753336-A-T. RCV and SCV select matching rows in the current \
    ClinVar archive. A versioned VCV requires that exact archive. \
    MyVariant identity lookups default to GRCh38; --build overrides it. \
    Chromosome genomic HGVS requires --build. Use search variant --gene BRAF --protein V600E \
    or search variant --gene PTEN --coding c.333G>T for coding changes. A gene and protein \
    phrase such as BRAF V600E searches for checked allele candidates. With civic alone, use a CIViC profile ID or exact name. \
    Every candidate remains available; source assertions do not classify the variant for the caller."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schema",
    schemars(with = "Fields", extend("x-reply-query-titles" = ["VariantGetQuery"]))
)]
pub struct VariantGet(Fields);

fn lookup_input<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<VariantInput, D::Error> {
    let input = String::deserialize(deserializer)?;
    VariantInput::lookup(&input).map_err(serde::de::Error::custom)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(deserialize = "R: serde::Deserialize<'de> + ResolverChoice")
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields<R: ResolverChoice = VariantResolver> {
    #[doc = "Variant ID, RCV/SCV, or gene and protein. With civic alone, use a CIViC profile ID or exact name."]
    #[serde(deserialize_with = "lookup_input")]
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "super::variant_input::GetLookupInput")
    )]
    input: VariantInput,
    /// Named source sections; omitted by default. Each calls its own source. all keeps bounded pages and source skips; it never enables a missing key.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(title = "Sections.", extend("x-positional" = 1)))]
    section: Box<[VariantSection]>,
    /// Rows per named source section page; omitted uses the native source default.
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32", range(min = 1, max = 50)))]
    section_limit: Option<u32>,
    /// Source rows to skip independently of identity candidate paging.
    #[serde(default)]
    section_offset: u32,
    /// Selected CIViC molecular profile for native claim paging. Only with section civic or all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 2147483647)))]
    civic_profile: Option<u64>,
    #[doc = "Tumor\nExplicit tumor context for keyed OncoKB annotation."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Oncokb)))]
    tumor_type: Option<crate::Text>,
    #[doc = "Claims\nNative CIViC claim collection within the selected profile. Only with section civic or all."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    civic_kind: Option<CivicClaimKind>,
    #[doc = "Cursor\nNative CIViC cursor, retained unchanged. Only with section civic or all."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    civic_cursor: Option<crate::Text>,
    #[serde(flatten)]
    evidence_filter: crate::CivicEvidenceFilter,
    #[doc = "Kind\nClinVar record kind: vcv, rcv or scv (one row per submission per classification area); \
        the section total counts only that kind. Only with section clinvar or all."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clinvar_kind: Option<crate::ClinvarRecordKind>,
    #[doc = "Disease\nCIViC disease name text; CIViC matches it natively against evidence and assertion diseases. Only with section civic or all."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    disease: Option<crate::Text>,
    #[doc = "Drug\nCIViC therapy name text; CIViC matches it natively against evidence and assertion therapies. Only with section civic or all."]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drug: Option<crate::Text>,
    #[doc = "Resolver.\nResolver for reference-qualified notation; never repairs the input locally."]
    #[serde(
        default = "R::default_resolver",
        skip_serializing_if = "ResolverChoice::unused"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "VariantResolver"))]
    resolver: R,
    #[doc = "Assembly\nMyVariant identity assembly defaults to GRCh38; chromosome genomic HGVS requires an explicit build."]
    #[serde(
        default,
        deserialize_with = "super::gene::present",
        skip_serializing_if = "Option::is_none"
    )]
    build: Option<Build>,
    // Preserve omission during execution while serializing the effective coordinate build.
    #[serde(skip)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    build_defaulted: bool,
    /// Candidate rows per page.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 50)))]
    limit: u32,
    /// Candidate rows to skip in source order.
    #[serde(default)]
    offset: u32,
}
fn default_section_limit() -> u32 {
    3
}
fn default_limit() -> u32 {
    10
}

/// Reply selectors retain request choices except that resolver names only an answering identity source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "VariantGet"))]
pub struct VariantGetEcho(Fields<Option<VariantResolver>>);

pub(crate) trait ResolverChoice: Serialize {
    fn default_resolver() -> Self;
    fn unused(&self) -> bool;
}
impl ResolverChoice for VariantResolver {
    fn default_resolver() -> Self {
        Self::Car
    }
    fn unused(&self) -> bool {
        false
    }
}
impl ResolverChoice for Option<VariantResolver> {
    fn default_resolver() -> Self {
        None
    }
    fn unused(&self) -> bool {
        self.is_none()
    }
}
impl VariantGet {
    /// Build a reply-only query from the identity outcome, without changing the executable request.
    pub fn answered_query(
        self,
        outcome: Option<&crate::SourceOutcome>,
        default_build: Option<Build>,
    ) -> VariantGetEcho {
        let v = self.0;
        VariantGetEcho(Fields {
            input: v.input,
            section: v.section,
            section_limit: v.section_limit,
            section_offset: v.section_offset,
            civic_profile: v.civic_profile,
            tumor_type: v.tumor_type,
            civic_kind: v.civic_kind,
            civic_cursor: v.civic_cursor,
            evidence_filter: v.evidence_filter,
            clinvar_kind: v.clinvar_kind,
            disease: v.disease,
            drug: v.drug,
            resolver: VariantResolver::answered(outcome),
            build: v.build.or(default_build),
            build_defaulted: false,
            limit: v.limit,
            offset: v.offset,
        })
    }
}

crate::query::validation::checked_query!(VariantGet, Fields);
impl TryFrom<Fields> for VariantGet {
    type Error = super::gene::QueryInvalid;
    fn try_from(mut fields: Fields) -> Result<Self, Self::Error> {
        fields.input = fields
            .input
            .for_get(fields.section.as_ref() == [VariantSection::Civic])
            .map_err(|_| super::gene::QueryInvalid::new(&["input"]))?;
        let civic_section = fields
            .section
            .iter()
            .any(|s| matches!(s, VariantSection::Civic | VariantSection::All));
        let civic_filtered =
            !fields.evidence_filter.is_empty() || fields.disease.is_some() || fields.drug.is_some();
        if civic_filtered && !civic_section {
            return Err(super::gene::QueryInvalid::new(&[
                "evidence_level",
                "evidence_status",
                "evidence_significance",
                "disease",
                "drug",
                "civic_kind",
                "section",
            ]));
        }
        if fields.clinvar_kind.is_some()
            && !fields
                .section
                .iter()
                .any(|s| matches!(s, VariantSection::Clinvar | VariantSection::All))
        {
            return Err(super::gene::QueryInvalid::new(&["clinvar_kind", "section"]));
        }
        if !(1..=50).contains(&fields.limit) {
            return Err(super::gene::QueryInvalid::new(&["limit"]));
        }
        if fields.input.protein().is_some() && fields.offset >= crate::VariantSearch::MAX_RESULTS {
            return Err(super::gene::QueryInvalid::new(&["offset"]));
        }
        if fields.section_limit.is_some_and(|n| !(1..=50).contains(&n)) {
            return Err(super::gene::QueryInvalid::new(&["section_limit"]));
        }
        civic_selectors(&fields, civic_section)?;
        // OncoKB's key, build and tumor checks run with the section (1004): a missing key
        // skips it like any licensed section, and missing context names its help step.
        let build = fields.build.filter(|_| !fields.build_defaulted);
        let mut query = Self::new(fields.input, fields.resolver, build)?;
        query.0.tumor_type = fields.tumor_type;
        query.0.civic_profile = fields.civic_profile;
        query.0.civic_kind = fields.civic_kind;
        query.0.civic_cursor = fields.civic_cursor;
        query.0.evidence_filter = fields.evidence_filter;
        query.0.clinvar_kind = fields.clinvar_kind;
        query.0.disease = fields.disease;
        query.0.drug = fields.drug;
        query.0.section_limit = fields.section_limit;
        query.0.section_offset = fields.section_offset;
        query.0.section = fields.section;
        query.0.limit = fields.limit;
        query.0.offset = fields.offset;
        Ok(query)
    }
}
/// CIViC profile, kind and cursor go together, and only with the CIViC section.
fn civic_selectors(fields: &Fields, civic_section: bool) -> Result<(), super::gene::QueryInvalid> {
    if fields
        .civic_profile
        .is_some_and(|id| id == 0 || id > i32::MAX as u64)
    {
        return Err(super::gene::QueryInvalid::new(&["civic_profile"]));
    }
    // A profile ID or exact profile name already selects the profile (1251).
    let profile_input = fields.input.namespace() == VariantNamespace::CivicProfile;
    if (fields.civic_profile.is_some() && fields.civic_kind.is_none())
        || (fields.civic_kind.is_some() && fields.civic_profile.is_none() && !profile_input)
    {
        return Err(super::gene::QueryInvalid::new(&[
            "civic_profile",
            "civic_kind",
        ]));
    }
    if profile_input
        && let (Some(profile), Ok(id)) =
            (fields.civic_profile, fields.input.as_str().parse::<u64>())
        && profile != id
    {
        return Err(super::gene::QueryInvalid::new(&["input", "civic_profile"]));
    }
    if fields.civic_cursor.is_some() && fields.civic_profile.is_none() {
        return Err(super::gene::QueryInvalid::new(&[
            "civic_cursor",
            "civic_profile",
        ]));
    }
    if fields.civic_profile.is_some() && !civic_section {
        return Err(super::gene::QueryInvalid::new(&[
            "civic_profile",
            "section",
        ]));
    }
    Ok(())
}
impl VariantGet {
    /// Default identity lookup assembly; --build overrides this setting.
    pub const DEFAULT_BUILD: Build = Build::GRCh38;
    /// Check coordinate assembly and preserve resolver choice.
    pub fn new(
        input: VariantInput,
        resolver: VariantResolver,
        build: Option<Build>,
    ) -> Result<Self, super::gene::QueryInvalid> {
        let build_defaulted = build.is_none() && input.coordinate_form();
        let build = build.or_else(|| build_defaulted.then_some(Self::DEFAULT_BUILD));
        if input.namespace() == VariantNamespace::Unsupported && input.clinvar_assertion().is_none()
        {
            return Err(super::gene::QueryInvalid::new(&["input"]));
        }
        if input.protein().is_some() && resolver != VariantResolver::Car {
            return Err(super::gene::QueryInvalid::new(&["input", "resolver"]));
        }
        if resolver == VariantResolver::Variantvalidator && build.is_none() {
            return Err(super::gene::QueryInvalid::new(&["resolver", "build"]));
        }
        if build.is_some_and(|b| !matches!(b, Build::GRCh37 | Build::GRCh38)) {
            return Err(super::gene::QueryInvalid::new(&["build"]));
        }
        if input.namespace() == VariantNamespace::Chromosome && build.is_none() {
            return Err(super::gene::QueryInvalid::new(&["input", "build"]));
        }
        Ok(Self(Fields {
            input,
            section: Box::default(),
            section_limit: None,
            section_offset: 0,
            civic_profile: None,
            tumor_type: None,
            civic_kind: None,
            civic_cursor: None,
            evidence_filter: Default::default(),
            clinvar_kind: None,
            disease: None,
            drug: None,
            resolver,
            build,
            build_defaulted,
            limit: default_limit(),
            offset: 0,
        }))
    }
    /// Read shorthand using the same selectors, assembly and page as variant search.
    pub fn shorthand_search(&self) -> Option<crate::VariantSearch> {
        let (gene, protein) = self.input().protein()?;
        crate::VariantSearch::for_shorthand(
            gene.clone(),
            protein.clone(),
            Some(self.myvariant_build()),
            self.limit(),
            self.offset(),
        )
    }
    /// Explicit section selection; an empty list means identity only.
    pub fn sections(&self) -> &[VariantSection] {
        &self.0.section
    }
    /// Keep the input and page selectors while choosing sections.
    pub fn with_sections(mut self, sections: Box<[VariantSection]>) -> Self {
        self.0.section = sections;
        self
    }
    /// Select one section with its own filters and the existing page selectors.
    pub fn for_section(&self, section: VariantSection) -> Self {
        let mut query = self.clone();
        let fields = &mut query.0;
        fields.section = Box::new([section]);
        if !matches!(section, VariantSection::Civic | VariantSection::All) {
            fields.civic_profile = None;
            fields.civic_kind = None;
            fields.civic_cursor = None;
            fields.evidence_filter = Default::default();
            fields.disease = None;
            fields.drug = None;
        }
        if !matches!(section, VariantSection::Clinvar | VariantSection::All) {
            fields.clinvar_kind = None;
        }
        query
    }
    /// Caller tumor context, never inferred from an allele or gene.
    pub fn tumor_type(&self) -> Option<&crate::Text> {
        self.0.tumor_type.as_ref()
    }
    /// Supply explicit tumor context while checking the same public request rules.
    pub fn with_tumor_type(
        mut self,
        tumor: crate::Text,
    ) -> Result<Self, super::gene::QueryInvalid> {
        self.0.tumor_type = Some(tumor);
        self.0.try_into()
    }
    /// Selected native CIViC profile.
    pub fn civic_profile(&self) -> Option<u64> {
        self.0.civic_profile
    }
    /// Selected native CIViC claim collection.
    pub fn civic_kind(&self) -> Option<CivicClaimKind> {
        self.0.civic_kind
    }
    /// Selected ClinVar record kind.
    pub fn clinvar_kind(&self) -> Option<crate::ClinvarRecordKind> {
        self.0.clinvar_kind
    }
    /// Native evidence selectors retained across pages.
    pub fn evidence_filter(&self) -> &crate::CivicEvidenceFilter {
        &self.0.evidence_filter
    }
    /// CIViC disease name text matched natively by the source.
    pub fn disease(&self) -> Option<&crate::Text> {
        self.0.disease.as_ref()
    }
    /// CIViC therapy name text matched natively by the source.
    pub fn drug(&self) -> Option<&crate::Text> {
        self.0.drug.as_ref()
    }
    /// Selected native CIViC cursor.
    pub fn civic_cursor(&self) -> Option<&crate::Text> {
        self.0.civic_cursor.as_ref()
    }
    /// Continue a native CIViC collection without changing identity page selectors.
    pub fn with_civic_page(
        &self,
        profile: u64,
        kind: CivicClaimKind,
        cursor: Option<crate::Text>,
    ) -> Result<Self, super::gene::QueryInvalid> {
        let mut fields = self.0.clone();
        if fields.input.namespace() == VariantNamespace::CivicProfile {
            fields.input = VariantInput::lookup(&profile.to_string())
                .map_err(|_| super::gene::QueryInvalid::new(&["input"]))?;
        }
        fields.civic_profile = Some(profile);
        fields.civic_kind = Some(kind);
        fields.civic_cursor = cursor;
        fields.try_into()
    }
    /// Pin a source candidate without changing section paging or source selectors.
    pub fn for_candidate(&self, input: VariantInput) -> Result<Self, super::gene::QueryInvalid> {
        let mut fields = self.0.clone();
        fields.input = input;
        fields.build_defaulted = false;
        fields.offset = 0;
        fields.try_into()
    }
    /// The same gene-and-change lookup under another gene, such as one HGNC candidate for an
    /// alias that names several genes (1413).
    pub fn with_shorthand_gene(&self, gene: &crate::GeneSymbol) -> Option<Self> {
        let (_, protein) = self.input().protein()?;
        let mut fields = self.0.clone();
        fields.input = VariantInput::lookup(&format!("{} {protein}", gene.as_str())).ok()?;
        fields.offset = 0;
        fields.try_into().ok()
    }
    /// Get the CIViC profile with this name, keeping the claim kind and filters; the selected
    /// profile, cursor and section offset belong to the old input and are dropped (1252).
    pub fn for_profile_name(&self, name: &str) -> Result<Self, super::gene::QueryInvalid> {
        let mut fields = self.0.clone();
        fields.input =
            VariantInput::lookup(name).map_err(|_| super::gene::QueryInvalid::new(&["input"]))?;
        fields.civic_profile = None;
        fields.civic_cursor = None;
        fields.section_offset = 0;
        fields.offset = 0;
        fields.try_into()
    }
    /// Select an assembly through the same checked request boundary.
    pub fn with_build(&self, build: Build) -> Result<Self, super::gene::QueryInvalid> {
        let mut fields = self.0.clone();
        fields.build = Some(build);
        fields.build_defaulted = false;
        fields.try_into()
    }
    /// Named section rows per page.
    pub fn section_limit(&self) -> u32 {
        self.0.section_limit.unwrap_or_else(default_section_limit)
    }
    /// Named section rows per page when the caller chose them.
    pub fn requested_section_limit(&self) -> Option<u32> {
        self.0.section_limit
    }
    /// Assertion rows per page, using the selected source's default when omitted.
    pub fn assertion_limit(&self, source: crate::AssertionSource) -> u32 {
        self.0
            .section_limit
            .unwrap_or_else(|| source.default_limit())
    }
    /// Named section rows to skip.
    pub fn section_offset(&self) -> u32 {
        self.0.section_offset
    }
    /// Page source rows without changing the selected identity candidate page.
    pub fn at_section_offset(&self, offset: u32) -> Self {
        let mut q = self.clone();
        q.0.section_offset = offset;
        q
    }
    /// Candidate rows per page.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Candidate page offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }

    /// Unchanged checked identifier.
    pub fn input(&self) -> &VariantInput {
        &self.0.input
    }
    /// Explicit resolver service.
    pub fn resolver(&self) -> VariantResolver {
        self.0.resolver
    }
    /// Assembly selected for a MyVariant identity request.
    pub fn myvariant_build(&self) -> Build {
        self.build().unwrap_or(Self::DEFAULT_BUILD)
    }
    /// Assembly selected by the caller or defaulted for coordinate input.
    pub fn build(&self) -> Option<Build> {
        self.0.build
    }
    /// Whether BioMCP selected the assembly for the coordinate input.
    pub fn build_defaulted(&self) -> bool {
        self.0.build_defaulted
    }
}
impl crate::Paged for VariantGet {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
}

biodata::wire_enum! {
    /// Explicit source service for reference-qualified notation.
    VariantResolver {
        /// ClinGen Allele Registry.
        Car => "car",
        /// Mutalyzer.
        Mutalyzer => "mutalyzer",
        /// VariantValidator.
        Variantvalidator => "variantvalidator",
    }
}
impl VariantResolver {
    /// An identity source that supplied a current or stale answer; failed or unused resolvers are omitted.
    pub fn answered(outcome: Option<&crate::SourceOutcome>) -> Option<Self> {
        let outcome = outcome
            .filter(|v| matches!(v.state, crate::SourceState::Ok | crate::SourceState::Stale))?;
        match outcome.source {
            crate::Source::AlleleRegistry => Some(Self::Car),
            crate::Source::Mutalyzer => Some(Self::Mutalyzer),
            crate::Source::VariantValidator => Some(Self::Variantvalidator),
            _ => None,
        }
    }
    /// Declared source policy for the selected service.
    pub fn source(self) -> crate::Source {
        match self {
            Self::Car => crate::Source::AlleleRegistry,
            Self::Mutalyzer => crate::Source::Mutalyzer,
            Self::Variantvalidator => crate::Source::VariantValidator,
        }
    }
}
biodata::canonical_enum! {
    /// Named variant source sections, without automatic expansion of identity cards.
    VariantSection, SourceUnknown {
        /// ClinVar native assertions.
        Clinvar => "clinvar",
        /// ClinGen native assertions.
        Erepo => "erepo",
        /// gnomAD population observations.
        Population => "population",
        /// GWAS Catalog associations.
        Gwas => "gwas",
        /// CIViC molecular-profile evidence.
        Civic => "civic",
        /// Keyed AlphaGenome native numeric scorer values.
        AlphaGenome => "alphagenome",
        /// Keyed OncoKB annotation with explicit tumor context and build.
        Oncokb => "oncokb",
        /// Cancer Hotspots candidate residue counts; no established exact allele join or clinical actionability.
        Hotspots => "hotspots",
        /// MyVariant source predictor scores.
        Predict => "predict",
        /// MyVariant conservation scores.
        Conservation => "conservation",
        /// Historical COSMIC fragments carried by MyVariant; parent-to-fragment allele identity remains unverified.
        Cosmic => "cosmic",
        /// Every implemented variant section.
        All => "all",
    }
}
biodata::wire_enum! {
    /// CIViC native claim collection.
    CivicClaimKind {
        /// Native evidence items.
        Evidence=>"evidence",
        /// Native assertions.
        Assertions=>"assertions",
    }
}

impl VariantSection {
    /// Direct publisher; component sections retain their MyVariant route.
    pub const fn direct_source(self) -> Option<crate::Source> {
        use crate::Source;
        match self {
            Self::Clinvar => Some(Source::ClinVar),
            Self::Erepo => Some(Source::Erepo),
            Self::Population => Some(Source::Gnomad),
            Self::Gwas => Some(Source::Gwas),
            Self::Civic => Some(Source::Civic),
            Self::Oncokb => Some(Source::Oncokb),
            Self::AlphaGenome => Some(Source::AlphaGenome),
            Self::Hotspots => Some(Source::CancerHotspots),
            Self::Predict | Self::Conservation | Self::Cosmic | Self::All => None,
        }
    }
}
