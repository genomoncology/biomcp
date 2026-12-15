//! Each native optional value crosses the existing named-field boundary.
use super::variant as raw;
use crate::{
    mapped::{Problems, optional_text as text},
    raw::Field,
};
use biodata::{
    DiseaseConcept, DrugConcept, FrameworkCode, OncokbLevelCode as L, Term, Text, TextCitation,
};

pub(super) fn tumor(
    raw: Option<Field<raw::TumorType>>,
    field: &str,
    cx: &mut Problems,
) -> Option<DiseaseConcept> {
    let raw = cx.field(field, raw)?;
    let id_field = format!("{field}.code");
    let id = text(raw.code, &id_field, cx)
        .and_then(|id| cx.optional(&id_field, Some(format!("ONCOTREE:{id}").parse())));
    let label = text(raw.name, &format!("{field}.name"), cx);
    Some({
        let mut record = DiseaseConcept::default();
        record.id = id;
        record.label = label;
        record
    })
}
pub(super) fn drugs(
    raw: Option<Field<Vec<Field<raw::Drug>>>>,
    field: &str,
    cx: &mut Problems,
) -> Box<[DrugConcept]> {
    cx.fields(field, raw)
        .into_vec()
        .into_iter()
        .map(|raw| {
            let id_field = format!("{field}.ncitCode");
            let id = text(raw.ncit_code, &id_field, cx)
                .and_then(|id| cx.optional(&id_field, Some(format!("NCIT:{id}").parse())));
            let label = text(raw.drug_name, &format!("{field}.drugName"), cx);
            {
                let mut record = DrugConcept::default();
                record.id = id;
                record.label = label;
                record
            }
        })
        .collect()
}
pub(super) fn abstracts(
    raw: Option<Field<Vec<Field<raw::Abstract>>>>,
    field: &str,
    cx: &mut Problems,
) -> Box<[TextCitation]> {
    cx.fields(field, raw)
        .into_vec()
        .into_iter()
        .map(|raw| {
            let mut record = TextCitation::default();
            record.text = cx
                .field(&format!("{field}.abstractContent"), raw.abstract_content)
                .map(String::into_boxed_str);
            record.link = cx.field(&format!("{field}.link"), raw.link);
            record
        })
        .collect()
}
pub(super) fn level(raw: Option<Field<Text>>, field: &str, cx: &mut Problems) -> Option<Term> {
    let label = cx.field(field, raw)?;
    let code = match label.as_str() {
        "LEVEL_1" => Some(L::Level1),
        "LEVEL_2" => Some(L::Level2),
        "LEVEL_3A" => Some(L::Level3a),
        "LEVEL_3B" => Some(L::Level3b),
        "LEVEL_4" => Some(L::Level4),
        "LEVEL_R1" => Some(L::LevelR1),
        "LEVEL_R2" => Some(L::LevelR2),
        "LEVEL_Dx1" => Some(L::LevelDx1),
        "LEVEL_Dx2" => Some(L::LevelDx2),
        "LEVEL_Dx3" => Some(L::LevelDx3),
        "LEVEL_Px1" => Some(L::LevelPx1),
        "LEVEL_Px2" => Some(L::LevelPx2),
        "LEVEL_Px3" => Some(L::LevelPx3),
        _ => {
            cx.required::<()>(field, None);
            None
        }
    };
    Some({
        let mut record = Term::new(label);
        record.codings = code.map(FrameworkCode::OncokbLevel).into_iter().collect();
        record
    })
}
