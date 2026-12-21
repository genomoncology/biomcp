//! Keep adapter diagnostics beside mapped associations.
pub(crate) fn association(
    row: biomcp_adapters::gwas::Association,
    problems: &mut Vec<biomcp_types::Problem>,
) -> biomcp_types::GwasAssociation {
    problems.extend(row.problems);
    row.value
}

pub(super) fn association_scope(
    row: &biomcp_types::GwasAssociation,
) -> Option<biomcp_types::SourceNotice> {
    let scope = match (row.multi_snp_haplotype, row.snp_interaction) {
        (true, true) => "the multi-SNP haplotype and interaction",
        (true, false) => "the multi-SNP haplotype",
        (false, true) => "the SNP-by-SNP interaction",
        (false, false) => return None,
    };
    Some(biomcp_types::SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "GWAS Catalog reports statistics for {scope} as a whole. The listed alleles are members of the association."
        )
        .into(),
        retry_after_seconds: None,
    })
}
