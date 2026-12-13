use biodata::{Build, Chromosome, Representation, Text, Variant};

use biodata::StudyMutationAllele as Mutation;
use biomcp_types::{Problem, ProblemCode, Source, VariantInput};
use std::collections::BTreeSet;
pub(super) fn count(identity: &Variant, rows: &[Mutation]) -> (u64, usize) {
    let mut samples = BTreeSet::new();
    let mut uncomparable = 0;
    for row in rows {
        match matches(identity, row) {
            Some(true) => {
                samples.insert(row.sample_id.as_str());
            }
            Some(false) => {}
            None => uncomparable += 1,
        }
    }
    (samples.len() as u64, uncomparable)
}
pub(super) fn supported(r: &Representation) -> bool {
    r.build()
        .zip(r.allele.as_ref())
        .is_some_and(|(build, allele)| {
            !allele.reference().is_empty()
                && !allele.alternate().is_empty()
                && Chromosome::from_accession(allele.location().sequence, build).is_ok()
        })
}

pub(super) fn pure_indel(input: &VariantInput) -> bool {
    use biodata::hgvs::NaEdit;
    matches!(
        super::super::scope::nucleotide_edit(&input.native_hgvs()),
        Some((NaEdit::Insertion(_) | NaEdit::Deletion(_), _))
    )
}

pub(super) fn pure_indel_form(form: &Representation) -> bool {
    form.allele
        .as_ref()
        .is_some_and(|allele| allele.reference().is_empty() != allele.alternate().is_empty())
}

fn matches(identity: &Variant, row: &Mutation) -> Option<bool> {
    let build = match row.ncbi_build.as_ref()?.as_str() {
        "GRCh37" | "37" => Build::GRCh37,
        "GRCh38" | "38" => Build::GRCh38,
        _ => return None,
    };
    let chromosome = row.chromosome?;
    let reference = row
        .reference_allele
        .as_ref()?
        .as_str()
        .parse::<biodata::Sequence>()
        .ok()?;
    let alternate = row
        .variant_allele
        .as_ref()?
        .as_str()
        .parse::<biodata::Sequence>()
        .ok()?;
    let start = row.start_position?;
    let end = row.end_position?;
    // MAF deletion/insertion conventions require source-qualified placement evidence.
    // Only directly comparable nonempty replacements are matched, never normalized.
    if reference.is_empty()
        || alternate.is_empty()
        || start == 0
        || end < start
        || end - start + 1 != reference.len() as u64
    {
        return None;
    }
    if !identity
        .representations
        .iter()
        .any(|r| r.build() == Some(build) && supported(r))
    {
        return None;
    }
    Some(identity.representations.iter().any(|r| {
        let Some(allele) = r.allele.as_ref() else {
            return false;
        };
        r.build() == Some(build)
            && Chromosome::from_accession(allele.location().sequence, build).ok()
                == Some(chromosome)
            && u64::from(allele.location().span.start()) + 1 == start
            && u64::from(allele.location().span.end()) == end
            && allele.reference() == &reference
            && allele.alternate() == &alternate
    }))
}
pub(super) fn problem(source: Source, record: &str, field: &str) -> Problem {
    Problem {
        source,
        record: Text::new(record).ok(),
        field: field.into(),
        code: ProblemCode::ValueUnknown,
    }
}
