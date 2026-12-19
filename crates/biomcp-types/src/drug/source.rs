use super::DrugSection;
use biodata::{DrugId, Text};
use serde::{Deserialize, Serialize};
/// One explicitly selected record source; omitted search source means MyChem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "&'static str")]
pub enum DrugSource {
    /// WHO finished pharmaceutical product prequalification.
    WhoPq,
    /// FDA native drug recall records.
    FdaDrugRecall,
    /// openFDA published Complete Response Letters.
    FdaCrl,
    /// MyChem candidate identity.
    Mychem,
    /// ChEMBL native records.
    Chembl,
    /// Open Targets native drug records.
    Opentargets,
    /// CIViC therapy records, sharing the existing canonical source name.
    Civic,
    /// openFDA SPL label records.
    OpenfdaLabel,
    /// Drugs@FDA native applications.
    Drugsfda,
    /// EMA native medicines.
    Ema,
    /// DDInter native bundle records.
    Ddinter,
    /// WHO Model List of Essential Medicines listings from the WHO eEML.
    WhoEml,
    /// FDA Drug Safety Communications.
    FdaDsc,
    /// FDA potential safety signals (search only).
    FdaSafetySignals,
    /// FDA withdrawn cancer accelerated approvals (search only).
    FdaWithdrawnApprovals,
    /// FDA Purple Book licensed biologics (search only).
    PurpleBook,
}
impl DrugSource {
    /// Every retained drug source; registry bindings use these canonical values.
    pub const ALL: [Self; 16] = [
        Self::WhoPq,
        Self::FdaDrugRecall,
        Self::FdaCrl,
        Self::Mychem,
        Self::Chembl,
        Self::Opentargets,
        Self::Civic,
        Self::OpenfdaLabel,
        Self::Drugsfda,
        Self::Ema,
        Self::Ddinter,
        Self::WhoEml,
        Self::FdaDsc,
        Self::FdaSafetySignals,
        Self::FdaWithdrawnApprovals,
        Self::PurpleBook,
    ];
    /// Whether the public get command has a form for this source.
    pub(super) const fn supports_get(self) -> bool {
        !matches!(
            self,
            Self::PurpleBook | Self::FdaSafetySignals | Self::FdaWithdrawnApprovals
        )
    }
    /// Canonical source spelling, reusing an existing source identity when present.
    pub fn as_str(self) -> &'static str {
        self.source().into()
    }
    /// Shared transport identity, also owning the canonical source spelling.
    pub const fn source(self) -> crate::Source {
        match self {
            Self::FdaDrugRecall => crate::Source::FdaDrugRecall,
            Self::FdaCrl => crate::Source::FdaCrl,
            Self::WhoPq => crate::Source::WhoPq,
            Self::Mychem => crate::Source::Mychem,
            Self::Chembl => crate::Source::Chembl,
            Self::Opentargets => crate::Source::Opentargets,
            Self::Civic => crate::Source::Civic,
            Self::OpenfdaLabel => crate::Source::OpenfdaLabel,
            Self::Drugsfda => crate::Source::Drugsfda,
            Self::Ema => crate::Source::Ema,
            Self::Ddinter => crate::Source::Ddinter,
            Self::WhoEml => crate::Source::WhoEml,
            Self::FdaDsc => crate::Source::FdaDsc,
            Self::FdaSafetySignals => crate::Source::FdaSafetySignals,
            Self::FdaWithdrawnApprovals => crate::Source::FdaWithdrawnApprovals,
            Self::PurpleBook => crate::Source::PurpleBook,
        }
    }
}
impl From<DrugSource> for &'static str {
    fn from(value: DrugSource) -> Self {
        value.as_str()
    }
}
impl std::str::FromStr for DrugSource {
    type Err = biodata::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|source| source.as_str() == value)
            .ok_or(biodata::Error::SourceUnknown)
    }
}
impl TryFrom<String> for DrugSource {
    type Error = biodata::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}
impl std::fmt::Display for DrugSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for DrugSource {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DrugSource".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        Self::selector_schema(|_| true)
    }
}

#[cfg(feature = "schema")]
impl DrugSource {
    pub(super) fn selector_schema(supports: impl Fn(Self) -> bool) -> schemars::Schema {
        let names = Self::ALL
            .into_iter()
            .filter(|source| supports(*source))
            .map(Self::as_str)
            .collect::<Vec<_>>();
        schemars::json_schema!({"description":"A supported drug data source.",
            "type":"string", "enum":names, "x-enum-open":true})
    }
}

impl DrugSource {
    /// Named disclosures actually served by this source's exact-ID endpoint.
    pub fn sections(self) -> &'static [super::DrugSection] {
        use super::DrugSection::{
            Approvals, Civic, EssentialMedicines, Indications, Interactions, Label, LabelHistory,
            Regulatory, Targets, Xrefs,
        };
        match self {
            Self::Mychem => &[Xrefs],
            Self::Chembl => &[Targets, Indications, Xrefs],
            Self::Opentargets => &[Targets, Indications, Regulatory],
            Self::Civic => &[Civic],
            Self::OpenfdaLabel => &[Label],
            Self::Drugsfda => &[Approvals, LabelHistory],
            Self::Ema => &[Regulatory, Label],
            Self::Ddinter => &[Interactions],
            Self::WhoEml => &[EssentialMedicines],
            Self::WhoPq
            | Self::FdaDrugRecall
            | Self::FdaCrl
            | Self::FdaDsc
            | Self::FdaSafetySignals
            | Self::FdaWithdrawnApprovals
            | Self::PurpleBook => &[],
        }
    }
}

impl DrugSource {
    /// Check only published ID grammar for this endpoint, without inferring identity level or joining records.
    pub fn accepts(self, id: &DrugId) -> bool {
        let id = id.to_string();
        if id.split_once(':').is_some_and(|(prefix, _)| {
            Self::ALL
                .into_iter()
                .any(|source| source.as_str().eq_ignore_ascii_case(prefix))
        }) {
            return false;
        }
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        match self {
            Self::FdaDrugRecall => id.parse::<biodata::DrugRecallNumber>().is_ok(),
            Self::WhoPq
            | Self::PurpleBook
            | Self::FdaSafetySignals
            | Self::FdaWithdrawnApprovals => false,
            Self::Mychem => true,
            Self::Chembl | Self::Opentargets => id.strip_prefix("CHEMBL").is_some_and(digits),
            Self::Civic => civic_id(&id).is_some(),
            Self::Ddinter => id.strip_prefix("DDInter").is_some_and(digits),
            // An eEML medicine number, as its page address states it.
            Self::WhoEml => digits(&id),
            Self::Drugsfda => ["NDA", "ANDA", "BLA"].iter().any(|p| {
                id.strip_prefix(p)
                    .is_some_and(|s| s.len() == 6 && digits(s))
            }),
            Self::FdaCrl => {
                super::parse_crl_application(&id).is_some()
                    || id.len() > 4
                        && id
                            .as_bytes()
                            .get(id.len() - 4..)
                            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(b".pdf"))
            }
            Self::Ema => id
                .strip_prefix("EMEA/H/C/")
                .is_some_and(|s| s.len() == 6 && digits(s)),
            // FDA's page identifier for one communication, as its index links it.
            Self::OpenfdaLabel | Self::FdaDsc => {
                let pieces: Vec<_> = id.split('-').collect();
                pieces.iter().map(|s| s.len()).eq([8, 4, 4, 4, 12])
                    && pieces
                        .iter()
                        .all(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
            }
        }
    }
}

impl DrugSource {
    /// An application number in any letter case, spelled as its source prints it, such as
    /// NDA212526 for nda212526; any other input stays as typed (1081).
    pub(super) fn listed_case(self, input: Text) -> Text {
        let upper = input.as_str().to_ascii_uppercase();
        if self == Self::FdaCrl {
            if !input.as_str().contains(char::is_whitespace)
                && super::parse_crl_application(&upper).is_some()
                && let Ok(upper) = Text::new(&upper)
            {
                return upper;
            }
            return input;
        }
        let owner = match self {
            Self::Drugsfda | Self::OpenfdaLabel => Self::Drugsfda,
            Self::Ema => Self::Ema,
            _ => return input,
        };
        let numbered = upper.parse::<DrugId>().is_ok_and(|id| owner.accepts(&id));
        match Text::new(&upper) {
            Ok(upper) if numbered => upper,
            _ => input,
        }
    }
}

pub(super) fn civic_id(value: &str) -> Option<std::num::NonZeroU32> {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value
        .parse::<std::num::NonZeroU32>()
        .ok()
        .filter(|id| id.get() <= i32::MAX as u32)
}

pub(super) fn inferred_source(sections: &[DrugSection]) -> DrugSource {
    let candidates: Vec<_> = DrugSource::ALL
        .into_iter()
        // FDA context is an explicit Open Targets selection. Unqualified regulatory reads use EMA.
        .filter(|source| {
            *source != DrugSource::Opentargets || !sections.contains(&DrugSection::Regulatory)
        })
        // European product information is an explicit EMA selection. Unqualified label reads use openFDA.
        .filter(|source| {
            *source != DrugSource::Ema
                || !sections.contains(&DrugSection::Label)
                || sections.contains(&DrugSection::Regulatory)
        })
        .filter(|source| {
            !sections.is_empty()
                && sections
                    .iter()
                    .all(|section| source.sections().contains(section))
        })
        .collect();
    match candidates.as_slice() {
        [source] => *source,
        _ => DrugSource::Mychem,
    }
}
impl DrugSource {
    /// Distinguish native MyChem keys from names; other sources use their existing ID grammar.
    pub fn native_id(self, input: &DrugId) -> bool {
        if self != Self::Mychem {
            return self.accepts(input);
        }
        if !self.accepts(input) {
            return false;
        }
        let value = input.to_string();
        self.name_or_key(&value)
            || value.bytes().all(|b| b.is_ascii_digit() || b == b'-')
                && value.bytes().any(|b| b.is_ascii_digit())
            || value.len() == 27
                && value.as_bytes().get(14) == Some(&b'-')
                && value.as_bytes().get(25) == Some(&b'-')
            || value.contains(':')
            || value.starts_with("CHEMBL")
            || value.starts_with("DB") && value[2..].bytes().all(|b| b.is_ascii_digit())
            || value.bytes().all(|b| b.is_ascii_digit())
    }
}

impl DrugSource {
    /// Unprefixed MyChem keys share their spelling with some drug names.
    pub(super) fn name_or_key(self, value: &str) -> bool {
        self == Self::Mychem
            && value.len() == 10
            && value
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    }
}
