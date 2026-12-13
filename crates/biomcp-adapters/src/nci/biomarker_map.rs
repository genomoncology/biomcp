//! Preserve native biomarker values with rejected optional fields disclosed.
use super::biomarker_raw::Page;
use crate::{Mapped, mapped::Problems};
use biodata::{BiomarkerConcept, BiomarkerConceptDetail};
use biomcp_types::Source;
pub(super) fn page(raw: Page) -> Mapped<Vec<BiomarkerConceptDetail>> {
    let mut problems = Vec::new();
    let value = raw
        .data
        .into_iter()
        .map(|row| {
            let mut p = Problems {
                source: Source::Nci,
                record: None,
                list: Vec::new(),
            };
            let value = {
                let mut record = BiomarkerConceptDetail::new({
                    let mut record = BiomarkerConcept::new(row.codes, p.fields("type", row.r#type));
                    record.name = p.source_field("name", row.name);
                    record.count = p.field("count", row.count);
                    record
                });
                record.synonyms = p
                    .optional_fields("synonyms", row.synonyms)
                    .map(|values| values.into_iter().map(Into::into).collect());
                record.parent_ids = p
                    .optional_fields("parent_ids", row.parent_ids)
                    .map(Vec::into_boxed_slice);
                record.ancestor_ids = p
                    .optional_fields("ancestor_ids", row.ancestor_ids)
                    .map(Vec::into_boxed_slice);
                record.eligibility_criterion = p
                    .optional_fields("eligibility_criterion", row.eligibility_criterion)
                    .map(Vec::into_boxed_slice);
                record
            };
            problems.extend(p.list);
            value
        })
        .collect();
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }
}
