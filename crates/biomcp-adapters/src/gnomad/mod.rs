//! gnomAD population constraint for checked human Ensembl identities.
//! Without the fetch layer it holds only the short-variant reader, for its public conversion.

mod map;
mod raw;
/// Exact source-qualified population observations.
pub mod variant;

/// Turn a saved gnomAD GraphQL gene reply (`POST /api` with BioMCP's constraint query for one
/// gene, aliased `g0`) into its BioData constraint, with no network. A gene gnomAD does not know,
/// or one it knows without constraint metrics, has none; a gene the adapter refuses is an error,
/// as BioMCP reports it as a bad reply rather than a miss.
pub fn to_constraint(reply: &[u8]) -> Result<Option<biodata::Constraint>, crate::ConvertError> {
    let mut reply: raw::Genes<1> = crate::convert::json(reply)?;
    reply.admit()?;
    let gene = reply.data.0.pop().and_then(|(_, gene)| gene);
    let id: biodata::EnsemblGeneId = match &gene {
        None => return Ok(None),
        Some(crate::raw::Field::Value(gene)) => gene
            .gene_id
            .parse()
            .map_err(|_| crate::ConvertError::Record)?,
        Some(crate::raw::Field::Invalid(_)) => return Err(crate::ConvertError::Record),
    };
    let mapped = map::constraint(gene, &id)?;
    match mapped.value {
        None if mapped.refusals == crate::Refusal::Refused => Err(crate::ConvertError::Record),
        value => Ok(value),
    }
}

fetch! {
use biomcp_fetch::{Input, Read};

/// Indexed gnomAD release constraint tables.
pub mod release;
use crate::{Mapped, quotas};
use biodata::EnsemblGeneId;
use biomcp_fetch::{Endpoint, Freshness, KeyUse, Leg, RequestError, SourceSpec};
use biomcp_types::{Constraint, Source};
use std::time::Duration;
/// Source policy for the gnomAD browser GraphQL endpoint.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "CC0 1.0",
        url: "https://gnomad.broadinstitute.org/policies",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Gnomad,
    base: "https://gnomad.broadinstitute.org",
    key: KeyUse::None,
    quota: &quotas::GNOMAD,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const GENES: Endpoint = SPEC
    .post_json("/api")
    .idempotent()
    .fresh(Freshness::Days(7));
const FIELDS: &str = "gene_id canonical_transcript_id mane_select_transcript { ensembl_id ensembl_version } \
    gnomad_constraint { pli oe_lof oe_lof_upper obs_lof exp_lof mis_z syn_z flags }";

/// One requested identity and its independent checked section data.
#[derive(Debug)]
pub struct GeneConstraint {
    /// Submitted identity, retained independently of provider text.
    pub id: EnsemblGeneId,
    /// Source metrics, or a checked absence.
    pub constraint: Mapped<Option<Constraint>>,
}
/// Fetch sorted distinct identities in one bounded, read-only aliased query.
pub fn constraints(
    leg: &Leg<'_>,
    ids: &[EnsemblGeneId],
) -> Result<Vec<GeneConstraint>, RequestError> {
    let mut ids: Vec<_> = ids
        .iter()
        .map(|id| id.base().parse::<EnsemblGeneId>())
        .collect::<Result<_, _>>()
        .map_err(|_| biomcp_fetch::bad_reply(Source::Gnomad, None))?;
    ids.sort_unstable();
    ids.dedup();
    let body = crate::graphql::Query::aliases(ids.iter().map(ToString::to_string), |index| {
        format!("gene(gene_id: $id{index}, reference_genome: GRCh38) {{ {FIELDS} }}")
    });
    macro_rules! fetch {
        ($($n:literal),+) => {
            match ids.len() {
                $(
                    $n => leg.call(
                        &GENES,
                        Input::json(&[], &body),
                        Read::<raw::Genes<$n>>::json().cache_if(&|raw| raw.eligible(&ids)),
                    ).map(|received| received.value.data),
                )+
                _ => return Err(biomcp_fetch::bad_reply(Source::Gnomad, None)),
            }
        };
    }
    let raw = fetch!(
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20
    )?;
    map::constraints(raw, &ids).map_err(|_| biomcp_fetch::bad_reply(Source::Gnomad, None))
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
