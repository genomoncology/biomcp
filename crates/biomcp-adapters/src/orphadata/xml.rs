//! Shared Orphadata XML wire shapes for legacy `<JDBOR>` and v1.15+ `<NJDBOR>` files.
use biomcp_decode::BadReply;
use serde::Deserialize;

/// Every admitted file states this licence in its own `Availability` element.
pub(super) const LICENCE: &str = "CC-BY-4.0";

/// Minimum disorder count in an Orphadata XML above which zero extracted mappings or associations
/// indicates schema drift rather than an intentionally minimal synthetic test fixture.
pub(super) const MIN_DISORDERS_REQUIRING_ASSOCIATIONS: usize = 10;

/// Reject a list element that declares a positive `@count` yet decoded zero child items.
pub(super) fn check_list_count<T>(
    count: Option<&str>,
    items: Option<&[T]>,
) -> Result<(), BadReply> {
    let declared = match count.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value.parse::<u64>().map_err(|_| BadReply)?,
        None => 0,
    };
    if declared > 0 && items.is_none_or(<[T]>::is_empty) {
        return Err(BadReply);
    }
    Ok(())
}

#[derive(Deserialize)]
pub(super) struct ExternalReferenceSource {
    #[serde(rename = "Source")]
    pub(super) source: Option<Label>,
}

#[derive(Deserialize)]
pub(super) struct Availability {
    #[serde(rename = "Licence")]
    licence: Licence,
}
impl Availability {
    pub(super) fn check(&self) -> Result<(), BadReply> {
        if self.licence.short.trim() == LICENCE {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}
#[derive(Deserialize)]
struct Licence {
    #[serde(rename = "ShortIdentifier")]
    short: String,
}
#[derive(Deserialize)]
pub(super) struct Label {
    #[serde(rename = "$text")]
    text: Option<String>,
}
#[derive(Deserialize)]
pub(super) struct Term {
    #[serde(rename = "Name")]
    name: Option<Label>,
}

pub(super) fn label(value: Option<Label>) -> Option<String> {
    value
        .and_then(|v| v.text)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}
pub(super) fn term(value: Option<Term>) -> Option<String> {
    label(value.and_then(|v| v.name))
}

#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Jdbor {
    #[serde(rename = "@date")]
    pub(super) date: String,
    #[serde(rename = "@version")]
    pub(super) version: Option<String>,
    #[serde(rename = "Availability")]
    pub(super) availability: Availability,
    #[serde(rename = "DisorderList")]
    pub(super) disorders: DisorderList,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct DisorderList {
    #[serde(rename = "Disorder")]
    pub(super) items: Option<Vec<Disorder>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Disorder {
    #[serde(rename = "OrphaCode")]
    pub(super) code: Label,
    #[serde(rename = "Name")]
    pub(super) name: Option<Label>,
    #[serde(rename = "DisorderType")]
    pub(super) disorder_type: Option<Term>,
    #[serde(rename = "PrevalenceList")]
    pub(super) prevalence: Option<PrevalenceList>,
    #[serde(rename = "DisorderPrevalenceAssociationList")]
    pub(super) njdbor_prevalence: Option<NjdborPrevalenceList>,
    #[serde(rename = "AverageAgeOfOnsetList")]
    pub(super) onset: Option<OnsetList>,
    #[serde(rename = "DisorderAverageAgeOfOnsetAssociationList")]
    pub(super) njdbor_onset: Option<NjdborOnsetList>,
    #[serde(rename = "TypeOfInheritanceList")]
    pub(super) inheritance: Option<InheritanceList>,
    #[serde(rename = "DisorderTypeOfInheritanceAssociationList")]
    pub(super) njdbor_inheritance: Option<NjdborInheritanceList>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct PrevalenceList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "Prevalence")]
    pub(super) items: Option<Vec<Prevalence>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct NjdborPrevalenceList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "DisorderPrevalenceAssociation")]
    pub(super) items: Option<Vec<PrevalenceAssociation>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct PrevalenceAssociation {
    #[serde(rename = "Prevalence")]
    pub(super) prevalence: Option<Prevalence>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct OnsetList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "AverageAgeOfOnset")]
    pub(super) items: Option<Vec<Term>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct NjdborOnsetList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "DisorderAverageAgeOfOnsetAssociation")]
    pub(super) items: Option<Vec<OnsetAssociation>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct OnsetAssociation {
    #[serde(rename = "AverageAgeOfOnset")]
    pub(super) onset: Option<Term>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct InheritanceList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "TypeOfInheritance")]
    pub(super) items: Option<Vec<Term>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct NjdborInheritanceList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "DisorderTypeOfInheritanceAssociation")]
    pub(super) items: Option<Vec<InheritanceAssociation>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct InheritanceAssociation {
    #[serde(rename = "TypeOfInheritance")]
    pub(super) inheritance: Option<Term>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct PrevalenceReferenceList {
    #[serde(rename = "@count")]
    pub(super) count: Option<String>,
    #[serde(rename = "PrevalenceExternalReferenceSourceAssociation")]
    pub(super) items: Option<Vec<PrevalenceReference>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct PrevalenceReference {
    #[serde(rename = "Reference")]
    pub(super) reference: Option<Label>,
    #[serde(rename = "ExternalReferenceSource")]
    pub(super) source: Option<ExternalReferenceSource>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Prevalence {
    #[serde(rename = "@id")]
    pub(super) id: Option<String>,
    #[serde(rename = "Source")]
    pub(super) source: Option<Label>,
    #[serde(rename = "PrevalenceExternalReferenceSourceAssociationList")]
    pub(super) njdbor_references: Option<PrevalenceReferenceList>,
    #[serde(rename = "PrevalenceType")]
    pub(super) kind: Option<Term>,
    #[serde(rename = "PrevalenceQualification")]
    pub(super) qualification: Option<Term>,
    #[serde(rename = "PrevalenceClass")]
    pub(super) class: Option<Term>,
    #[serde(rename = "ValMoy")]
    pub(super) value: Option<Label>,
    #[serde(rename = "AverageValue")]
    pub(super) average_value: Option<Label>,
    #[serde(rename = "CaseNumber")]
    pub(super) case_number: Option<Label>,
    #[serde(rename = "FamilyNumber")]
    pub(super) family_number: Option<Label>,
    #[serde(rename = "PrevalenceGeographic")]
    pub(super) geography: Option<Term>,
    #[serde(rename = "Country")]
    pub(super) country: Option<Term>,
    #[serde(rename = "PrevalenceContinent")]
    pub(super) continent: Option<Term>,
    #[serde(rename = "PrevalenceValidationStatus")]
    pub(super) validation: Option<Term>,
    #[serde(rename = "ExpertValidation")]
    pub(super) expert_validation: Option<Label>,
}
