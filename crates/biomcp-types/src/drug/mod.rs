//! Source-selected drug contracts; adapters and command dispatch live elsewhere.
mod purple_book;
pub use purple_book::{DrugPurpleBookPage, PurpleBookLicense, PurpleBookPresentation};
mod purple_book_product;
pub use purple_book_product::{
    DrugPurpleBookProducts, PurpleBookDesignationCount, PurpleBookProduct, PurpleBookReference,
};
mod recall;
pub use recall::{
    DrugRecallCard, DrugRecallClassification, DrugRecallCountUnit, DrugRecallHeader, DrugRecallPage,
};
mod civic;
mod fda;
pub use civic::{
    DrugCivicClaim, DrugCivicPage, DrugCivicStreams, DrugOncokbLookup, DrugOncokbMissing,
};
pub use fda::{
    DrugFdaCandidate, DrugFdaDocument, DrugFdaIngredient, DrugFdaLatestSubmission,
    DrugFdaOriginalApproval, DrugFdaPage, DrugFdaProduct, DrugFdaProperty, DrugFdaSubmission,
    DrugFdaSupplementPurpose,
};
mod batch;
pub use batch::{DrugBatch, DrugBatchBody, DrugBatchItem};
mod query;
mod query_validation;
mod response;
mod search;
mod source;
pub use query::{DrugBatchGet, DrugGet};
mod section_name;
pub use section_name::DrugSection;
mod label_find;
pub use label_find::{DrugLabelExcerpt, DrugLabelMatches};
mod header;
mod header_source;
pub use header::{DrugHeader, LabelNameStatus};
pub use response::{
    DrugApprovals, DrugCard, DrugCivic, DrugInteractions, DrugLabel, DrugLabelFragment,
    DrugLabelText, DrugLevelCount, DrugNameResolution, DrugPage, DrugRecords, DrugRegulatory,
    DrugRegulatoryContext, DrugTargets, DrugXrefs,
};
pub use search::{DrugFdaSort, DrugSearch, LabelApplicationType, LabelApplicationTypeStatus};
mod sections;
pub use sections::{
    DrugApprovalsPart, DrugCivicPart, DrugInteractionsPart, DrugLabelHistoryPart, DrugLabelPart,
    DrugRegulatoryPart, DrugSectionBody, DrugSectionPart, DrugSectionReply, DrugSections,
    DrugTargetsPart, DrugXrefsPart, EmaRegulatoryFlags,
};

pub use source::DrugSource;

mod name_selector;
pub use name_selector::DrugNameSelector;
mod search_name;
pub use search_name::SearchName;
mod resolved_search;
pub use resolved_search::ResolvedSearch;

mod markets;
pub use markets::{DrugMarket, DrugMarketState, DrugMarkets, DrugMarketsGet};

mod history;
pub use history::{
    DrugLabelHistory, LabelHistorySection, LabelHistorySource, LabelVersion, LabelVersionMatch,
    LabelVersionState, LabelVersionSummary,
};
mod crl;
pub use crl::{
    DrugCrlCard, DrugCrlHeader, DrugCrlMatch, DrugCrlPage, DrugCrlText, parse_crl_application,
};
mod dsc;
mod safety_signal;
mod withdrawal;
pub use dsc::{
    DrugSafetyCommunication, DrugSafetyCommunicationCard, DrugSafetyCommunicationPage,
    DrugSafetyMatch,
};
pub use safety_signal::{DrugSafetySignal, DrugSafetySignalPage};
pub use withdrawal::{DrugWithdrawal, DrugWithdrawalPage};
mod eml;
pub use eml::{
    DrugEssentialMedicineDecision, DrugEssentialMedicineListing, DrugEssentialMedicines,
};
mod who;
pub use who::{DrugWhoCard, DrugWhoGet, DrugWhoPage, DrugWhoRow, WhoDateStatus};
#[cfg(feature = "schema")]
mod command;
#[cfg(feature = "schema")]
pub use command::DrugGetCommand;

mod name_match;
pub use name_match::{DrugNameMatch, biologic_suffix_base};

mod label_headings;
pub use label_headings::OPENFDA_LABEL_HEADINGS;

/// Section names the printed label uses where openFDA files the section under another field,
/// as (printed name, openFDA field).
const PRINTED_LABEL_HEADINGS: [(&str, &str); 1] =
    [("warnings_and_precautions", "warnings_and_cautions")];

/// The openFDA label field a section name reads: the field of that name, the field the
/// printed label's name for the section is filed under, or the one field whose name begins
/// with these words, as `indications` begins `indications_and_usage`.
pub fn openfda_label_field(name: &str) -> Option<&'static str> {
    numbered_label_field(name).or_else(|| {
        OPENFDA_LABEL_HEADINGS
            .iter()
            .find(|heading| **heading == name)
            .or_else(|| {
                PRINTED_LABEL_HEADINGS
                    .iter()
                    .find(|(printed, _)| *printed == name)
                    .map(|(_, field)| field)
            })
            .copied()
            .or_else(|| field_beginning(name))
    })
}

/// The one field these whole words begin, leaving out the tables openFDA files beside a section.
fn field_beginning(words: &str) -> Option<&'static str> {
    let prefix = format!("{words}_");
    let mut matches = OPENFDA_LABEL_HEADINGS
        .iter()
        .filter(|heading| heading.starts_with(&prefix) && !heading.ends_with("_table"));
    let first = matches.next()?;
    matches.next().is_none().then_some(*first)
}

/// Primary openFDA fields for the standard prescribing-information headings (21 CFR 201.56(d)(1)).
const NUMBERED_LABEL_HEADINGS: [&str; 17] = [
    "indications_and_usage",
    "dosage_and_administration",
    "dosage_forms_and_strengths",
    "contraindications",
    "warnings_and_cautions",
    "adverse_reactions",
    "drug_interactions",
    "use_in_specific_populations",
    "drug_abuse_and_dependence",
    "overdosage",
    "description",
    "clinical_pharmacology",
    "nonclinical_toxicology",
    "clinical_studies",
    "references",
    "how_supplied",
    "information_for_patients",
];

fn numbered_label_field(name: &str) -> Option<&'static str> {
    let index = name.parse::<usize>().ok()?.checked_sub(1)?;
    NUMBERED_LABEL_HEADINGS.get(index).copied()
}

/// Resolve printed section numbers before splitting a request into individual label reads.
fn normalize_label_numbers(
    sections: &mut biodata::Text,
    allow_subsections: bool,
) -> Result<(), crate::QueryInvalid> {
    use std::borrow::Cow;
    let selectors = sections.as_str().split(',').map(str::trim);
    let numbered = |selector: &str| {
        selector
            .trim_start_matches(['+', '-'])
            .starts_with(|c: char| c.is_ascii_digit())
    };
    if !selectors.clone().any(numbered) {
        return Ok(());
    }
    let invalid = || crate::QueryInvalid::new(&["label_section"]);
    let headings = selectors
        .map(|selector| {
            if !numbered(selector) {
                return Ok(Cow::Borrowed(selector));
            }
            let (major, subsection) = selector
                .split_once('.')
                .map_or((selector, None), |(major, tail)| (major, Some(tail)));
            let heading = numbered_label_field(major).ok_or_else(invalid)?;
            match subsection {
                None => Ok(Cow::Borrowed(heading)),
                Some(tail)
                    if allow_subsections
                        && tail.split('.').all(|part| {
                            !part.is_empty()
                                && part.len() <= 2
                                && part.bytes().all(|byte| byte.is_ascii_digit())
                        }) =>
                {
                    Ok(Cow::Owned(format!("{heading}:{selector}")))
                }
                Some(_) => Err(invalid()),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    *sections = biodata::Text::new(&headings.join(",")).map_err(|_| invalid())?;
    Ok(())
}

/// Default submission page size for a native Drugs@FDA application.
pub const DEFAULT_DRUG_APPROVALS_LIMIT: u32 = 10;

fn decision_date_key(date: biodata::PartialDate, upper: bool) -> (u16, u8, u8) {
    let (month, day) = if upper { (12, 31) } else { (1, 1) };
    (
        date.year(),
        date.month().unwrap_or(month),
        date.day().unwrap_or(day),
    )
}

/// Whether a Drugs@FDA status date falls in the inclusive decision window.
/// A partial bound covers the whole named year or month. Undated rows only fit an open window.
pub fn in_decision_window(
    date: Option<biodata::PartialDate>,
    (from, to): (Option<biodata::PartialDate>, Option<biodata::PartialDate>),
) -> bool {
    if from.is_none() && to.is_none() {
        return true;
    }
    let Some(date) = date.map(|date| decision_date_key(date, false)) else {
        return false;
    };
    from.is_none_or(|from| decision_date_key(from, false) <= date)
        && to.is_none_or(|to| date <= decision_date_key(to, true))
}

mod indication;
pub use indication::{DrugIndicationRow, DrugIndications, DrugIndicationsPart};
