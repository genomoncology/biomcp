//! Map publisher age numbers with their explicitly supplied units.
use crate::{mapped::Problems, raw::Field};
use biodata::{
    FiniteNumber, Text, TrialAgeBound, TrialCriterion, TrialEligibility, TrialSex,
    TrialStructuredEligibility, WithUnit,
};
use serde::Deserialize;
/// Structured fields and whole criteria from one record's eligibility object.
#[derive(Debug)]
pub(super) struct Sections {
    pub(super) structured: Option<TrialStructuredEligibility>,
    pub(super) criteria: Box<[TrialCriterion]>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Eligibility {
    structured: Option<Field<Structured>>,
    unstructured: Option<Field<Vec<Field<Criterion>>>>,
}
#[derive(Debug, Deserialize)]
struct Structured {
    min_age: Option<Field<Text>>,
    max_age: Option<Field<Text>>,
    min_age_number: Option<Field<FiniteNumber>>,
    max_age_number: Option<Field<FiniteNumber>>,
    min_age_unit: Option<Field<Text>>,
    max_age_unit: Option<Field<Text>>,
    min_age_in_years: Option<Field<FiniteNumber>>,
    max_age_in_years: Option<Field<FiniteNumber>>,
    sex: Option<Field<Box<str>>>,
    accepts_healthy_volunteers: Option<Field<bool>>,
}
impl Eligibility {
    pub(super) fn map(self, p: &mut Problems, refusals: &mut crate::Refusal) -> Sections {
        Sections {
            structured: p
                .field("eligibility.structured", self.structured)
                .map(|s| s.map(p)),
            criteria: p
                .records("eligibility.unstructured", self.unstructured, refusals)
                .into_vec()
                .into_iter()
                .map(|v| v.map(p))
                .collect(),
        }
    }
}
impl Structured {
    fn map(self, p: &mut Problems) -> TrialStructuredEligibility {
        let (sex, unlisted_sex) =
            crate::mapped::listed::<TrialSex>(p.field("eligibility.structured.sex", self.sex));
        let mut eligibility = TrialEligibility::default();
        eligibility.minimum_age = bound(p.field("eligibility.structured.min_age", self.min_age));
        eligibility.maximum_age = bound(p.field("eligibility.structured.max_age", self.max_age));
        eligibility.sex = sex;
        eligibility.unlisted_sex = unlisted_sex;
        eligibility.healthy_volunteers = p.field(
            "eligibility.structured.accepts_healthy_volunteers",
            self.accepts_healthy_volunteers,
        );
        let mut structured = TrialStructuredEligibility::new(eligibility);
        structured.minimum_age_number = age(p, "min", self.min_age_number, self.min_age_unit);
        structured.maximum_age_number = age(p, "max", self.max_age_number, self.max_age_unit);
        structured.minimum_age_in_years = years(p, "min", self.min_age_in_years);
        structured.maximum_age_in_years = years(p, "max", self.max_age_in_years);
        structured
    }
}
/// NCI states an age limit as text, sentinels such as 999 Years included; it stays as published.
fn bound(value: Option<Text>) -> Option<TrialAgeBound> {
    value.map(|raw| TrialAgeBound::Source {
        raw: raw.as_str().into(),
    })
}
fn age(
    p: &mut Problems,
    bound: &str,
    number: Option<Field<FiniteNumber>>,
    unit: Option<Field<Text>>,
) -> Option<WithUnit<FiniteNumber>> {
    let supplied = unit.is_some();
    let unit = p.field(&format!("eligibility.structured.{bound}_age_unit"), unit);
    let value = p.field(
        &format!("eligibility.structured.{bound}_age_number"),
        number,
    )?;
    if supplied && unit.is_none() {
        return None;
    }
    Some(WithUnit { value, unit })
}
fn years(
    p: &mut Problems,
    bound: &str,
    number: Option<Field<FiniteNumber>>,
) -> Option<WithUnit<FiniteNumber>> {
    let value = p.field(
        &format!("eligibility.structured.{bound}_age_in_years"),
        number,
    )?;
    let unit = match "Years".parse() {
        Ok(unit) => unit,
        Err(_) => {
            p.required::<Text>("eligibility.structured.age_in_years_unit", None);
            return None;
        }
    };
    Some(WithUnit {
        value,
        unit: Some(unit),
    })
}

#[derive(Debug, Deserialize)]
struct Criterion {
    description: Option<Field<Box<str>>>,
    inclusion_indicator: Option<Field<bool>>,
    display_order: Option<Field<u32>>,
}
impl Criterion {
    fn map(self, p: &mut Problems) -> TrialCriterion {
        {
            let mut record = TrialCriterion::default();
            record.description = p.field("eligibility.unstructured.description", self.description);
            record.inclusion = p.field(
                "eligibility.unstructured.inclusion_indicator",
                self.inclusion_indicator,
            );
            record.display_order =
                p.field("eligibility.unstructured.display_order", self.display_order);
            record
        }
    }
}
