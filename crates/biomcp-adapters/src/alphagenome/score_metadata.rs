//! Map native score metadata independently of complete tensor protocol admission.
//! NaN scores remain native content; optional nonzero_mean follows a finite metadata contract.
//! A vocabulary number outside the published list keeps its row in an `unlisted_*` field.
//! <https://raw.githubusercontent.com/google-deepmind/alphagenome/55943112b83439e0c2512110f1ae607d4b5b492a/src/alphagenome/models/v1/variant_scoring_utils.py>
use super::proto;
use crate::mapped::Problems;
use biodata::{AlphaGenomeBiosample, AlphaGenomeGene, AlphaGenomeOntology, AlphaGenomeTrack};
use biomcp_decode::BadReply;
use serde::de::{DeserializeOwned, value::StrDeserializer};
fn native<T: DeserializeOwned>(name: &str) -> Result<T, BadReply> {
    T::deserialize(StrDeserializer::<serde::de::value::Error>::new(name)).map_err(|_| BadReply)
}
/// Read a publisher enum number: the listed value, or the number itself with one field problem.
fn listed<T: DeserializeOwned, E>(
    problems: &mut Problems,
    field: &str,
    number: i32,
    name: Result<&'static str, E>,
) -> (Option<T>, Option<i64>) {
    match name.map_err(|_| BadReply).and_then(native) {
        Ok(value) => (Some(value), None),
        Err(BadReply) => {
            problems.required::<()>(field, None);
            (None, Some(i64::from(number)))
        }
    }
}
fn strand(number: i32) -> Result<&'static str, prost::UnknownEnumValue> {
    proto::Strand::try_from(number).map(|value| value.as_str_name())
}
fn boxed(value: Option<String>) -> Option<Box<str>> {
    value.map(String::into_boxed_str)
}
pub(super) fn variant(value: &proto::Variant) -> Result<biodata::vcf::Site, BadReply> {
    let position = u32::try_from(value.position).map_err(|_| BadReply)?;
    biodata::vcf::Site::new(
        value.chromosome.parse().map_err(|_| BadReply)?,
        biodata::Position1::new(position).map_err(|_| BadReply)?,
        None,
        value.reference_bases.parse().map_err(|_| BadReply)?,
        [biodata::vcf::Alternate::Sequence(
            value.alternate_bases.parse().map_err(|_| BadReply)?,
        )],
    )
    .map_err(|_| BadReply)
}
pub(super) fn gene(
    value: proto::GeneScorerMetadata,
    path: &str,
    problems: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Option<AlphaGenomeGene> {
    let field = format!("{path}.gene_id");
    let Some(_) = problems.optional(
        &field,
        Some(value.gene_id.parse::<biodata::EnsemblGeneId>()),
    ) else {
        *refusals = crate::Refusal::Refused;
        return None;
    };
    let Some(gene_id) = problems.optional(&field, Some(crate::mapped::text(&value.gene_id))) else {
        *refusals = crate::Refusal::Refused;
        return None;
    };
    let (strand, unlisted_strand) = value.strand.map_or((None, None), |number| {
        listed(problems, &format!("{path}.strand"), number, strand(number))
    });
    Some({
        let mut record = AlphaGenomeGene::new(gene_id);
        record.name = boxed(value.name);
        record.strand = strand;
        record.unlisted_strand = unlisted_strand;
        record.kind = boxed(value.r#type);
        record.junction_start = value.junction_start;
        record.junction_end = value.junction_end;
        record
    })
}
pub(super) fn track(
    value: proto::TrackMetadata,
    path: &str,
    problems: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Option<AlphaGenomeTrack> {
    let Some(_) = problems.optional(
        &format!("{path}.name"),
        Some(crate::mapped::text(&value.name)),
    ) else {
        *refusals = crate::Refusal::Refused;
        return None;
    };
    let (strand, unlisted_strand) = listed(
        problems,
        &format!("{path}.strand"),
        value.strand,
        strand(value.strand),
    );
    let nonzero_mean = problems.optional(
        &format!("{path}.nonzero_mean"),
        value
            .nonzero_mean
            .map(|value| biodata::FiniteNumber::try_from(f64::from(value)).map_err(|_| BadReply)),
    );
    let (endedness, unlisted_endedness) = value.endedness.map_or((None, None), |number| {
        let name = proto::Endedness::try_from(number).map(|value| value.as_str_name());
        listed(problems, &format!("{path}.endedness"), number, name)
    });
    let (ontology_term, unlisted_ontology_namespace, unlisted_ontology_id) = value
        .ontology_term
        .map_or((None, None, None), |value| ontology(value, path, problems));
    Some({
        let mut record = AlphaGenomeTrack::new(value.name.into_boxed_str());
        record.strand = strand;
        record.unlisted_strand = unlisted_strand;
        record.ontology_term = ontology_term;
        record.unlisted_ontology_namespace = unlisted_ontology_namespace;
        record.unlisted_ontology_id = unlisted_ontology_id;
        record.biosample = value
            .biosample
            .map(|value| biosample(value, path, problems));
        record.assay = boxed(value.assay);
        record.histone_mark_code = boxed(value.histone_mark_code);
        record.transcription_factor_code = boxed(value.transcription_factor_code);
        record.gtex_tissue = boxed(value.gtex_tissue);
        record.data_source = boxed(value.data_source);
        record.endedness = endedness;
        record.unlisted_endedness = unlisted_endedness;
        record.genetically_modified = value.genetically_modified;
        record.nonzero_mean = nonzero_mean;
        record
    })
}
/// A listed vocabulary gives the identifier; an unlisted one keeps its number and the term ID apart.
fn ontology(
    value: proto::OntologyTerm,
    path: &str,
    problems: &mut Problems,
) -> (Option<AlphaGenomeOntology>, Option<i64>, Option<i64>) {
    let (namespace, unlisted_namespace) = listed(
        problems,
        &format!("{path}.ontology_term.ontology_type"),
        value.ontology_type,
        proto::OntologyType::try_from(value.ontology_type).map(|value| value.as_str_name()),
    );
    match namespace {
        Some(namespace) => (
            Some(AlphaGenomeOntology::new(namespace, value.id)),
            None,
            None,
        ),
        None => (None, unlisted_namespace, Some(value.id)),
    }
}
fn biosample(value: proto::Biosample, path: &str, problems: &mut Problems) -> AlphaGenomeBiosample {
    let (kind, unlisted_type) = listed(
        problems,
        &format!("{path}.biosample.type"),
        value.r#type,
        proto::BiosampleType::try_from(value.r#type).map(|value| value.as_str_name()),
    );
    {
        let mut record = AlphaGenomeBiosample::new(value.name.into_boxed_str());
        record.kind = kind;
        record.unlisted_type = unlisted_type;
        record.stage = boxed(value.stage);
        record
    }
}
