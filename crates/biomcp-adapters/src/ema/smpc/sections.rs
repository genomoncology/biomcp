//! EMA SmPC section selectors and parsed section containers.
use super::qrd::QRD_SECTIONS;
use biodata::{DrugLabelHeading, Text};

/// What kind of EMA document a `--label-section` selector names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selector<'a> {
    /// Initial summary of opinion (positive or refusal when only one is published).
    Opinion,
    /// Specifically a refusal summary.
    Refusal,
    /// A numbered or named SmPC section (such as `4.4` or `therapeutic_indications`).
    Smpc(&'a str),
}

/// Classify a `--label-section` value for EMA.
pub fn parse_selector(asked: &str) -> Selector<'_> {
    match normalize_words(asked).as_str() {
        "opinion" | "summary of opinion" | "opinion summary" => Selector::Opinion,
        "refusal" | "refusal summary" => Selector::Refusal,
        _ => Selector::Smpc(asked.trim()),
    }
}

/// One parsed SmPC section across all pharmaceutical forms in Annex I.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedSection {
    /// QRD section number (e.g. `4.4`).
    pub number: &'static str,
    /// Standard QRD heading printed in replies (e.g. `4.4 Special warnings and precautions for use`).
    pub heading: DrugLabelHeading,
    /// One text part per SmPC in Annex I that contains this section.
    pub parts: Vec<String>,
    /// Whether this heading is a top-level parent container (`4`, `5`, or `6`).
    pub parent: bool,
}

/// Parsed Annex I SmPC sections of one EMA Product Information PDF.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedProductInfo {
    /// Sections found in Annex I, in QRD order.
    pub sections: Vec<ParsedSection>,
}

impl ParsedProductInfo {
    /// Headings of every parsed section, in QRD order.
    pub fn headings(&self) -> Vec<Text> {
        self.sections
            .iter()
            .map(|s| s.heading.heading.clone())
            .collect()
    }

    /// Sections to search on an all-section `--find`: leaf sections, plus any parent container
    /// (`4`, `5`, `6`) whose subsections were not parsed separately.
    pub fn searchable_sections(&self) -> Vec<&ParsedSection> {
        self.sections
            .iter()
            .filter(|section| {
                !section.parent || {
                    let prefix = format!("{}.", section.number);
                    !self
                        .sections
                        .iter()
                        .any(|child| child.number.starts_with(&prefix))
                }
            })
            .collect()
    }

    /// Look up one section by EMA number (such as `4.4`), full heading, or section name.
    pub fn get(&self, asked: &str) -> Option<&ParsedSection> {
        let number = section_number(asked)?;
        self.sections.iter().find(|s| s.number == number)
    }
}

/// Whether EMA labels use this section name or number, whichever sections one label has.
pub fn known_section(asked: &str) -> bool {
    match parse_selector(asked) {
        Selector::Opinion | Selector::Refusal => true,
        Selector::Smpc(name) => section_number(name).is_some(),
    }
}

/// The standard section a number, full heading or name reads, or the one section whose
/// heading or name begins with these words.
fn section_number(asked: &str) -> Option<&'static str> {
    let trimmed = asked.trim();
    let number = trimmed.trim_end_matches('.');
    if let Some(found) = QRD_SECTIONS.iter().find(|q| q.number == number) {
        return Some(found.number);
    }
    let target = normalize_words(trimmed);
    if target.is_empty() {
        return None;
    }
    let named = |matches: &dyn Fn(&str) -> bool| {
        let mut found = QRD_SECTIONS.iter().filter(|q| {
            std::iter::once(q.heading().heading.as_str())
                .chain([q.title])
                .chain(q.aliases.iter().copied())
                .any(|name| matches(&normalize_words(name)))
        });
        let first = found.next()?;
        found.next().is_none().then_some(first.number)
    };
    let prefix = format!("{target} ");
    named(&|name| name == target).or_else(|| named(&|name| name.starts_with(&prefix)))
}

fn normalize_words(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
