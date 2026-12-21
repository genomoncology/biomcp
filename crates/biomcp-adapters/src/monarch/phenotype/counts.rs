//! Native count identity stays independent of its label and scalar metadata.
use crate::{mapped::Problems, raw::Field};
use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub(super) struct Count {
    key: biodata::Curie,
    category: biodata::Curie,
    label: Option<Field<Box<str>>>,
    count: Option<Field<u64>>,
    count_direct: Option<Field<u64>>,
    count_with_orthologs: Option<Field<u64>>,
}
impl Count {
    pub(super) fn mapped(self, problems: &mut Problems) -> biodata::PhenotypeAssociationCount {
        {
            let mut record = biodata::PhenotypeAssociationCount::new(self.key, self.category);
            record.label = problems.required_field("association_counts.label", self.label);
            record.count = problems.required_field("association_counts.count", self.count);
            record.count_direct =
                problems.field("association_counts.count_direct", self.count_direct);
            record.count_with_orthologs = problems.field(
                "association_counts.count_with_orthologs",
                self.count_with_orthologs,
            );
            record
        }
    }
}
