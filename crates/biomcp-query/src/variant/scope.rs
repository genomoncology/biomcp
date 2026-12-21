//! Recognize variant classes outside a source's declared lookup scope.
use biodata::{Build, Chromosome, hgvs};
use biomcp_types::{
    Reason, Section, Source, SourceOutcome, SourceStatus, VariantHeader, VariantInput,
};

pub(super) fn outcome(source: Source, guidance: &str) -> SourceOutcome {
    let mut outcome =
        biomcp_adapters::registry::outcome(source, SourceStatus::Skipped(Some(Reason::OutOfScope)));
    outcome.guide(guidance);
    outcome
}

pub(super) fn section<T>(source: Source, guidance: &str) -> super::sections::Result<T> {
    (
        Section::unavailable(source, Reason::OutOfScope),
        vec![outcome(source, guidance)],
        Vec::new(),
        None,
        false,
    )
}

pub(super) fn input_mitochondrial(input: &VariantInput) -> bool {
    mitochondrial(&input.native_hgvs())
}

pub(super) fn candidate_mitochondrial(candidate: &VariantHeader) -> bool {
    candidate.identity.representations.iter().any(|form| {
        mitochondrial(form.expression.value().as_str())
            || form.allele.as_ref().is_some_and(|allele| {
                Chromosome::from_accession(allele.location().sequence, Build::GRCh38)
                    .is_ok_and(|chromosome| chromosome.number() == 25)
            })
    })
}

pub(super) fn mitochondrial(notation: &str) -> bool {
    let Some((reference, body)) = notation.split_once(':') else {
        return false;
    };
    let reference = reference.split('(').next().unwrap_or(reference);
    body.starts_with("m.")
        || Chromosome::new(25).is_some_and(|chromosome| {
            biodata::parse_chromosome(reference) == Ok(chromosome)
                || reference
                    .parse::<biodata::Accession>()
                    .is_ok_and(|accession| accession == chromosome.accession(Build::GRCh38))
        })
}

pub(super) fn nucleotide_edit(notation: &str) -> Option<(hgvs::NaEdit, hgvs::Location)> {
    let (_, body) = notation.split_once(':')?;
    let biodata::Outcome::Parsed(hgvs::Hgvs {
        change: hgvs::Change::Nucleotide(change),
        ..
    }) = hgvs::parse(body).outcome
    else {
        return None;
    };
    match change.body {
        hgvs::NaBody::Edit { edit, location } => Some((edit, location)),
        _ => None,
    }
}
