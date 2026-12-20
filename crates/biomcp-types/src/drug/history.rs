//! When text first appears in a named section of a drug's US label, read from the label PDFs
//! Drugs@FDA archives for each approved supplement (1066).
use super::{DrugGet, DrugHeader};
use crate::ResponseBody;
use biodata::{DrugLabelVersion, Text};
use serde::{Deserialize, Serialize};

biodata::canonical_enum! {
    /// A prescribing-information section, named as openFDA names its label fields.
    LabelHistorySection, SourceUnknown {
        /// The boxed warning.
        BoxedWarning => "boxed_warning",
        /// Section 1, Indications and Usage.
        IndicationsAndUsage => "indications_and_usage",
        /// Section 3, Dosage Forms and Strengths.
        DosageFormsAndStrengths => "dosage_forms_and_strengths",
        /// Section 4, Contraindications.
        Contraindications => "contraindications",
        /// Section 5, Warnings and Precautions; WARNINGS and PRECAUTIONS in older labels.
        WarningsAndCautions => "warnings_and_cautions",
        /// Section 6, Adverse Reactions, including any postmarketing subsection.
        AdverseReactions => "adverse_reactions",
        /// Section 7, Drug Interactions.
        DrugInteractions => "drug_interactions",
        /// Section 8, Use in Specific Populations.
        UseInSpecificPopulations => "use_in_specific_populations",
    }
}

biodata::wire_enum! {
    /// What reading one label version found.
    LabelVersionState {
        /// The section holds a searched text.
        Match => "match",
        /// The section was read and holds none of the searched texts.
        NoMatch => "no-match",
        /// The label's contents list was read and has no such section.
        SectionAbsent => "section-absent",
        /// The document names itself as another kind, such as Instructions for Use, and has no
        /// prescribing information; it is not a label version and is passed over.
        NotPrescribingInformation => "not-prescribing-information",
        /// Unread: the section's bounds could not be found from the label's contents list or its
        /// headings.
        SectionNotBounded => "section-not-bounded",
        /// Unread: a label in the format used before 2006 with no heading for the section.
        OlderFormat => "older-format",
        /// Unread: the PDF has no embedded text besides FDA's stamp, such as a scan.
        NoText => "no-text",
        /// Unread: over BioMCP's PDF bounds.
        TooLarge => "too-large",
        /// Unread: the PDF's text reads as gibberish.
        Garbled => "garbled",
        /// Unread: a part of a page could not be read and the rest holds no searched text.
        Partial => "partial",
        /// Unread: the PDF is damaged.
        Damaged => "damaged",
        /// Unread: the PDF requires a password or uses a feature BioMCP cannot read.
        Unsupported => "unsupported",
        /// Unread: reading went over BioMCP's memory or time limit.
        Refused => "refused",
        /// Unread: FDA refused the download or it failed.
        NotFetched => "not-fetched",
        /// Unread: the section holds private-use characters, which stand for symbols, digits or
        /// letters the PDF's fonts do not name, and holds no searched text, so a miss proves nothing.
        PrivateUse => "private-use"
    }
}

impl LabelVersionState {
    /// Whether the version was read well enough to say whether it holds the text.
    pub fn read(self) -> bool {
        matches!(
            self,
            Self::Match | Self::NoMatch | Self::SectionAbsent | Self::NotPrescribingInformation
        )
    }
}

biodata::wire_enum! {
    /// Publisher record supplying one listed label version.
    LabelHistorySource {
        /// A label document listed on a Drugs@FDA application submission.
        Drugsfda => "drugsfda",
        /// A Structured Product Label version listed in DailyMed history.
        Dailymed => "dailymed"
    }
}

/// One listed label version from Drugs@FDA or DailyMed, without opening the label PDF.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LabelVersionSummary {
    /// Record source: `drugsfda` or `dailymed`.
    pub source: LabelHistorySource,
    /// Approval status date (Drugs@FDA) or publication date (DailyMed), when stated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<biodata::PublisherDate>,
    /// Supplement (such as `SUPPL 25`, `ORIG 1`) or SPL version (such as `SPL v25`).
    pub version: Text,
    /// What FDA or DailyMed says changed, when stated (such as Drugs@FDA's submission class description).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Text>,
    /// Label document identifier: Drugs@FDA application document ID or DailyMed SPL set ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Text>,
    /// Web address of the label document or DailyMed record, when published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Option<Text>,
}

/// Whether a get's label-history options fit together: alone or beside Drugs@FDA approvals,
/// from Drugs@FDA, with optional `--find` and optional supported `--label-section`;
/// `--every-version` only with it.
fn valid(
    sections: &[super::DrugSection],
    drugsfda: bool,
    (find, every, section): (&[Text], bool, Option<&Text>),
) -> bool {
    if !sections.contains(&super::DrugSection::LabelHistory) {
        return find.is_empty() && !every;
    }
    let allowed = sections.iter().all(|s| {
        matches!(
            s,
            super::DrugSection::LabelHistory | super::DrugSection::Approvals
        )
    });
    allowed && drugsfda && (section.is_none() || self::sections(section).is_some())
}

/// Validate the selectors and allow offsets on ordered pages.
pub(super) fn checked(
    sections: &[super::DrugSection],
    drugsfda: bool,
    (limit, offset): (Option<u32>, Option<u32>),
    options: (&[Text], bool, Option<&Text>),
) -> Result<(), crate::QueryInvalid> {
    let history_group = sections.contains(&super::DrugSection::LabelHistory)
        && sections.iter().all(|s| {
            matches!(
                s,
                super::DrugSection::LabelHistory | super::DrugSection::Approvals
            )
        });
    // A label-history search requires --every-version (or --limit) with --offset;
    // any unsupported --label-section names the supported sections.
    if history_group {
        use crate::ErrorMessage::{
            LabelHistoryOffset, LabelHistoryOffsetSection, LabelHistorySectionUnknown,
        };
        let searching = !options.0.is_empty();
        let offset = searching && offset.is_some() && !options.1 && limit.is_none();
        let unknown = options.2.is_some() && self::sections(options.2).is_none();
        let refused: Option<(&[&str], _)> = match (offset, unknown) {
            (true, true) => Some((
                &["section_offset", "every_version", "label_section"],
                LabelHistoryOffsetSection,
            )),
            (true, false) => Some((&["section_offset", "every_version"], LabelHistoryOffset)),
            (false, true) => Some((&["label_section"], LabelHistorySectionUnknown)),
            (false, false) => None,
        };
        if let Some((names, message)) = refused {
            return Err(crate::QueryInvalid::new(names).with_message(message));
        }
    }
    if !valid(sections, drugsfda, options) {
        return Err(crate::QueryInvalid::new(&[
            "section",
            "find",
            "label_section",
        ]));
    }
    // `--label-section` names an openFDA label field, or the section a label history reads.
    let named = sections.contains(&super::DrugSection::Label)
        || sections.contains(&super::DrugSection::LabelHistory);
    if options.2.is_some() && !named {
        return Err(crate::QueryInvalid::new(&["label_section", "section"]));
    }
    Ok(())
}

/// The label-history sections a `--label-section` value names, deduplicated in caller order.
pub(super) fn sections(value: Option<&Text>) -> Option<Vec<LabelHistorySection>> {
    let value = value?;
    let mut out = Vec::new();
    for raw in value.as_str().split(',') {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let parsed: LabelHistorySection = super::openfda_label_field(trimmed)?.parse().ok()?;
        if !out.contains(&parsed) {
            out.push(parsed);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Label versions listed for an application, or the version in which searched text first appears.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelHistory {
    /// The Drugs@FDA application.
    pub identity: DrugHeader,
    /// The section searched, or requested when listing versions; omitted when listing all versions
    /// or searching every supported section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "LabelHistorySection"))]
    pub section: Option<LabelHistorySection>,
    /// What the versions read establish about when the text appeared, or a summary of listed versions.
    pub answer: Text,
    /// How versions were chosen, and the assumption the answer rests on when it rests on one.
    pub method: Text,
    /// Label versions listed for the application: one per distinct label PDF when searching, or
    /// total Drugs@FDA and DailyMed versions when listing.
    pub versions: u32,
    /// The earliest confirmed match read, if the reply can establish one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<LabelVersionMatch>,
    /// The latest version before `first` whose section was read and holds no searched text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<LabelVersion>,
    /// True when any version older than `first` was unreadable or unopened.
    /// The first appearance could be earlier than `first`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_or_before: bool,
    /// Versions this call never opened. An unopened version leaves the answer open if it
    /// precedes the earliest match or if no match was found.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub not_opened: u32,
    /// True when the call stopped at its read bound or time limit before the search finished;
    /// the reply's next step continues with `--every-version` and `--section-offset`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stopped: bool,
    /// Every version opened, oldest first, with what reading it found; omitted when no label PDFs
    /// were opened.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub read: Box<[LabelVersion]>,
    /// Label versions listed newest first without opening label PDFs, when `--find` is omitted.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub history: Box<[LabelVersionSummary]>,
    /// Sections searched or requested when multiple sections are selected, or all supported
    /// sections when `--find` is given without `--label-section`.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[LabelHistorySection]>,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// One label version: the supplement whose approval it came with, and what reading it found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LabelVersion {
    /// The supplement's Drugs@FDA submission status date, type and number, and its label PDF
    /// (given on `first`, on `before` and on unread versions in `read`) and FDA letter (given on
    /// `first`, when Drugs@FDA lists one).
    #[serde(flatten)]
    pub record: DrugLabelVersion,
    /// What reading this version found.
    pub state: LabelVersionState,
    /// Sections that could not be read in this version when other searched sections were read.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unread_sections: Box<[LabelHistorySection]>,
}

impl std::ops::Deref for LabelVersion {
    type Target = DrugLabelVersion;
    fn deref(&self) -> &DrugLabelVersion {
        &self.record
    }
}

/// The first matching version and the sentences that hold the searched text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LabelVersionMatch {
    /// The version.
    #[serde(flatten)]
    pub version: LabelVersion,
    /// The section in which the match was found when searching more than one section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<LabelHistorySection>,
    /// The subsection heading above the first match, as the label's contents name it, such as
    /// `6.2 Postmarketing Experience`.
    #[serde(flatten)]
    pub heading: biodata::DrugLabelPassage,
    /// At most two distinct sentences holding a searched text, each at most 300 characters,
    /// as the PDF's text gives them.
    pub sentences: Box<[Text]>,
    /// True when the section's text holds private-use characters, which stand for symbols,
    /// digits or letters the PDF's fonts do not name; a searched text with them may be missed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private_use: bool,
}

impl DrugLabelHistory {
    /// Maximum number of archived label PDFs one label-history call opens.
    pub const MAX_READS: usize = 10;
}

impl ResponseBody for DrugLabelHistory {
    const SCHEMA: &'static str = "biomcp.drug-label-history/2";
    type Query = DrugGet;
}
