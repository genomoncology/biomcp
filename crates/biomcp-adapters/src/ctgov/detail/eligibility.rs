//! Structured eligibility fields; a missing age bound is the registry saying no limit.
use super::{Eligibility, Problems};
use crate::raw::Field;
use biodata::{TrialAgeBound, TrialEligibility};

impl Eligibility {
    pub(super) fn mapped(self, problems: &mut Problems) -> TrialEligibility {
        let minimum_age = age("minimumAge", self.minimum_age, problems);
        let maximum_age = age("maximumAge", self.maximum_age, problems);
        let (sex, unlisted_sex) = super::listed("sex", self.sex, problems);
        {
            let mut record = TrialEligibility::default();
            record.minimum_age = minimum_age;
            record.maximum_age = maximum_age;
            record.sex = sex;
            record.unlisted_sex = unlisted_sex;
            record.healthy_volunteers =
                problems.field("healthyVolunteers", self.healthy_volunteers);
            record.criteria = problems.field("eligibilityCriteria", self.eligibility_criteria);
            record
        }
    }
}
fn age(
    field: &str,
    value: Option<Field<Box<str>>>,
    problems: &mut Problems,
) -> Option<TrialAgeBound> {
    match value {
        None => Some(TrialAgeBound::NoLimit),
        Some(value) => problems
            .native_text(field, Some(value))
            .map(|raw| TrialAgeBound::Source { raw }),
    }
}
