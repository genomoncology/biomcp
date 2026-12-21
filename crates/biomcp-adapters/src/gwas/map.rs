//! One mapping shared by association search and the existing variant section.
use biodata::{GwasAssociation, GwasEffectAllele};
pub(super) fn association(
    row: super::raw::Association,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GwasAssociation {
    let exact_p_value = row.exact_p_value();
    problems.extend(row.problems);
    let record = row.association_id.get().to_string().parse().ok();
    {
        let mut converted = GwasAssociation::new(row.association_id);
        // A value below the float range reads 0.0; the exact value is then the only truth.
        converted.study = row.accession_id;
        converted.traits = row.reported_trait.into_iter().map(Into::into).collect();
        converted.ontology_traits = row
            .efo_traits
            .into_iter()
            .map(|t| {
                let mut term = biodata::GwasTrait::new(t.efo_id);
                term.label = t.efo_trait;
                term
            })
            .collect();
        converted.alleles = row
            .snp_allele
            .into_iter()
            .map(|a| {
                let mut record = GwasEffectAllele::new(a.rs_id);
                record.allele = a.effect_allele;
                record
            })
            .collect();
        converted.catalog_alleles = row.catalog_alleles.into();
        converted.multi_snp_haplotype = row.multi_snp_haplotype == Some(true);
        converted.snp_interaction = row.snp_interaction == Some(true);
        converted.p_value = row
            .p_value
            .filter(|p| p.get() != 0.0 || exact_p_value.is_none());
        converted.exact_p_value = exact_p_value;
        converted.author =
            optional_text(row.author.clone(), "first_author", record.clone(), problems);
        converted.mapped_genes = row
            .mapped_gene
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();
        converted.locations = row
            .locations
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();
        converted.ci_lower = row.ci_lower;
        converted.ci_upper = row.ci_upper;
        converted.beta = optional_text(row.beta, "beta", record.clone(), problems);
        converted.odds_ratio = row.or_per_copy_num;
        converted.risk_frequency = optional_text(
            row.risk_frequency,
            "risk_frequency",
            record.clone(),
            problems,
        );
        converted.interval = optional_text(row.range, "range", record.clone(), problems);
        converted.publication = optional_text(row.pubmed_id, "pubmed_id", record.clone(), problems);
        converted
    }
}

fn optional_text(
    value: Option<String>,
    field: &str,
    record: Option<biodata::Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<biodata::Text> {
    let value = value?;
    let parsed = if field == "pubmed_id" {
        value
            .parse::<biodata::Pmid>()
            .map_err(|_| biodata::Error::ArticleIdInvalid)
            .and_then(|_| biodata::Text::new(&value))
    } else {
        crate::native_text::admit(&value)
    };
    match parsed {
        Ok(value) => Some(value),
        Err(_) => {
            let problem = biomcp_types::Problem {
                source: biomcp_types::Source::Gwas,
                record,
                field: field.into(),
                code: biomcp_types::ProblemCode::ValueUnknown,
            };
            if !problems.contains(&problem) {
                problems.push(problem);
            }
            None
        }
    }
}

/// Accepted association values and source diagnostics after native admission.
#[derive(Debug, serde::Deserialize)]
#[serde(from = "super::raw::Association")]
pub struct Association {
    /// Mapped association identity and facts.
    pub value: GwasAssociation,
    /// Rejected native optional values.
    pub problems: Vec<biomcp_types::Problem>,
    /// Actual refused native child identities.
    pub refusals: crate::Refusal,
}
impl From<super::raw::Association> for Association {
    fn from(row: super::raw::Association) -> Self {
        let refusals = row.refusals;
        let mut problems = Vec::new();
        let value = association(row, &mut problems);
        Self {
            value,
            problems,
            refusals,
        }
    }
}
