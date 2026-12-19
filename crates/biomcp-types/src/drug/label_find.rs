//! Current-label phrase search options and excerpt values.
use super::{DrugSection, DrugSource};
use crate::QueryInvalid;
use biodata::{DrugId, Text};
use serde::{Deserialize, Serialize};

const MAX_LABELS: usize = 5;
const MAX_SECTIONS: usize = 5;

pub(super) fn requested(sections: &[DrugSection], finds: &[Text]) -> bool {
    sections == [DrugSection::Label] && !finds.is_empty()
}

pub(super) fn check(
    source: Option<DrugSource>,
    (limit, offset): (Option<u32>, Option<u32>),
    (finds, _, headings): (&[Text], bool, Option<&Text>),
) -> Result<(), QueryInvalid> {
    if !matches!(source, Some(DrugSource::OpenfdaLabel | DrugSource::Ema)) {
        return Err(QueryInvalid::new(&["section", "source", "find"]));
    }
    if limit.is_some() || offset.is_some() {
        let option = if limit.is_some() {
            "section_limit"
        } else {
            "section_offset"
        };
        return Err(
            QueryInvalid::new(&[option]).with_message(crate::ErrorMessage::DrugLabelFindPaging)
        );
    }
    if let Some(headings) = headings {
        let mut names = headings.as_str().split(',');
        if names.clone().count() > MAX_SECTIONS || names.any(|name| name.trim().is_empty()) {
            return Err(QueryInvalid::new(&["label_section"]));
        }
    }
    if finds.iter().any(|term| term.as_str().chars().count() > 150) {
        return Err(QueryInvalid::new(&["find"]));
    }
    Ok(())
}

pub(super) fn batch(
    input: &Text,
    finds: &[Text],
    sections: &[DrugSection],
) -> Result<Option<Box<[DrugId]>>, QueryInvalid> {
    if !requested(sections, finds) || !input.as_str().contains(',') {
        return Ok(None);
    }
    let ids = input
        .as_str()
        .split(',')
        .map(|id| id.trim().parse::<DrugId>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| QueryInvalid::new(&["input"]))?;
    if ids.len() > MAX_LABELS || ids.iter().any(|id| !DrugSource::OpenfdaLabel.accepts(id)) {
        return Err(QueryInvalid::new(&["input"]));
    }
    let mut seen = std::collections::BTreeSet::new();
    if !ids
        .iter()
        .all(|id| seen.insert(id.to_string().to_ascii_lowercase()))
    {
        return Err(QueryInvalid::new(&["input"]));
    }
    Ok(Some(ids.into()))
}

/// Bounded excerpts from one readable current-label section.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelMatches {
    /// Whether this readable section contains at least one of the requested phrases.
    pub matched: bool,
    /// Distinct occurrences of the requested phrases in the readable section.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_matches: Option<u64>,
    /// Matching paragraphs or table rows.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub excerpts: Box<[DrugLabelExcerpt]>,
    /// Some occurrences are outside the excerpts shown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
}

/// One paragraph or table row containing the requested literal text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugLabelExcerpt {
    /// Wording around the match, with visible ellipses where clipped.
    pub text: biodata::DrugLabelWording,
    /// Zero-based bounded text fragment offset to pass as `section_offset` when reading the
    /// surrounding section text.
    pub section_offset: u32,
    /// The column headings and caption of the table the row sits in, as the label gives them.
    #[serde(flatten)]
    pub table: biodata::DrugLabelTableContext,
}
