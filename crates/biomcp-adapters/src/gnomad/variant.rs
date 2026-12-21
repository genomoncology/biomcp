//! Source-native gnomAD population subsets; no frequency inference.
//! VA release/count/cohort fields: <https://github.com/broadinstitute/gnomad-browser/blob/main/graphql-api/src/graphql/types/va.graphql>
//! The resolver supplies an ALL cohort alongside ancestry rows; its constants are not observed releases.
#[cfg(feature = "fetch")]
use super::SPEC;
#[cfg(feature = "fetch")]
use crate::graphql::Query;
use biodata::Text;
#[cfg(feature = "fetch")]
use biomcp_fetch::{Endpoint, Freshness, Input, Leg, RequestError};
#[cfg(feature = "fetch")]
use std::collections::BTreeMap;
#[cfg(feature = "fetch")]
const VARIANT: Endpoint = SPEC
    .post_json("/api")
    .idempotent()
    .fresh(Freshness::Days(7));
// Name the selector consistently in the GraphQL document and caller-facing scope.
macro_rules! dataset {
    () => {
        "gnomad_r4"
    };
}
#[cfg(feature = "fetch")]
const QUERY: &str = concat!(
    "query($id:String!){variant(variantId:$id,dataset:",
    dataset!(),
    "){variant_id exome{ac an homozygote_count hemizygote_count filters populations{id ac an homozygote_count hemizygote_count}} ",
    "genome{ac an homozygote_count hemizygote_count filters populations{id ac an homozygote_count hemizygote_count}} ",
    "joint{ac an homozygote_count hemizygote_count filters populations{id ac an homozygote_count hemizygote_count}} ",
    "va{exome{derivedFrom{version} focusAlleleCount locusAlleleCount cohort{id}} ",
    "genome{derivedFrom{version} focusAlleleCount locusAlleleCount cohort{id}}}}}",
);
/// Dataset selector sent unchanged to the source.
pub const DATASET: &str = dataset!();
// An invalid dataset name fails const evaluation, so it cannot reach runtime.
const DATASET_TEXT: biodata::TextLiteral = match biodata::TextLiteral::new(DATASET) {
    Ok(value) => value,
    Err(_) => panic!("invalid gnomAD dataset name"),
};
/// Release of the short-variant counts, independent of the browser's constraint updates.
pub const RELEASE: &str = "4.1.0";
/// Compact label for the short-variant lookup.
pub fn scope_label() -> String {
    format!("{DATASET} release {RELEASE} (GRCh38)")
}
/// Scope of the short-variant lookup.
pub fn scope_help() -> String {
    format!(
        "Queries {} for nuclear short variants. Mitochondrial, structural, copy-number and tandem-repeat variants are out of scope.",
        scope_label()
    )
}
mod map;
mod project;
mod raw;
/// One exact source allele; each dataset is independently nullable.
#[derive(Debug)]
pub(crate) struct Variant {
    /// Exact returned source allele identifier.
    pub(crate) variant_id: Text,
    /// Optional source release provenance; old retained replies can lack it.
    pub(crate) va: Option<Va>,
    /// Exome observation, absent when source says null.
    pub(crate) exome: Option<Subset>,
    /// Genome observation, absent when source says null.
    pub(crate) genome: Option<Subset>,
    /// Joint totals supplied independently by the source, never summed.
    pub(crate) joint: Option<Subset>,
}
/// Source VA cohorts, kept separate for each sequencing dataset.
#[derive(Debug)]
pub(crate) struct Va {
    /// Exome cohort observations.
    pub(crate) exome: Option<Vec<CohortFrequency>>,
    /// Genome cohort observations.
    pub(crate) genome: Option<Vec<CohortFrequency>>,
}
/// Same-response release and count association, not a resolver constant.
#[derive(Debug)]
pub(crate) struct CohortFrequency {
    /// Source dataset metadata.
    pub(crate) derived_from: Option<Derivation>,
    /// Source focus allele count.
    pub(crate) focus_allele_count: Option<u64>,
    /// Source locus allele count.
    pub(crate) locus_allele_count: Option<u64>,
    /// Source cohort identity.
    pub(crate) cohort: Cohort,
}
/// Source dataset derivation.
#[derive(Debug)]
pub(crate) struct Derivation {
    /// Nullable source release, never backfilled.
    pub(crate) version: Option<Text>,
}
/// Source cohort identity, including the documented ALL total.
#[derive(Debug)]
pub(crate) struct Cohort {
    /// Native cohort key.
    pub(crate) id: Text,
}
/// Source counts and overlapping source groups, never summed or interpreted.
#[derive(Debug)]
pub(crate) struct Subset {
    /// Source allele count.
    pub(crate) ac: Option<u64>,
    /// Source allele number.
    pub(crate) an: Option<u64>,
    /// Source total homozygote count, including a reported zero.
    pub(crate) homozygote_count: Option<u64>,
    /// Source total hemizygote count, including a reported zero.
    pub(crate) hemizygote_count: Option<u64>,
    /// Source filters, including an explicitly empty list.
    pub(crate) filters: Option<Vec<Text>>,
    /// Every group in native source order, including sex-specific groups.
    pub(crate) populations: Vec<Group>,
}
/// Source group count without a derived allele frequency.
#[derive(Debug)]
pub(crate) struct Group {
    /// Native group identifier.
    pub(crate) id: Text,
    /// Source allele count.
    pub(crate) ac: Option<u64>,
    /// Source allele number.
    pub(crate) an: Option<u64>,
    /// Source group homozygote count, including a reported zero.
    pub(crate) homozygote_count: Option<u64>,
    /// Source group hemizygote count, including a reported zero.
    pub(crate) hemizygote_count: Option<u64>,
}
/// One gnomAD allele as BioData counts, read from one reply.
#[derive(Debug)]
pub struct Population {
    /// The allele's dataset, release and exome and genome counts.
    pub counts: biodata::GnomadPopulation,
    /// Joint totals gnomAD published beside the datasets, without a release.
    pub joint: Option<Box<biodata::GnomadCounts>>,
    /// Every native group of the joint, exome then genome dataset, in source order.
    pub groups: Vec<biodata::GnomadCounts>,
}
#[cfg(feature = "fetch")]
/// Read one source allele while admitting independent measurements separately. `subject` is
/// the allele identity another source established; without it the gnomAD coordinate is used.
pub fn population(
    leg: &Leg<'_>,
    id: &str,
    subject: Option<biodata::VariantId>,
) -> Result<crate::Mapped<Option<Population>>, RequestError> {
    let body = Query {
        query: QUERY.into(),
        variables: BTreeMap::from([("id".into(), id.into())]),
    };
    let response = leg
        .call(
            &VARIANT,
            Input::json(&[], &body),
            biomcp_fetch::Read::<raw::Response>::json().cache_if(&|response| {
                response.data.variant.as_ref().is_none_or(|value| {
                    value
                        .as_ref()
                        .is_some_and(|variant| variant.variant_id.as_str() == id)
                })
            }),
        )?
        .value;
    Ok(project(map::variant(response.data.variant, id), subject))
}

/// Build the BioData counts from the admitted allele.
fn project(
    admitted: crate::Mapped<Option<Variant>>,
    subject: Option<biodata::VariantId>,
) -> crate::Mapped<Option<Population>> {
    let mut problems = admitted.problems;
    let value = admitted
        .value
        .map(|raw| project::population(&raw, subject, &mut problems));
    crate::Mapped {
        value,
        problems,
        refusals: admitted.refusals,
    }
}

/// Turn a saved gnomAD GraphQL variant reply (`POST /api` with this adapter's query) into the
/// BioData counts its own allele states, with no network; a null variant has none, and a variant
/// the adapter refuses is an error, as BioMCP reports it as a bad reply rather than a miss. Joint
/// totals and native groups are separate `GnomadCounts` values that BioMCP reads from the same reply.
pub fn to_population(
    reply: &[u8],
) -> Result<Option<biodata::GnomadPopulation>, crate::ConvertError> {
    let response: raw::Response = crate::convert::json(reply)?;
    response.admit()?;
    let id = match &response.data.variant {
        Some(crate::raw::Field::Value(variant)) => variant.variant_id.to_string(),
        _ => String::new(),
    };
    let mapped = project(map::variant(response.data.variant, &id), None);
    match mapped.value {
        Some(population) => Ok(Some(population.counts)),
        None if mapped.refusals == crate::Refusal::Refused => Err(crate::ConvertError::Record),
        None => Ok(None),
    }
}
