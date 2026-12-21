//! OncoKB's public conversion of a saved curated-gene reply.
use super::raw;
use biodata::NcbiGeneId;
use biomcp_types::{Oncokb, OncokbCard};

/// Turn a saved OncoKB curated-gene reply (`/api/v1/utils/allCuratedGenes`) into each gene's
/// BioData card and section, beside the Entrez identity the row states, in source order, with no
/// network. A row without its Entrez identity or symbol is left out, as BioMCP leaves it out; a
/// gene type outside OncoKB's documented list keeps its wording without a code. The release
/// version comes from OncoKB's separate info reply, so it is left empty here.
pub fn to_gene(reply: &[u8]) -> Result<Vec<(NcbiGeneId, OncokbCard, Oncokb)>, crate::ConvertError> {
    let genes: raw::Genes = crate::convert::json(reply)?;
    Ok(genes.0.into_iter().filter_map(raw::Gene::own).collect())
}
