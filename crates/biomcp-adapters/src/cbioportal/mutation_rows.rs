//! cBioPortal mutation rows as BioData records, shared by the live read and the saved-reply conversion.
use crate::{mapped::Problems, raw::Field};
use biodata::{StudyMutation, Text};
use biomcp_types::Source;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Mutation {
    sample_id: Text,
    protein_change: Option<Field<Text>>,
    mutation_type: Option<Field<Text>>,
}
/// One mutation row as BioData's record; a row without a sample is left out.
pub(crate) fn mutation(problems: &mut Problems, value: Field<Mutation>) -> Option<StudyMutation> {
    let row = problems.field("sampleId", Some(value))?;
    problems.record = Some(row.sample_id.clone());
    Some({
        let mut record = StudyMutation::new(row.sample_id);
        record.protein_change = problems.field("proteinChange", row.protein_change);
        record.mutation_type = problems.field("mutationType", row.mutation_type);
        record
    })
}
/// Turn a saved cBioPortal molecular-profile mutation reply (`.../mutations/fetch` or
/// `.../mutations`, `projection=SUMMARY`) into its BioData mutation rows, with no network. Rows
/// without a sample are left out, as in BioMCP's replies, and BioMCP maps the rest the same way.
/// The rows are not checked against a requested study, profile or gene.
pub fn to_mutations(reply: &[u8]) -> Result<Vec<StudyMutation>, crate::ConvertError> {
    let rows: Vec<Field<Mutation>> = crate::convert::json(reply)?;
    let mut problems = Problems {
        source: Source::Cbioportal,
        record: None,
        list: Vec::new(),
    };
    Ok(rows
        .into_iter()
        .filter_map(|r| mutation(&mut problems, r))
        .collect())
}
