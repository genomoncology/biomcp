//! Checked CIViC gene-level curation joined to HGNC Entrez identities.
use biomcp_fetch::{Input, Read};
mod claim_content;
mod claim_vocab;
mod convert;
mod drug;
mod drug_get;
mod drug_map;
mod drug_raw;
mod drug_request;
mod evidence_filter;
mod gene_map;
mod member_raw;
mod raw;
mod variant;
mod variant_claim_page;
mod variant_claims;
mod variant_filter;
mod variant_map;
mod variant_order;
mod variant_profile;
mod variant_protein;
mod variant_raw;
mod variant_request;
mod variant_subject;
use crate::{Mapped, quotas};
use biodata::{GeneSymbol, NcbiGeneId};

use biomcp_fetch::{Endpoint, Freshness, KeyUse, Leg, RequestError, SourceSpec};
use biomcp_types::{CivicGene, Section, Source};
pub use convert::{to_gene, to_profiles};
pub use drug::drug_search;
pub use drug_get::drug_civic;
use std::time::Duration;
pub use variant::{ProfileMatch, allele, other_profile, variant};
use variant_profile::Named;
/// Public CIViC GraphQL source policy.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "CC0 1.0",
        url: "https://civicdb.org/releases/licensing",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Civic,
    base: "https://civicdb.org",
    key: KeyUse::None,
    quota: &quotas::CIVIC,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const MEMBER_FEATURE: &str = "feature{id name featureType featureInstance{... on Factor{ncitId}}} \
    ... on RegionVariant{iscnName}";
const GENES: Endpoint = SPEC
    .post_json("/api/graphql")
    .idempotent()
    .fresh(Freshness::Days(7));

/// A requested identity and its independently mapped source section.
#[derive(Debug)]
pub struct GeneCivic {
    /// Submitted symbol that selected the GraphQL alias.
    pub symbol: GeneSymbol,
    /// Submitted Entrez join identity.
    pub id: NcbiGeneId,
    /// Complete section or its explicit absence/failure.
    pub civic: Mapped<Section<CivicGene>>,
}
/// Fetch up to twenty distinct symbol/Entrez pairs in one encoded aliased query.
pub fn genes(
    leg: &Leg<'_>,
    ids: &[(GeneSymbol, NcbiGeneId)],
) -> Result<Vec<GeneCivic>, RequestError> {
    let mut ids = ids.to_vec();
    ids.sort_unstable_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    ids.dedup();
    let body = crate::graphql::Query::aliases(
        ids.iter().map(|(symbol, _)| symbol.to_string()),
        |index| {
            format!(
                "gene(entrezSymbol: $id{index}) {{ id name entrezId description link variants {{ totalCount }} }}"
            )
        },
    );
    macro_rules! fetch {
        ($($n:literal),+) => {
            match ids.len() {
                $( $n => leg.call(&GENES, Input::json(&[], &body), Read::<raw::Genes<$n>>::json()).map(|received| received.value).map(|raw| raw.data), )+
                _ => return Err(biomcp_fetch::bad_reply(Source::Civic, None)),
            }
        };
    }
    let raw = fetch!(
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20
    )?;
    Ok(ids
        .into_iter()
        .enumerate()
        .map(|(index, (symbol, id))| mapped(&raw, index, symbol, id))
        .collect())
}
fn mapped(raw: &raw::Aliases, index: usize, symbol: GeneSymbol, id: NcbiGeneId) -> GeneCivic {
    let gene = raw
        .0
        .iter()
        .find(|(name, _)| *name == format!("g{index}"))
        .and_then(|(_, gene)| gene.as_ref());
    let mut cx = crate::mapped::Problems {
        source: Source::Civic,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let value = gene
        .and_then(|gene| match gene_map::map(gene, id, &mut cx) {
            Some(row) => Some(row),
            None => {
                refusals = crate::Refusal::Refused;
                None
            }
        })
        .unwrap_or(Section::Empty {
            source: Source::Civic,
            record: None,
        });
    GeneCivic {
        symbol,
        id,
        civic: Mapped {
            refusals,
            value,
            problems: cx.list,
        },
    }
}
/// Complete source policy and command declaration.
pub(crate) mod decl;
