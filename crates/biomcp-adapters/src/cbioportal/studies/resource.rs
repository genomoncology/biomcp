//! Native resource metadata keeps its study and access context strict.
use serde::Deserialize;
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Resource {
    resource_id: Option<crate::raw::Field<biodata::StudyResourceId>>,
    display_name: Option<crate::raw::Field<Box<str>>>,
    description: Option<crate::raw::Field<Box<str>>>,
    resource_type: Option<crate::raw::Field<biodata::Text>>,
    priority: Option<crate::raw::Field<biodata::Text>>,
    open_by_default: bool,
    cancer_study_identifier: biodata::StudyId,
    sample_count: Option<crate::raw::Field<u64>>,
    patient_count: Option<crate::raw::Field<u64>>,
}
impl Resource {
    pub(super) fn study(&self) -> &biodata::StudyId {
        &self.cancer_study_identifier
    }
    pub(super) fn mapped(
        self,
        problems: &mut crate::mapped::Problems,
        refusals: &mut crate::Refusal,
    ) -> Option<biodata::StudyResourceCount> {
        let Some(resource_id) =
            problems.required_field("resourceCounts.resourceId", self.resource_id)
        else {
            *refusals = crate::Refusal::Refused;
            return None;
        };
        Some({
            let mut record = biodata::StudyResourceCount::new(
                resource_id,
                self.open_by_default,
                self.cancer_study_identifier,
            );
            record.display_name =
                problems.required_field("resourceCounts.displayName", self.display_name);
            record.description =
                problems.required_field("resourceCounts.description", self.description);
            record.resource_type =
                problems.required_field("resourceCounts.resourceType", self.resource_type);
            record.priority = problems.required_field("resourceCounts.priority", self.priority);
            record.sample_count =
                problems.required_field("resourceCounts.sampleCount", self.sample_count);
            record.patient_count =
                problems.required_field("resourceCounts.patientCount", self.patient_count);
            record
        })
    }
}
