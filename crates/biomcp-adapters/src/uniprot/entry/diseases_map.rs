use super::sections_raw as raw;
use crate::mapped::Problems;
use biodata::{
    Curie, ProteinDisease, ProteinDiseaseComment, ProteinDiseaseNote, ProteinEvidence,
    SourceIdentifier,
};

pub(super) fn disease_comment(
    row: raw::Comment,
    p: &mut Problems,
) -> Option<ProteinDiseaseComment> {
    let molecule = p.source_field("diseases.molecule", row.molecule);
    let disease = p.field("diseases.disease", row.disease).and_then(|d| {
        let name = p.source_field("diseases.disease.diseaseId", d.disease_id)?;
        let mut record = ProteinDisease::new(name);
        record.id = p.source_field("diseases.disease.diseaseAccession", d.disease_accession);
        record.acronym = p.source_field("diseases.disease.acronym", d.acronym);
        record.description = p.source_field("diseases.disease.description", d.description);
        record.xref = p
            .field(
                "diseases.disease.diseaseCrossReference",
                d.disease_cross_reference,
            )
            .and_then(|x| {
                let db = p.source_field(
                    "diseases.disease.diseaseCrossReference.database",
                    x.database,
                )?;
                let id = p.source_field("diseases.disease.diseaseCrossReference.id", x.id)?;
                Some(SourceIdentifier::new(db, id))
            });
        let rows = p.fields("diseases.disease.evidences", d.evidences);
        record.evidence = protein_evidence(rows.into_vec(), p);
        Some(record)
    });
    let mut notes = Vec::new();
    if let Some(note) = p.field("diseases.note", row.note) {
        for paragraph in p.fields("diseases.note.texts", note.texts) {
            let rows = p.fields("diseases.note.evidences", paragraph.evidences);
            let mut item = ProteinDiseaseNote::new(paragraph.value);
            item.evidence = protein_evidence(rows.into_vec(), p);
            notes.push(item);
        }
    }
    p.optional(
        "diseases",
        Some(ProteinDiseaseComment::new(disease, notes.into(), molecule)),
    )
}

fn protein_evidence(rows: Vec<raw::Evidence>, p: &mut Problems) -> Box<[ProteinEvidence]> {
    rows.into_iter()
        .filter_map(|e| {
            let code = p.optional(
                "evidence.evidenceCode",
                Some(e.evidence_code.as_str().parse::<Curie>()),
            )?;
            let mut item = ProteinEvidence::new(code);
            item.source = p.source_field("evidence.source", e.source);
            item.id = p.source_field("evidence.id", e.id);
            Some(item)
        })
        .collect()
}
