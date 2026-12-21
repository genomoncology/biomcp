//! Preserve paged native AlphaGenome values without ranking or clinical interpretation.
use serde::{Deserialize, Serialize};
biodata::wire_enum! {
    /// The scorer explicitly requested at this ordinal; not a native response label.
    AlphaGenomeScorer {
        /// Gene-mask log fold change requested on RNA_SEQ.
        GeneMaskLfcRnaSeq => "gene-mask-lfc-rna-seq",
        /// Gene-mask splicing requested on SPLICE_SITES, with width absent.
        GeneMaskSplicingSpliceSites => "gene-mask-splicing-splice-sites",
        /// Center-mask DIFF_MEAN requested on DNASE, width 501.
        CenterMaskDiffMeanDnase501 => "center-mask-diff-mean-dnase-501",
    }
}
/// Independent page of one requested scorer's native values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AlphaGenomeScorerPage {
    /// Request position used to associate this unlabelled response group.
    pub request_ordinal: u32,
    /// Requested scorer identity, distinct from native metadata.
    pub requested_scorer: AlphaGenomeScorer,
    /// Original scalar representation.
    pub data_type: biodata::AlphaGenomeDataType,
    /// Complete native tensor dimensions, including every plane.
    pub shape: [u32; 3],
    // The total comes before the rows (0942): a reader of only the start sees it.
    /// Value paging within this scorer only.
    pub page: crate::PageInfo,
    /// Paged values in native row-major order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub rows: Box<[biodata::AlphaGenomeValue]>,
    /// Next explicit section request, when more native values remain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<crate::VariantGet>,
}
/// Paged native scorer results with explicit request provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantAlphaGenome {
    /// Source-resolved assembly used for the request.
    pub build: biodata::Build,
    /// Exact request identity as a VCF site, checked against native metadata.
    pub variant: biodata::vcf::Site,
    /// Exact requested interval, zero-based half-open, never claimed as a returned interval.
    pub requested_interval: biodata::GenomicInterval,
    /// Checkpoint field sent; empty means the publisher default was requested.
    pub requested_model_version: String,
    /// Native scorer groups associated only by requested position.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub scorers: Box<[AlphaGenomeScorerPage]>,
}
