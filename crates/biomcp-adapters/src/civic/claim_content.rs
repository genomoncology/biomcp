use super::variant_raw as raw;
use crate::mapped::Problems;
use biodata::{Attribution, DiseaseConcept, Term, Text};
use biomcp_types::{CivicNativeClaim, CivicTherapy, DrugHeader, DrugSource, Source};
pub(super) fn term(value: &str, cx: &mut Problems) -> Option<Term> {
    cx.text("significance", Some(value)).map(Term::new)
}
pub(super) fn condition(
    raw: Option<crate::raw::Field<raw::Disease>>,
    cx: &mut Problems,
) -> Option<DiseaseConcept> {
    let raw = cx.field("disease", raw)?;
    let label = cx.source_field("disease.name", raw.name);
    let id = cx
        .field("disease.doid", raw.doid)
        .and_then(|id| cx.optional("disease.doid", Some(format!("DOID:{id}").parse())));
    Some({
        let mut record = DiseaseConcept::default();
        record.id = id;
        record.label = label;
        record
    })
}
pub(super) fn therapies(
    raw: Option<crate::raw::Field<Vec<crate::raw::Field<raw::Therapy>>>>,
    cx: &mut Problems,
) -> (Box<[CivicTherapy]>, Box<[DrugHeader]>) {
    let mut native = Vec::new();
    let mut headers = Vec::new();
    for row in cx.fields("therapies", raw).into_vec() {
        let id = cx.field("therapies.id", row.id).and_then(|id| {
            cx.optional(
                "therapies.id",
                Some(if raw::id(id) { Ok(id) } else { Err(()) }),
            )
        });
        // variant_claims::build names a missing name without unmapping the claim.
        let label = cx.source_field("therapies.name", row.name);
        if let Some(id) = id
            && let Some(id) = cx.optional("therapies.id", Some(id.to_string().parse()))
        {
            headers.push(DrugHeader {
                name_resolution: None,
                matched_name: None,
                matched_sentence: None,
                currency_notice: None,
                name_status: None,
                application_type_status: None,
                identity: {
                    let mut record = biodata::DrugIdentity::new(
                        id,
                        DrugSource::Civic.source().text(),
                        biodata::DrugIdentityLevel::Unknown,
                    );
                    record.name = label.clone();

                    record
                },
            });
        }
        native.push({
            let mut record = CivicTherapy::default();
            record.id = id.map(|id| biodata::SourceIdentifier::new(biodata::text!("CIViC"), id));
            record.label = label;
            record
        });
    }
    (native.into(), headers.into())
}
pub(super) fn reference(
    raw: Option<crate::raw::Field<raw::Citation>>,
    cx: &mut Problems,
) -> Option<biodata::SourceReference> {
    let raw = cx.field("source", raw)?;
    let system = cx.field("source.sourceType", raw.source_type);
    let id = cx.field("source.citationId", raw.citation_id)?;
    Some(crate::assertion::reference(
        biodata::SourceReferenceRole::ClassificationSupport,
        system,
        id,
        cx,
    ))
}
pub(super) fn evidence_level(label: Text, cx: &mut Problems) -> Term {
    use biodata::CivicEvidenceLevelCode as L;
    let code = match label.as_str() {
        "A" => Some(L::A),
        "B" => Some(L::B),
        "C" => Some(L::C),
        "D" => Some(L::D),
        "E" => Some(L::E),
        _ => {
            cx.required::<()>("evidenceLevel", None);
            None
        }
    };
    {
        let mut record = Term::new(label);
        record.codings = code
            .map(biodata::FrameworkCode::CivicEvidenceLevel)
            .into_iter()
            .collect();
        record
    }
}
pub(super) fn native(
    classification: Option<Term>,
    strength: Option<Term>,
    condition: Option<DiseaseConcept>,
    therapies: &[CivicTherapy],
    allele_origin: Option<Term>,
    citations: Box<[biodata::Pmid]>,
) -> CivicNativeClaim {
    {
        let mut record = CivicNativeClaim::new(Attribution::new(Source::Civic.text()));
        record.classification = classification;
        record.strength = strength;
        record.condition = condition;
        record.therapies = therapies.into();
        record.allele_origin = allele_origin;
        record.citations = citations;
        record
    }
}
