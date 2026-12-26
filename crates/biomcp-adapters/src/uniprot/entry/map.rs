use super::{Entry, raw};
use crate::{Mapped, mapped::Problems, raw::Field};
use biodata::{Protein, ProteinAudit, ProteinHeader, Text, UniProtIsoform};
use biomcp_types::Source;

pub(in crate::uniprot) fn description(
    raw: Option<Field<raw::Description>>,
    p: &mut Problems,
) -> Option<Text> {
    let raw = p.field("protein_name", raw)?;
    let name = p.field("protein_name", raw.recommended_name)?;
    let value = p.field("protein_name", name.full_name)?;
    p.source_field("protein_name", value.value)
}
pub(in crate::uniprot) fn length(raw: &raw::Sequence, p: &mut Problems) -> Option<u32> {
    p.optional(
        "length",
        raw.length
            .as_ref()
            .map(|v| v.as_ref().copied().filter(|n| *n > 0).ok_or(())),
    )
}
fn audit(raw: Option<Field<raw::Audit>>, p: &mut Problems) -> ProteinAudit {
    let mut value = ProteinAudit::default();
    if let Some(raw) = p.field("entryAudit", raw) {
        value.entry_version = p.field("entryAudit.entryVersion", raw.entry_version);
        value.sequence_version = p.field("entryAudit.sequenceVersion", raw.sequence_version);
        value.first_public = p
            .field("entryAudit.firstPublicDate", raw.first_public_date)
            .map(Into::into);
        value.last_annotation_update = p
            .field(
                "entryAudit.lastAnnotationUpdateDate",
                raw.last_annotation_update_date,
            )
            .map(Into::into);
        value.last_sequence_update = p
            .field(
                "entryAudit.lastSequenceUpdateDate",
                raw.last_sequence_update_date,
            )
            .map(Into::into);
    }
    value
}
fn sequence(
    raw: Option<raw::Sequence>,
    id: &UniProtIsoform,
    length: Option<u32>,
    audit: &ProteinAudit,
    p: &mut Problems,
) -> Option<biodata::ProteinSequence> {
    let raw = raw?;
    let residues = p.field("sequence.value", raw.value);
    let crc64 = p.source_field("sequence.crc64", raw.crc64);
    let md5 = p.source_field("sequence.md5", raw.md5);
    let length = length?;
    let residues = p.optional(
        "sequence.value",
        residues.map(|r| {
            if r.as_str().len() == length as usize {
                Ok(r)
            } else {
                Err(())
            }
        }),
    )?;
    Some({
        let mut record = biodata::ProteinSequence::new(id.clone(), residues, length, audit.clone());
        record.crc64 = crc64;
        record.md5 = md5;
        record
    })
}
/// One gene of an entry and the names UniProt gives that gene alone. An entry can hold several
/// genes that code for the same protein, such as H2AB2 and H2AB3.
pub(in crate::uniprot) struct Gene {
    /// The symbol UniProt gives the gene, when it gives one.
    pub symbol: Option<Text>,
    /// The gene's synonyms, ordered locus names and ORF names.
    pub others: Vec<Text>,
}
pub(in crate::uniprot) fn genes(
    raw: Option<Field<Vec<Field<raw::Gene>>>>,
    p: &mut Problems,
) -> Vec<Gene> {
    let mut genes = Vec::new();
    for gene in p.fields("genes", raw) {
        let symbol = p
            .field("genes.geneName", gene.gene_name)
            .and_then(|value| p.required_source_field("genes.geneName", value.value));
        let mut others = Vec::new();
        for (field, values) in [
            ("genes.synonyms", gene.synonyms),
            ("genes.orderedLocusNames", gene.ordered_locus_names),
            ("genes.orfNames", gene.orf_names),
        ] {
            for value in p.fields(field, values) {
                others.extend(p.required_source_field(field, value.value));
            }
        }
        genes.push(Gene { symbol, others });
    }
    genes
}
pub(in crate::uniprot) fn entry(raw: raw::Entry, id: &UniProtIsoform) -> Mapped<Option<Entry>> {
    let mut p = Problems {
        source: Source::UniProt,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    if !raw.admitted(id) {
        p.required::<()>(
            if raw.primary_accession != *id {
                "primaryAccession"
            } else {
                "reviewed_human"
            },
            None,
        );
        return Mapped {
            refusals: crate::Refusal::Refused,
            value: None,
            problems: p.list,
        };
    }
    let audit = audit(raw.entry_audit, &mut p);
    let feature_rows = p.fields("features", raw.features);
    let features = super::sections_map::features(feature_rows.into_vec(), id, &audit, &mut p);
    let reference_rows = p
        .fields("uniProtKBCrossReferences", raw.uni_prot_kb_cross_references)
        .into_vec();
    let (structures, isoform_transcripts) =
        super::sections_map::cross_references(reference_rows, &mut p);
    let comment_rows = p.fields("comments", raw.comments);
    let (isoforms, function, diseases) =
        super::sections_map::comments(comment_rows.into_vec(), &isoform_transcripts, id, &mut p);
    let seq = p.field("sequence", raw.sequence);
    let length = seq.as_ref().and_then(|seq| length(seq, &mut p));
    let sequence = sequence(seq, id, length, &audit, &mut p);
    let name = description(raw.protein_description, &mut p);
    let entry_id = p.source_field("uniProtkbId", raw.uni_protkb_id);
    let gene_names = genes(raw.genes, &mut p)
        .into_iter()
        .flat_map(|gene| gene.symbol.into_iter().chain(gene.others))
        .collect();
    let url = crate::mapped::text(&format!("https://www.uniprot.org/uniprotkb/{id}/entry"));
    let value = p.optional("url", Some(url)).map(|url| Entry {
        header: {
            let mut record = ProteinHeader::new(
                {
                    let mut record = Protein::new(raw.primary_accession);
                    record.name = name;
                    record.length = length;

                    record
                },
                9606,
                true,
                url,
            );
            record.entry_id = entry_id;
            record.gene_names = gene_names;

            record
        },
        audit,
        features,
        isoforms,
        function,
        diseases,
        structures,
        sequence,
    });
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: p.list,
    }
}
