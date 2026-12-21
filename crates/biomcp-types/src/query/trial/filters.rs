use super::TrialSource;
use crate::{CtgovTrialPhase, CtgovTrialStatus};
use biodata::{NciTrialPhase, NciTrialStatus};
use serde::{Deserialize, Serialize};

/// Source-qualified status input with the source checked by TrialSearch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TrialStatusFilter {
    /// ClinicalTrials.gov vocabulary.
    Registry(CtgovTrialStatus),
    /// NCI vocabulary.
    Nci(NciTrialStatus),
}
impl TrialStatusFilter {
    pub(super) fn valid_for(&self, source: TrialSource) -> bool {
        matches!(
            (self, source),
            (Self::Registry(_), TrialSource::Ctgov) | (Self::Nci(_), TrialSource::Nci)
        )
    }
}

/// Source-qualified phase input with the source checked by TrialSearch.
/// Registry rows print phases as PHASE3 or EARLY_PHASE1, so those spellings read back as the
/// same registry filter (1063).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum TrialPhaseFilter {
    /// ClinicalTrials.gov vocabulary.
    Registry(PhaseFilter),
    /// NCI vocabulary.
    Nci(NciTrialPhase),
}
impl<'de> Deserialize<'de> for TrialPhaseFilter {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse()
            .map(Self::Registry)
            .or_else(|_| text.parse().map(Self::Nci))
            .or_else(|_| {
                text.parse()
                    .map(|phase| Self::Registry(PhaseFilter::printed(phase)))
            })
            .map_err(|_| serde::de::Error::custom("unknown trial phase"))
    }
}
impl TrialPhaseFilter {
    /// The registry prints NA for not applicable, which NCI also spells NA.
    pub(super) fn for_source(self, source: TrialSource) -> Self {
        match (self, source) {
            (Self::Nci(NciTrialPhase::NotApplicable), TrialSource::Ctgov) => {
                Self::Registry(PhaseFilter::NotApplicable)
            }
            (phase, _) => phase,
        }
    }
    pub(super) fn valid_for(&self, source: TrialSource) -> bool {
        matches!(
            (self, source),
            (Self::Registry(_), TrialSource::Ctgov) | (Self::Nci(_), TrialSource::Nci)
        )
    }
}

#[cfg(feature = "schema")]
fn filter_schema<A: schemars::JsonSchema, B: schemars::JsonSchema>() -> schemars::Schema {
    let mut values = Vec::new();
    let mut by_source = schemars::json_schema!({});
    for (source, schema) in [
        (TrialSource::Ctgov, schemars::schema_for!(A)),
        (TrialSource::Nci, schemars::schema_for!(B)),
    ] {
        if let Some(choices) = schema.get("enum").and_then(|value| value.as_array()) {
            values.extend(choices.iter().cloned());
            by_source.insert(source.as_str().into(), choices.clone().into());
        }
    }
    schemars::json_schema!({
        "type": "string", "enum": values,
        "x-enum-by-field": {
            "field": "source", "default": TrialSource::default(), "choices": by_source
        }
    })
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for TrialStatusFilter {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TrialStatusFilter".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        filter_schema::<CtgovTrialStatus, NciTrialStatus>()
    }
}
#[cfg(feature = "schema")]
impl schemars::JsonSchema for TrialPhaseFilter {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "TrialPhaseFilter".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        filter_schema::<PhaseFilter, NciTrialPhase>()
    }
}
biodata::wire_enum! {
    /// Registry funding category facet.
    SponsorType {
        /// National Institutes of Health.
        Nih => "nih",
        /// Other United States federal agency.
        Fed => "fed",
        /// Industry.
        Industry => "industry",
        /// Other sponsor category.
        Other => "other",
    }
}
biodata::wire_enum! {
    /// Sponsor roles a sponsor name may match.
    SponsorRole {
        /// Lead sponsor only.
        Lead => "lead",
        /// Lead sponsor or any collaborator.
        Any => "any",
    }
}
biodata::wire_enum! {
    /// Explicit source phase selection, including the registry's combined phases.
    PhaseFilter {
        /// Early phase 1.
        Early1 => "early-1",
        /// Phase 1.
        One => "1",
        /// Phase 2.
        Two => "2",
        /// Phase 3.
        Three => "3",
        /// Phase 4.
        Four => "4",
        /// Not applicable.
        NotApplicable => "not-applicable",
        /// Combined phase 1 and phase 2.
        OneTwo => "1/2",
        /// Combined phase 2 and phase 3.
        TwoThree => "2/3",
    }
}
impl PhaseFilter {
    /// The filter a printed registry phase reads back as.
    const fn printed(phase: CtgovTrialPhase) -> Self {
        match phase {
            CtgovTrialPhase::Early1 => Self::Early1,
            CtgovTrialPhase::Phase1 => Self::One,
            CtgovTrialPhase::Phase2 => Self::Two,
            CtgovTrialPhase::Phase3 => Self::Three,
            CtgovTrialPhase::Phase4 => Self::Four,
            CtgovTrialPhase::NotApplicable => Self::NotApplicable,
        }
    }
    /// Exact registry phases required together.
    pub fn phases(self) -> &'static [crate::CtgovTrialPhase] {
        use crate::CtgovTrialPhase as P;
        match self {
            Self::Early1 => &[P::Early1],
            Self::One => &[P::Phase1],
            Self::Two => &[P::Phase2],
            Self::Three => &[P::Phase3],
            Self::Four => &[P::Phase4],
            Self::NotApplicable => &[P::NotApplicable],
            Self::OneTwo => &[P::Phase1, P::Phase2],
            Self::TwoThree => &[P::Phase2, P::Phase3],
        }
    }
}
