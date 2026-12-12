//! Preserve independently mapped native descriptions and source messages.
use super::{Leg, RequestError, Source, fetch};
use crate::{Mapped, Refusal, mapped::Problems, raw::Field};
use biodata::{HgvsNormalizationField, SourceText};
use biomcp_types::{NormalizationMessage, NormalizationResult, VariantResolution};
/// Preserve source descriptions and messages without deriving a local equivalence.
pub fn normalize(leg: &Leg<'_>, input: &str) -> Result<Mapped<NormalizationResult>, RequestError> {
    let mut raw = fetch(leg, input)?;
    let mut problems = Problems {
        source: Source::Mutalyzer,
        record: crate::mapped::record(input),
        list: Vec::new(),
    };
    let mut result = NormalizationResult::unavailable(Source::Mutalyzer);
    let normalized = match raw.identity(input) {
        Ok(value) => value,
        Err(field) => {
            problems.required::<()>(field, None);
            return Ok(Mapped {
                refusals: crate::Refusal::Refused,
                value: result,
                problems: problems.list,
            });
        }
    };
    result.outcome = if raw.errors().is_empty() {
        VariantResolution::Resolved
    } else {
        VariantResolution::Rejected
    };
    result.normalization.normalized = normalized.map(|value| value.as_str().into());
    result.normalization.corrected =
        problems.field("corrected_description", raw.corrected_description.take());
    let mut refusals = Refusal::None;
    let mappings = mappings(&mut raw, &mut problems, &mut refusals);
    result.total_mappings = mappings.len() as u32;
    result.normalization.mappings = mappings.into_iter().flatten().collect();
    result.messages = messages(raw.errors, raw.warnings, raw.infos, &mut problems);
    if let Some(value) = problems.field("version", raw.version) {
        result.normalization.version = vec![HgvsNormalizationField {
            field: "version".into(),
            value,
        }]
        .into();
    }
    Ok(Mapped {
        refusals,
        value: result,
        problems: problems.list,
    })
}
fn mappings(
    raw: &mut super::Normalized,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Vec<Option<HgvsNormalizationField>> {
    let mut mappings = Vec::new();
    for (field, raw) in [
        ("protein.description", raw.protein.take()),
        ("rna.description", raw.rna.take()),
    ] {
        if let Some(row) = raw {
            mappings.push(mapping(field, None, description(row), problems, refusals));
        }
    }
    // A present group that cannot be read refuses its members; it holds at least one slot.
    if let Some(groups) = container(
        "equivalent_descriptions",
        raw.equivalent_descriptions.take(),
        problems,
        refusals,
        &mut mappings,
    ) {
        for (kind, rows) in groups {
            let field = format!("equivalent_descriptions.{kind}");
            if let Some(rows) = container(&field, Some(rows), problems, refusals, &mut mappings) {
                mappings.extend(rows.into_iter().enumerate().map(|(index, row)| {
                    mapping(&field, Some(index), description(row), problems, refusals)
                }));
            }
        }
    }
    let field = "back_translated_descriptions";
    let rows = raw.back_translated_descriptions.take();
    if let Some(rows) = container(field, rows, problems, refusals, &mut mappings) {
        mappings.extend(
            rows.into_iter().enumerate().map(|(index, value)| {
                mapping(field, Some(index), value.value(), problems, refusals)
            }),
        );
    }
    mappings
}

fn container<T>(
    field: &str,
    raw: Option<Field<T>>,
    problems: &mut Problems,
    refusals: &mut Refusal,
    mappings: &mut Vec<Option<HgvsNormalizationField>>,
) -> Option<T> {
    let value = problems.member(field, raw?.value().ok_or(()), refusals);
    if value.is_none() {
        mappings.push(None);
    }
    value
}

fn description(row: Field<super::Description>) -> Option<SourceText> {
    row.value()?.description.value()
}

fn mapping(
    field: &str,
    index: Option<usize>,
    value: Option<SourceText>,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Option<HgvsNormalizationField> {
    let location = index.map_or_else(|| field.to_owned(), |index| format!("{field}.{index}"));
    let value = problems.member(&location, value.ok_or(()), refusals)?;
    Some(HgvsNormalizationField {
        field: field.into(),
        value,
    })
}

fn messages(
    errors: Option<Vec<super::Message>>,
    warnings: Option<Field<Vec<Field<super::Message>>>>,
    infos: Option<Field<Vec<Field<super::Message>>>>,
    problems: &mut Problems,
) -> Box<[NormalizationMessage]> {
    let mut messages = Vec::new();
    for (category, rows) in [
        ("errors", errors.unwrap_or_default().into_boxed_slice()),
        ("warnings", problems.fields("warnings", warnings)),
        ("infos", problems.fields("infos", infos)),
    ] {
        for row in rows {
            let text = match row.details {
                None => "".into(),
                Some(raw) => {
                    let Some(text) = problems.field(&format!("{category}.details"), Some(raw))
                    else {
                        continue;
                    };
                    text
                }
            };
            messages.push(NormalizationMessage {
                category: category.into(),
                code: Some(row.code.to_string().into()),
                text: text.as_str().into(),
            });
        }
    }
    messages.into()
}
