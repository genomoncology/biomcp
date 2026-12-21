use super::sections_raw as raw;
use crate::mapped::Problems;
use biodata::{
    Attribution, Bound, ProteinAudit, ProteinCoordinateConvention, ProteinDiseaseComment,
    ProteinFeature, ProteinFunction, ProteinIsoform, ProteinIsoformStatus,
    ProteinIsoformTranscript, ProteinSequenceAvailability, ProteinStructureProperty,
    ProteinStructureRef, Term, Text, TranscriptId, UncertainSpan0, UniProtFeature, UniProtIsoform,
};
use std::collections::BTreeMap;

pub(super) fn evidence(rows: Vec<raw::Evidence>, p: &mut Problems) -> Box<[Text]> {
    rows.into_iter()
        .filter_map(|e| {
            let mut text = e.evidence_code.to_string();
            if let Some(source) = p.source_field("evidence.source", e.source) {
                text.push_str(&format!("|{source}"));
            }
            if let Some(id) = p.source_field("evidence.id", e.id) {
                text.push_str(&format!("|{id}"));
            }
            p.text("evidence", Some(&text))
        })
        .collect()
}
enum Side {
    Start,
    End,
}
fn bound(v: raw::Boundary, side: Side) -> Option<Bound> {
    if matches!(v.modifier, raw::Modifier::Unknown | raw::Modifier::Unsure) {
        return Bound::new(Some(1), None).ok();
    }
    let n = v.value?;
    if n == 0 {
        return None;
    }
    match v.modifier {
        raw::Modifier::Exact => Bound::new(Some(n), Some(n)).ok(),
        raw::Modifier::Outside if matches!(side, Side::Start) => Bound::new(None, Some(n)).ok(),
        raw::Modifier::Outside => Bound::new(Some(n), None).ok(),
        _ => None,
    }
}

pub(super) fn features(
    rows: Vec<raw::Feature>,
    id: &UniProtIsoform,
    audit: &ProteinAudit,
    p: &mut Problems,
) -> Vec<ProteinFeature> {
    rows.into_iter()
        .filter_map(|r| {
            let span = bound(r.location.start, Side::Start)
                .zip(bound(r.location.end, Side::End))
                .and_then(|(start, end)| {
                    p.optional(
                        "features.location",
                        Some(UncertainSpan0::from_inclusive(start, end)),
                    )
                });
            let span = p.required("features.location", span)?;
            let alternative = p.field("features.alternativeSequence", r.alternative_sequence);
            let (original, alternative) = alternative.map_or_else(
                || (None, Box::default()),
                |a| {
                    (
                        p.field("features.originalSequence", a.original_sequence),
                        p.fields("features.alternativeSequences", a.alternative_sequences),
                    )
                },
            );
            let evidence_rows = p.fields("evidence", r.evidences);
            Some(ProteinFeature::new(
                {
                    let mut converted = UniProtFeature::new(
                        r.location.sequence.unwrap_or_else(|| id.clone()),
                        span,
                        Term::new(r.kind),
                    );
                    converted.description = crate::mapped::field_text(
                        &mut p.list,
                        p.source,
                        p.record.clone(),
                        "features.description",
                        r.description,
                    );
                    converted.id = p.source_field("features.featureId", r.feature_id);
                    converted.original = original;
                    converted.alternative = alternative.into_vec();
                    converted.evidence = evidence(evidence_rows.into_vec(), p).into_vec();
                    converted
                },
                {
                    let mut converted = Attribution::new(
                        p.optional("attribution.source", Some(crate::mapped::text("uniprot")))?,
                    );
                    converted.record = crate::mapped::record(id);
                    converted.version = p.optional(
                        "entryAudit.entryVersion",
                        audit
                            .entry_version
                            .map(|v| crate::mapped::text(&v.to_string())),
                    );
                    converted.release = audit.release.clone();
                    converted.evaluated = audit.last_annotation_update.clone();
                    converted.url = p.optional(
                        "attribution.url",
                        Some(crate::mapped::text(&format!(
                            "https://www.uniprot.org/uniprotkb/{id}/entry"
                        ))),
                    );
                    converted
                },
                ProteinCoordinateConvention::OneBasedInclusive,
            ))
        })
        .collect()
}
pub(super) fn comments(
    rows: Vec<raw::Comment>,
    isoform_transcripts: &BTreeMap<UniProtIsoform, Vec<ProteinIsoformTranscript>>,
    _id: &UniProtIsoform,
    p: &mut Problems,
) -> (
    Vec<ProteinIsoform>,
    Vec<ProteinFunction>,
    Vec<ProteinDiseaseComment>,
) {
    let mut isoforms = Vec::new();
    let mut function = Vec::new();
    let mut diseases = Vec::new();
    for row in rows {
        if row.comment_type == "ALTERNATIVE PRODUCTS" {
            for r in p.fields("isoforms", row.isoforms) {
                isoforms.push(isoform(r, isoform_transcripts, p));
            }
        } else if row.comment_type == "FUNCTION" {
            let molecule = p.source_field("function.molecule", row.molecule);
            for paragraph in p.fields("function", row.texts) {
                let rows = p.fields("evidence", paragraph.evidences);
                function.push({
                    let mut record = ProteinFunction::new(paragraph.value);
                    record.molecule = molecule.clone();
                    record.evidence = evidence(rows.into_vec(), p);
                    record
                });
            }
        } else if row.comment_type == "DISEASE"
            && let Some(comment) = super::diseases_map::disease_comment(row, p)
        {
            diseases.push(comment);
        }
    }
    (isoforms, function, diseases)
}

fn isoform(
    r: raw::Isoform,
    isoform_transcripts: &BTreeMap<UniProtIsoform, Vec<ProteinIsoformTranscript>>,
    p: &mut Problems,
) -> ProteinIsoform {
    let name = p
        .field("isoforms.name", r.name)
        .and_then(|n| p.source_field("isoforms.name", n.value));
    let synonyms = p
        .fields("isoforms.synonyms", r.synonyms)
        .into_iter()
        .filter_map(|v| p.source_field("isoforms.synonyms", v.value))
        .collect();
    let sequence_ids = p
        .fields("isoforms.sequenceIds", r.sequence_ids)
        .into_iter()
        .map(Into::into)
        .collect();
    // A status outside UniProt's published list is kept as written.
    let status = p.field("isoforms.isoformSequenceStatus", r.isoform_sequence_status);
    let (sequence_status, unlisted_sequence_status) =
        match status.as_deref().map(str::parse::<ProteinIsoformStatus>) {
            None => (None, None),
            Some(Ok(listed)) => (Some(listed), None),
            Some(Err(_)) => (None, status),
        };
    let ids = p.fields("isoforms.isoformIds", r.isoform_ids);
    let mut transcripts = Vec::new();
    for id in &ids {
        if let Some(rows) = isoform_transcripts.get(id) {
            for row in rows {
                if !transcripts.contains(row) {
                    transcripts.push(row.clone());
                }
            }
        }
    }
    let mut record = ProteinIsoform::new(ProteinSequenceAvailability::NotChecked);
    record.ids = ids;
    record.name = name;
    record.synonyms = synonyms;
    record.sequence_status = sequence_status;
    record.unlisted_sequence_status = unlisted_sequence_status;
    record.sequence_ids = sequence_ids;
    record.transcripts = transcripts.into();
    record
}

pub(super) fn cross_references(
    rows: Vec<raw::CrossReference>,
    p: &mut Problems,
) -> (
    Vec<ProteinStructureRef>,
    BTreeMap<UniProtIsoform, Vec<ProteinIsoformTranscript>>,
) {
    let mut structures = Vec::new();
    let mut transcripts: BTreeMap<UniProtIsoform, Vec<ProteinIsoformTranscript>> = BTreeMap::new();
    for r in rows {
        if r.database.as_str() == "PDB" {
            let mut record = ProteinStructureRef::new(r.database, r.id);
            record.url = p.optional(
                "structures.url",
                Some(crate::mapped::text(&format!(
                    "https://www.rcsb.org/structure/{}",
                    record.id
                ))),
            );
            record.properties = p.fields("structures.properties", r.properties);
            structures.push(record);
        } else if let Some(isoform_id) = p.field("uniProtKBCrossReferences.isoformId", r.isoform_id)
            && let Some(row) = isoform_transcript(r.database, r.id, r.properties, p)
        {
            let list = transcripts.entry(isoform_id).or_default();
            if !list.contains(&row) {
                list.push(row);
            }
        }
    }
    (structures, transcripts)
}

fn isoform_transcript(
    database: Text,
    id: Text,
    properties: Option<crate::raw::Field<Vec<crate::raw::Field<ProteinStructureProperty>>>>,
    p: &mut Problems,
) -> Option<ProteinIsoformTranscript> {
    let props = p.fields("uniProtKBCrossReferences.properties", properties);
    let (transcript_text, protein_id) = match database.as_str() {
        "RefSeq" => (
            prop(&props, "NucleotideSequenceId")?,
            (id.as_str() != "-").then_some(id),
        ),
        "Ensembl" | "MANE-Select" => (id, prop(&props, "ProteinId")),
        _ => return None,
    };
    let transcript = p.optional(
        "isoforms.transcripts.transcript",
        Some(transcript_text.as_str().parse::<TranscriptId>()),
    )?;
    p.optional(
        "isoforms.transcripts",
        Some(ProteinIsoformTranscript::new(
            database, transcript, protein_id,
        )),
    )
}

fn prop(props: &[ProteinStructureProperty], key: &str) -> Option<Text> {
    props
        .iter()
        .find(|prop| prop.key.as_str() == key && prop.value.as_str() != "-")
        .map(|prop| prop.value.clone())
}
