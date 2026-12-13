//! Native collection positions identify response groups without inventing publisher IDs.
use super::{variant as raw, variant_map_support as map};
use crate::{mapped::Problems, raw::Field};
use biodata::{CuratedImplication, Term};
use biomcp_types::OncokbVariantRecord as Record;

pub(super) fn treatments(
    raw: Option<Field<Vec<Field<raw::Treatment>>>>,
    cx: &mut Problems,
) -> Vec<Record> {
    let Some(rows) = cx.field("treatments", raw) else {
        return Vec::new();
    };
    rows.into_iter()
        .enumerate()
        .filter_map(|(index, raw)| {
            let field = format!("treatments[{index}]");
            let raw = cx.field(&field, Some(raw))?;
            let tumor_type = map::tumor(
                raw.level_associated_cancer_type,
                &format!("{field}.levelAssociatedCancerType"),
                cx,
            );
            let drugs = map::drugs(raw.drugs, &format!("{field}.drugs"), cx);
            let alterations =
                crate::mapped::optional_texts(raw.alterations, &format!("{field}.alterations"), cx);
            let excluded = format!("{field}.levelExcludedCancerTypes");
            let excluded_tumor_types = cx
                .fields(&excluded, raw.level_excluded_cancer_types)
                .into_vec()
                .into_iter()
                .filter_map(|raw| map::tumor(Some(Field::Value(raw)), &excluded, cx))
                .collect();
            Some(Record::Implication {
                field: "treatments".into(),
                ordinal: index as u32,
                implication: Box::new({
                    let mut converted = CuratedImplication::default();
                    converted.level = map::level(raw.level, &format!("{field}.level"), cx);
                    converted.tumor_type = tumor_type;
                    converted.drugs = drugs;
                    converted.alterations = alterations;
                    converted.statement_unmapped = true;
                    converted.citations =
                        crate::mapped::optional_pmids(raw.pmids, &format!("{field}.pmids"), cx);
                    converted.abstracts =
                        map::abstracts(raw.abstracts, &format!("{field}.abstracts"), cx);
                    converted.description = cx
                        .field(&format!("{field}.description"), raw.description)
                        .map(String::into_boxed_str);
                    converted.excluded_tumor_types = excluded_tumor_types;
                    converted.approved_indications = crate::mapped::optional_texts(
                        raw.approved_indications,
                        &format!("{field}.approvedIndications"),
                        cx,
                    );
                    converted.fda_level = crate::mapped::optional_text(
                        raw.fda_level,
                        &format!("{field}.fdaLevel"),
                        cx,
                    )
                    .map(Term::new);
                    converted
                }),
            })
        })
        .collect()
}
pub(super) fn implications(
    raw: Option<Field<Vec<Field<raw::Implication>>>>,
    collection: &str,
    cx: &mut Problems,
) -> Vec<Record> {
    let Some(rows) = cx.field(collection, raw) else {
        return Vec::new();
    };
    rows.into_iter()
        .enumerate()
        .filter_map(|(index, raw)| {
            let field = format!("{collection}[{index}]");
            let raw = cx.field(&field, Some(raw))?;
            Some(Record::Implication {
                field: collection.into(),
                ordinal: index as u32,
                implication: Box::new({
                    let mut record = CuratedImplication::default();
                    record.level = map::level(
                        raw.level_of_evidence,
                        &format!("{field}.levelOfEvidence"),
                        cx,
                    );
                    record.tumor_type =
                        map::tumor(raw.tumor_type, &format!("{field}.tumorType"), cx);
                    record.drugs = Box::default();
                    record.alterations = crate::mapped::optional_texts(
                        raw.alterations,
                        &format!("{field}.alterations"),
                        cx,
                    );
                    record.statement_unmapped = true;
                    record.citations =
                        crate::mapped::optional_pmids(raw.pmids, &format!("{field}.pmids"), cx);
                    record.abstracts =
                        map::abstracts(raw.abstracts, &format!("{field}.abstracts"), cx);
                    record.description = cx
                        .field(&format!("{field}.description"), raw.description)
                        .map(String::into_boxed_str);
                    record.excluded_tumor_types = Box::default();
                    record.approved_indications = Box::default();
                    record
                }),
            })
        })
        .collect()
}
