use super::{Claim, vocab};
use crate::mapped::Problems;
use biodata::{Curie, Direction, SourceConcept, Statement, Text, VariantRef};
use biomcp_types::CivicCommonStatement;

pub(super) fn common(
    row: &Claim,
    subject: &VariantRef,
    direction: Direction,
    cx: &mut Problems,
) -> Option<CivicCommonStatement> {
    let kind = row.kind.as_ref()?;
    let significance = row.significance.as_ref()?;
    let mut claim = Statement::new(
        subject.clone().into(),
        vocab::proposition(kind.as_str())?,
        row.native.classification.clone()?,
        row.native.attribution.clone(),
    );
    claim.predicate = vocab::predicate(kind.as_str(), significance.as_str());
    claim.direction = Some(direction);
    claim.strength = row.native.strength.clone();
    claim.condition = row.native.condition.as_ref().and_then(|condition| {
        concept(
            condition.id.clone(),
            condition.label.as_ref(),
            "disease.doid",
            cx,
        )
    });
    // A therapy that is neither named nor identified leaves the claim native, never dropped.
    claim.therapies = row
        .native
        .therapies
        .iter()
        .map(|therapy| match (&therapy.label, &therapy.id) {
            (Some(label), _) => Some(SourceConcept::new(label.clone())),
            (None, Some(id)) => {
                let curie = format!("civic.tid:{}", id.id).parse::<Curie>();
                concept(
                    cx.optional("therapies.id", Some(curie)),
                    None,
                    "therapies.id",
                    cx,
                )
            }
            (None, None) => None,
        })
        .collect::<Option<_>>()?;
    claim.allele_origin = row.native.allele_origin.clone();
    claim.citations = row.native.citations.clone();
    Some({
        let mut record = CivicCommonStatement::new(claim);
        record.therapy_interaction_type = row.interaction.clone();
        record
    })
}

/// A concept the source identifies but leaves unnamed is stated by its identifier.
fn concept(
    id: Option<Curie>,
    label: Option<&Text>,
    field: &str,
    cx: &mut Problems,
) -> Option<SourceConcept> {
    let label = match (label, &id) {
        (Some(label), _) => label.clone(),
        (None, Some(id)) => cx.optional(field, Some(Text::new(id.as_str())))?,
        (None, None) => return None,
    };
    Some({
        let mut record = SourceConcept::new(label);
        record.id = id;
        record
    })
}
