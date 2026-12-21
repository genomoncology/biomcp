//! Accepted mutation facts for exact query-layer matching.
use biodata::StudyMutationAllele;
/// A source mutation's genomic allele, after admission and optional-value mapping.
pub(super) fn mutation(row: super::raw::Mutation) -> StudyMutationAllele {
    {
        let mut record = StudyMutationAllele::new(row.sample_id);
        record.chromosome = row
            .chr
            .as_ref()
            .and_then(|chr| biomcp_types::primary_chromosome(chr.as_str()));
        record.start_position = row.start_position;
        record.end_position = row.end_position;
        record.reference_allele = row.reference_allele;
        record.variant_allele = row.variant_allele;
        record.ncbi_build = row.ncbi_build;
        record
    }
}
