//! Keep admitted transcript identities when independent genomic representations are invalid.
use super::{
    Resolution,
    raw::{Loci, Response},
};
use crate::mapped::Problems;
use biodata::{
    Build, Expression, ReferenceAssembly, Representation, UncheckedNotation,
    UncheckedRepresentation, Variant,
};
use biomcp_types::{Source, SourceRecord, VariantHeader};

pub(super) fn resolve(raw: Response, input: &str) -> Resolution {
    let mut problems = Problems {
        source: Source::VariantValidator,
        record: None,
        list: Vec::new(),
    };
    let rejected = raw.flag.as_str() == "warning";
    let mut candidates = Vec::new();
    let mut refusals = crate::Refusal::None;
    if !rejected {
        for (_, row) in raw.records(input, &mut problems, &mut refusals).0 {
            let Some(key) = problems.text("identity", Some(&row.hgvs_transcript_variant)) else {
                refusals = crate::Refusal::Refused;
                continue;
            };
            let Some(expression) =
                problems.optional("identity", Some(Expression::hgvs(key.clone())))
            else {
                refusals = crate::Refusal::Refused;
                continue;
            };
            let Some(transcript) = problems.optional(
                "identity",
                Some(Representation::new(
                    Source::VariantValidator.text(),
                    expression,
                    None,
                    None,
                    None,
                )),
            ) else {
                refusals = crate::Refusal::Refused;
                continue;
            };
            let mut representations = vec![transcript];
            let mut unchecked = Vec::new();
            assembly_representations(
                row.primary_assembly_loci,
                &mut problems,
                (&mut representations, &mut unchecked),
            );
            candidates.push(VariantHeader {
                identity: {
                    let mut record = Variant::default();

                    record.representations = representations.into();

                    record.unchecked_representations = unchecked.into();
                    record
                },
                source: Source::VariantValidator,
                record: SourceRecord::unstated(key, None),
                transcripts: Box::default(),
                myvariant: None,
                label: Box::new(biodata::ClinvarVariationTitle::default()),
                requested: None,
                sections: None,
                component_terms: Box::default(),
            });
        }
    }
    Resolution {
        refusals,
        rejected,
        candidates,
        problems: problems.list,
    }
}

/// Each locus is keyed by the assembly as VariantValidator names it (`grch38`, `hg19`); the key
/// is kept as written, and only a build BioMCP maps chromosomes with fills `build`. A genomic
/// description that is not an `Expression` is kept as written.
fn assembly_representations(
    loci: Option<crate::raw::Field<Loci>>,
    problems: &mut Problems,
    (representations, unchecked): (&mut Vec<Representation>, &mut Vec<UncheckedRepresentation>),
) {
    if let Some(loci) = problems.field("primary_assembly_loci", loci) {
        for (assembly, raw) in loci {
            let field = format!("primary_assembly_loci.{assembly}");
            let Some(locus) = problems.field(&field, Some(raw)) else {
                continue;
            };
            let Some(value) = problems.field(&field, Some(locus.hgvs_genomic_description)) else {
                continue;
            };
            let stated = Some(ReferenceAssembly::from(assembly.clone()));
            let expression = match Expression::hgvs(value.clone()) {
                Ok(expression) => expression,
                Err(_) => {
                    unchecked.push({
                        let mut record = UncheckedRepresentation::new(
                            Source::VariantValidator.text(),
                            UncheckedNotation::from(value.as_str()),
                        );
                        record.assembly = stated;
                        record
                    });
                    continue;
                }
            };
            let build = match assembly.as_str() {
                "grch37" | "hg19" => Some(Build::GRCh37),
                "grch38" | "hg38" => Some(Build::GRCh38),
                _ => None,
            };
            if let Some(representation) = problems.optional(
                &field,
                Some(Representation::new(
                    Source::VariantValidator.text(),
                    expression,
                    build,
                    stated.clone(),
                    None,
                )),
            ) {
                representations.push(representation);
            } else {
                let mut notation = UncheckedRepresentation::new(
                    Source::VariantValidator.text(),
                    UncheckedNotation::from(value.as_str()),
                );
                notation.assembly = stated;
                unchecked.push(notation);
            }
        }
    }
}
