use super::{
    Resolution,
    raw::{Allele as RawAllele, Coordinate, Genomic},
};
use crate::Mapped;
use crate::mapped::problem;
use biodata::{
    Accession, Allele, Build, Expression, ReferenceAssembly, Representation, SequenceLocation,
    Span0, Text, UncheckedNotation, UncheckedRepresentation, Variant,
};

use biomcp_types::{Problem, Source, SourceRecord, VariantHeader};
pub(super) fn allele(raw: RawAllele, expected: Option<&str>) -> Resolution {
    if let Some(error) = &raw.error_type {
        return rejection(&raw, error);
    }
    let mut fields = crate::mapped::Problems {
        source: Source::AlleleRegistry,
        record: expected.and_then(crate::mapped::record),
        list: Vec::new(),
    };
    let Some((url, record, id)) = fields.optional("@id", Some(raw.identity(expected))) else {
        return Resolution::Refused(fields.list);
    };
    fields.record = Some(record.clone());
    let mut ids = vec![id];
    ids.extend(super::annotations::ids(raw.external, &mut fields));
    let mut problems = Vec::new();
    let mut forms = Forms::default();
    for g in fields.fields("genomicAlleles", raw.genomic) {
        genomic(g, &record, &mut forms, &mut problems);
    }
    super::annotations::forms(raw.transcripts, &mut fields, &mut forms);
    problems.extend(fields.list);
    let value = VariantHeader {
        label: Box::new(biodata::ClinvarVariationTitle::default()),
        requested: None,
        identity: {
            let mut record = Variant::default();
            record.ids = ids.into();
            record.representations = forms.checked.into();

            record.unchecked_representations = forms.unchecked.into();
            record
        },
        source: Source::AlleleRegistry,
        record: SourceRecord::unstated(record, Some(url)),
        transcripts: Box::default(),
        myvariant: None,
        sections: None,
        component_terms: Box::default(),
    };
    Resolution::Found(Box::new(Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }))
}
// Do not silently drop a source mismatch when its explanatory text cannot fit.
fn rejection(raw: &RawAllele, error: &Text) -> Resolution {
    if let Some(message) = raw.unknown_reference() {
        return match Text::new(message) {
            Ok(rejection) => Resolution::Rejected(rejection),
            Err(_) => Resolution::Rejected(error.clone()),
        };
    }
    let actual = raw
        .actual_allele
        .as_ref()
        .and_then(crate::raw::Field::as_ref)
        .filter(|actual| {
            error.as_str() == "IncorrectReferenceAllele"
                && !actual.as_str().is_empty()
                && actual.as_str().bytes().all(|base| b"ACGTN".contains(&base))
        });
    let Some(actual) = actual else {
        return Resolution::Rejected(error.clone());
    };
    match Text::new(&format!("{error}: expected reference {actual}")) {
        Ok(rejection) => Resolution::Rejected(rejection),
        Err(_) => Resolution::Refused(vec![problem(Source::AlleleRegistry, None, "actualAllele")]),
    }
}

/// The registry's published forms: notations that pass the `Expression` check, and the rest
/// kept as the registry wrote them.
#[derive(Default)]
pub(super) struct Forms {
    pub(super) checked: Vec<Representation>,
    pub(super) unchecked: Vec<UncheckedRepresentation>,
}
impl Forms {
    /// Keep a notation that is not an `Expression` as the registry wrote it.
    pub(super) fn unchecked(&mut self, notation: &Text, assembly: Option<ReferenceAssembly>) {
        self.unchecked.push({
            let mut record = UncheckedRepresentation::new(
                Source::AlleleRegistry.text(),
                UncheckedNotation::from(notation.as_str()),
            );
            record.assembly = assembly;
            record
        });
    }
}

/// The registry names each genomic form's assembly (`GRCh38`, `GRCh37`, `NCBI36`); the name is
/// kept as written, and only a `Build` BioMCP maps chromosomes with fills `build`.
fn genomic(g: Genomic, record: &Text, out: &mut Forms, problems: &mut Vec<Problem>) {
    let mut fields = crate::mapped::Problems {
        source: Source::AlleleRegistry,
        record: Some(record.clone()),
        list: Vec::new(),
    };
    let stated = fields.field("representations.build", g.assembly);
    let assembly = stated
        .as_ref()
        .map(|a| ReferenceAssembly::from(a.as_str().to_owned()));
    let build = match stated.map(|a| a.as_str().parse::<Build>()) {
        Some(Ok(build)) => Some(build),
        _ => None,
    };
    let chromosome = fields.field("representations.chromosome", g.chromosome);
    let notations = fields.fields("genomicAlleles.hgvs", g.hgvs);
    let coordinates = fields.field("genomicAlleles.coordinates", g.coordinates);
    problems.extend(fields.list);
    for notation in notations {
        let expression = match Expression::hgvs(notation.clone()) {
            Ok(value) => value,
            Err(_) => {
                out.unchecked(&notation, assembly.clone());
                continue;
            }
        };
        let sequence = notation
            .as_str()
            .parse::<biodata::HgvsText>()
            .and_then(|h| h.accession());
        let agrees = chromosome.as_ref().is_none_or(|given| {
            build
                .zip(sequence.as_ref().ok())
                .is_none_or(|(build, accession)| {
                    biodata::Chromosome::from_accession(*accession, build).is_ok_and(|chromosome| {
                        biodata::parse_chromosome(given.as_str()) == Ok(chromosome)
                    })
                })
        });
        if !agrees {
            problems.push(problem(
                Source::AlleleRegistry,
                Some(record.clone()),
                "representations.chromosome",
            ));
        }
        let allele = coordinates
            .as_deref()
            .and_then(|coordinates| located_allele(sequence.ok()?, coordinates));
        if allele.is_none() && coordinates.is_some() {
            problems.push(problem(
                Source::AlleleRegistry,
                Some(record.clone()),
                "representations.allele",
            ));
        }
        match Representation::new(
            Source::AlleleRegistry.text(),
            expression,
            build,
            assembly.clone(),
            allele.filter(|_| agrees),
        ) {
            Ok(representation) => out.checked.push(representation),
            Err(_) => {
                out.unchecked(&notation, assembly.clone());
                problems.push(problem(
                    Source::AlleleRegistry,
                    Some(record.clone()),
                    "representations.build",
                ));
            }
        }
    }
}

fn located_allele(sequence: Accession, coordinates: &[Coordinate]) -> Option<Allele> {
    let [coordinate] = coordinates else {
        return None;
    };
    Allele::new(
        SequenceLocation::new(sequence, Span0::new(coordinate.start, coordinate.end).ok()?),
        coordinate.reference.parse().ok()?,
        coordinate.allele.parse().ok()?,
    )
    .ok()
}
