//! Exact UniProt entry identity is checked before every cache admission.
use super::SPEC;
use biodata::{ProteinAudit, ProteinHeader, UniProtIsoform};
use biomcp_fetch::{Freshness, RequestError};
use serde::{Deserialize, Serialize};
mod diseases_map;
mod lookup;
pub use lookup::{Lookup, Scope, lookup};
pub(super) mod map;
pub(super) mod raw;
mod sections_map;
mod sections_raw;
/// A source-native card without sequence, references or other sections.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    /// Exact returned identity and native metadata.
    pub header: ProteinHeader,
    /// Independent native entry and sequence audit.
    pub audit: ProteinAudit,
    /// Native source features, without coordinate transfer.
    pub features: Vec<biodata::ProteinFeature>,
    /// Native alternative product rows.
    pub isoforms: Vec<biodata::ProteinIsoform>,
    /// Native PDB links and properties.
    pub structures: Vec<biodata::ProteinStructureRef>,
    /// Complete source paragraphs with their own evidence.
    pub function: Vec<biodata::ProteinFunction>,
    /// Native UniProt disease comments, including note-only comments without a disease accession.
    pub diseases: Vec<biodata::ProteinDiseaseComment>,
    /// Direct displayed sequence, when supplied by the entry.
    pub sequence: Option<biodata::ProteinSequence>,
}
fn endpoint(id: &UniProtIsoform) -> Result<biomcp_fetch::Endpoint, RequestError> {
    Ok(SPEC
        .get("")
        .with_path(format!("/uniprotkb/{id}.json"))?
        .double_gzip()
        .stall_retry(super::STALL_LIMIT)
        .fresh(Freshness::Days(7)))
}
