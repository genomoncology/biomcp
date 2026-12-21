//! The eEML's schema.org JSON-LD recommendation page.
use crate::{mapped::Problems, native_text::NativeText, raw::Field};
use biodata::Text;
#[cfg(feature = "fetch")]
use biomcp_fetch::{BadReply, Reply};
use biomcp_types::{DrugEssentialMedicineDecision, DrugEssentialMedicineListing};
use serde::Deserialize;

/// One eEML recommendation page: a medicine's listing for one indication.
#[derive(Deserialize)]
pub(crate) struct Recommendation {
    #[serde(rename = "@id")]
    pub(super) id: String,
    #[serde(rename = "guidelineSubject")]
    subject: Option<Field<Subject>>,
    #[serde(rename = "evidenceOrigin")]
    evidence: Option<Field<Vec<Option<Field<NativeText>>>>>,
    section: Option<Field<SectionName>>,
    #[serde(rename = "drugUnit")]
    units: Option<Field<Vec<Field<NativeText>>>>,
    list: Option<Field<String>>,
    #[serde(rename = "includedInEmlc")]
    children: Option<Field<bool>>,
    #[serde(rename = "statusForIndication")]
    status: Option<Field<NativeText>>,
    history: Option<Field<Vec<Field<Decision>>>>,
    #[serde(rename = "therapeuticEquivalents")]
    equivalents: Option<Field<Vec<Field<Equivalent>>>>,
}
/// The WHO eEML's address, which its pages name their records under.
pub(crate) const BASE: &str = "https://list.essentialmeds.org";
impl Recommendation {
    /// Every recommendation page states its status, which decides whether it is a listing.
    pub(super) fn states_status(&self) -> bool {
        self.status.as_ref().and_then(Field::as_ref).is_some()
    }
}
#[cfg(feature = "fetch")]
impl Reply for Recommendation {
    fn check(&self) -> Result<(), BadReply> {
        if self.states_status() {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}
#[derive(Deserialize)]
struct Subject {
    code: Option<Field<Vec<Field<Code>>>>,
    drug: Option<Field<Vec<Field<Named>>>>,
    indication: Option<Field<Indication>>,
}
#[derive(Deserialize)]
struct Code {
    #[serde(rename = "codeValue")]
    value: Option<Field<NativeText>>,
    #[serde(rename = "codingSystem")]
    system: Option<Field<String>>,
}
#[derive(Deserialize)]
struct Named {
    name: Option<Field<NativeText>>,
}
#[derive(Deserialize)]
struct Indication {
    name: Option<Field<NativeText>>,
    code: Option<Field<Code>>,
}
#[derive(Deserialize)]
struct SectionName {
    name: Option<Field<NativeText>>,
}
#[derive(Deserialize)]
struct Decision {
    #[serde(rename = "@type")]
    kind: Option<Field<NativeText>>,
    #[serde(rename = "guidelineDate")]
    date: Option<Field<String>>,
    list: Option<Field<String>>,
}
#[derive(Deserialize)]
struct Equivalent {
    drug: Option<Field<Named>>,
}
/// The eEML's list names, read plainly.
fn list_word(value: Option<Field<String>>, cx: &mut Problems) -> Option<Text> {
    let value = cx.field("list", value)?;
    let word = match value.as_str() {
        "CoreList" => "core",
        "ComplementaryList" => "complementary",
        other => other,
    };
    cx.text("list", Some(word))
}
fn date(
    field: &str,
    value: Option<Field<String>>,
    cx: &mut Problems,
) -> Option<biodata::PublisherDate> {
    let value = cx.field(field, value)?;
    Some(biodata::PublisherDate::from_text(value.as_str()))
}
fn atc(code: Code, cx: &mut Problems) -> Option<Text> {
    let system = cx.field("guidelineSubject.code", code.system);
    if system.as_deref() != Some("ATC") {
        return None;
    }
    cx.source_field("guidelineSubject.code", code.value)
}
/// Each distinct Committee decision, in the eEML's order. The eEML repeats a decision once per
/// formulation it covers; each is kept once.
fn decisions(
    history: Option<Field<Vec<Field<Decision>>>>,
    cx: &mut Problems,
) -> Box<[DrugEssentialMedicineDecision]> {
    let mut decisions: Vec<DrugEssentialMedicineDecision> = Vec::new();
    for decision in cx.fields("history", history) {
        let Some(kind) = cx.required_source_field("history.@type", decision.kind) else {
            continue;
        };
        let decision = {
            let mut record = DrugEssentialMedicineDecision::new(kind);
            record.date = date("history.guidelineDate", decision.date, cx);
            record.list = list_word(decision.list, cx);
            record
        };
        if !decisions.contains(&decision) {
            decisions.push(decision);
        }
    }
    decisions.into()
}
/// The Committee's recommendation, the first of the eEML's evidence texts.
fn committee(
    evidence: Option<Field<Vec<Option<Field<NativeText>>>>>,
    cx: &mut Problems,
) -> Option<Text> {
    cx.field("evidenceOrigin", evidence)
        .and_then(|parts| parts.into_iter().next().flatten())
        .and_then(|text| cx.source_field("evidenceOrigin", Some(text)))
}
/// The eEML status of a listing on the Model List; the medicine page also links applications
/// the Committee rejected, which are not listings.
const ADDED: &str = "AddedToEml";
impl Recommendation {
    /// One listing, or `None` when the recommendation is not on the Model List (its status is not
    /// `AddedToEml`, such as a rejected application). `alternative` says the medicine asked for
    /// is only the listing's therapeutic alternative.
    pub(crate) fn map(
        self,
        id: u32,
        url: &str,
        alternative: bool,
        cx: &mut Problems,
    ) -> Option<DrugEssentialMedicineListing> {
        let subject = cx.field("guidelineSubject", self.subject);
        let (codes, drugs, indication) = match subject {
            Some(s) => (s.code, s.drug, s.indication),
            None => (None, None, None),
        };
        let listed: Vec<Text> = cx
            .fields("guidelineSubject.drug", drugs)
            .into_vec()
            .into_iter()
            .filter_map(|drug| cx.source_field("guidelineSubject.drug", drug.name))
            .collect();
        let alternative_to = listed.first().filter(|_| alternative).cloned();
        let indication = cx.field("guidelineSubject.indication", indication);
        let (indication, code) = match indication {
            Some(i) => (i.name, i.code),
            None => (None, None),
        };
        let icd11 = cx
            .field("guidelineSubject.indication.code", code)
            .and_then(|code| cx.source_field("guidelineSubject.indication.code", code.value));
        let decisions = decisions(self.history, cx);
        let added = decisions
            .iter()
            .filter(|d| d.decision.as_str() == "DecisionToAdd")
            .filter_map(|d| d.date.as_ref()?.date())
            .min_by_key(|d| (d.year(), d.month(), d.day()));
        let status = cx.source_field("statusForIndication", self.status);
        if status.as_ref().map(Text::as_str) != Some(ADDED) {
            return None;
        }
        let committee = committee(self.evidence, cx);
        Some({
            let mut record = DrugEssentialMedicineListing::new(
                crate::mapped::record(id)?,
                cx.text("url", Some(url))?,
            );
            record.alternative_to = alternative_to;
            record.list = list_word(self.list, cx);
            record.section = cx
                .field("section", self.section)
                .and_then(|s| cx.source_field("section.name", s.name));
            record.indication = cx.source_field("guidelineSubject.indication.name", indication);
            record.icd11 = icd11;
            record.status = status;
            record.added = added.map(Into::into);
            record.decisions = decisions;
            record.children = cx.field("includedInEmlc", self.children);
            record.alternatives = cx
                .fields("therapeuticEquivalents", self.equivalents)
                .into_vec()
                .into_iter()
                .filter_map(|e| {
                    let drug = cx.field("therapeuticEquivalents.drug", e.drug)?;
                    cx.source_field("therapeuticEquivalents.drug", drug.name)
                })
                .collect();
            record.atc = cx
                .fields("guidelineSubject.code", codes)
                .into_vec()
                .into_iter()
                .filter_map(|code| atc(code, cx))
                .collect();
            record.formulations = cx
                .fields("drugUnit", self.units)
                .into_vec()
                .into_iter()
                .map(Into::into)
                .collect();
            record.committee = committee;
            record
        })
    }
}
