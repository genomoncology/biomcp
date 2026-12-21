//! Native hotspot candidates retain join disclosure without a whole-section failure reason.
use crate::{PageInfo, VariantGet};
use serde::{Deserialize, Serialize};

/// Source residue recurrence counts without allele-frequency or clinical interpretation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantHotspots {
    /// Source rows remain candidates when no transcript/consequence join exists.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "data_reason"
    )]
    reason: Option<crate::Reason>,
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    // The page comes before the rows (0942): a reader of only the start sees the total.
    /// Disclosure bounds for this section.
    pub page: PageInfo,
    /// Native residue records in source order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub records: Box<[HotspotCandidate]>,
    /// Continue this section without changing identity selectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<VariantGet>,
}

impl VariantHotspots {
    /// Retain fetched candidate rows; membership states whether each join is established.
    pub fn new(records: Box<[HotspotCandidate]>, page: PageInfo, next: Option<VariantGet>) -> Self {
        Self {
            reason: None,
            total: page.total,
            records,
            page,
            next,
        }
    }
}

fn data_reason<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<crate::Reason>, D::Error> {
    let reason = Option::<crate::Reason>::deserialize(deserializer)?;
    if reason.is_some() {
        return Err(serde::de::Error::custom(
            "hotspot data cannot carry a failure reason; candidate joins use membership",
        ));
    }
    Ok(None)
}

/// One Cancer Hotspots row, with whether BioMCP established its transcript and consequence join.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct HotspotCandidate {
    /// Whether transcript and consequence were linked by the identity source.
    pub membership: HotspotMembership,
    /// Counts for one source transcript and residue label.
    #[serde(flatten)]
    pub record: biodata::HotspotRecord,
}

biodata::wire_enum! {
    /// Source transcript and consequence join state.
    HotspotMembership {
        /// Provider-qualified transcript and consequence matched.
        Exact => "exact",
        /// A native source row with no established transcript/consequence join.
        Candidate => "candidate",
    }
}
