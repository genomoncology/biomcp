use crate::{PageInfo, Text, VariantGet};
use serde::{Deserialize, Serialize};

/// CIViC molecular profiles with their original membership and separate source claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantCivic {
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    /// Source profiles; on an allele join, single-variant profiles come first and the rest
    /// keep native order. Name candidates carry no attached statements.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub profiles: Box<[CivicProfile]>,
    /// Every profile holding the joined allele, in the order `profiles` pages, when more than
    /// one does; the section offset N opens entry N with its claims.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub allele_profiles: Box<[biodata::CivicProfileName]>,
    /// Disclosure bounds for this section.
    pub page: PageInfo,
    /// Continue this section without changing the input or source selectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<VariantGet>,
    /// When no CIViC profile has the input's name, gets for the profiles whose names start with
    /// it; offered as next steps, never read in its place (1252).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub near: Box<[VariantGet]>,
    /// CIViC profile names `near` was chosen from; more than its length means the list was cut.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub near_total: u64,
}
fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// One CIViC profile on a page, with BioMCP's join, the claims on this page and their streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "CivicProfile_{Continuation}"))]
pub struct CivicProfile<Continuation = VariantGet> {
    /// CIViC's profile: identifier, name, raw expression, subject, complex flag and members.
    #[serde(flatten)]
    pub profile: biodata::CivicProfile,
    /// Whether a source member was joined to the requested exact identity.
    pub membership: CivicMembership,
    /// CIViC's total of non-rejected evidence for the profile, independent of the displayed page.
    pub evidence_count: u64,
    /// CIViC's total of non-rejected assertions for the profile, independent of the displayed page.
    pub assertion_count: u64,
    /// Source claims on this page; a compound claim retains a profile subject.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub statements: Box<[biodata::CivicStatement]>,
    /// Native evidence stream and its independent continuation.
    pub evidence_page: CivicClaimPage<Continuation>,
    /// Native assertion stream and its independent continuation.
    pub assertion_page: CivicClaimPage<Continuation>,
}

/// Native stream bounds; evidence and assertions have separate cursors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "CivicClaimPage_{Continuation}"))]
pub struct CivicClaimPage<Continuation = VariantGet> {
    /// Number of native rows displayed in this stream.
    pub returned: u32,
    /// Native total for this stream.
    pub total: u64,
    /// Continue the same source candidate, profile and claim stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Continuation>,
}

/// Whether a claim's CIViC facts alone leave an unresolved mapping problem.
pub fn civic_mapping_incomplete(
    claim: &biodata::CivicStatement,
    problems: &[crate::Problem],
) -> bool {
    claim.statement_unmapped
        && (claim.direction.as_ref().map(Text::as_str)
            != Some(biodata::CivicStatement::DIRECTION_NOT_APPLICABLE)
            || problems
                .iter()
                .any(|problem| problem.record.as_ref() == Some(&claim.record.id)))
}

biodata::wire_enum! {
    /// Identity strength of a CIViC profile lookup.
    CivicMembership {
        /// Source member identity was checked against the requested variant.
        Exact => "exact",
        /// A source member with another allele states the same protein change as the requested variant.
        Protein => "protein",
        /// Only a source name matched; no claim is attached to an allele.
        Candidate => "candidate",
        /// The caller selected the CIViC profile itself.
        Profile => "profile",
    }
}
