//! Whole names in an FDA companion cell: a biomarker, or a test or drug name (1084).
fn inside(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

/// For each place the cell names the asked text whole, ignoring case and surrounding spaces,
/// whether the word "Not" directly precedes it. PIK3CA matches "PIK3CA, AKT1, and PTEN" and
/// "PIK3CA  " but not PIK3CA2 (1056); MSI-High in "(Not MSI-High)" is negated (1065).
fn whole(cell: &str, asked: &str) -> Vec<bool> {
    let (cell, asked) = (cell.to_uppercase(), asked.trim().to_uppercase());
    if asked.is_empty() {
        return Vec::new();
    }
    cell.match_indices(asked.as_str())
        .filter(|(at, _)| {
            !cell[..*at].chars().next_back().is_some_and(inside)
                && !cell[at + asked.len()..].chars().next().is_some_and(inside)
        })
        .map(|(at, _)| {
            let before = cell[..at].trim_end();
            before.len() < at
                && before
                    .strip_suffix("NOT")
                    .is_some_and(|rest| !rest.chars().next_back().is_some_and(inside))
        })
        .collect()
}

/// Whether the cell names the asked text whole.
pub(super) fn names(cell: &str, asked: &str) -> bool {
    !whole(cell, asked).is_empty()
}

/// The only shorthands supported by the FDA companion search.
const SHORTHANDS: &[(&str, &[&str])] = &[
    ("MSI-H", &["MSI-High"]),
    ("CLDN18.2", &["CLDN18"]),
    ("BRCA", &["BRCA1", "BRCA2"]),
];

/// Prefer a literal match anywhere in the table, before other filters or paging.
#[derive(Default)]
pub(super) struct Filter<'a> {
    terms: Vec<&'a str>,
    pub(super) notice: Option<String>,
}

impl<'a> Filter<'a> {
    pub(super) fn resolve<'b>(asked: &'a str, mut cells: impl Iterator<Item = &'b str>) -> Self {
        let asked = asked.trim();
        let literal = Self {
            terms: vec![asked],
            notice: None,
        };
        let Some(&(_, terms)) = SHORTHANDS
            .iter()
            .find(|(name, _)| asked.eq_ignore_ascii_case(name))
        else {
            return literal;
        };
        if cells.any(|cell| names(cell, asked)) {
            return literal;
        }
        let searched = match terms {
            [one] => format!("\"{one}\""),
            _ => terms.join(" or "),
        };
        Self {
            terms: terms.to_vec(),
            notice: Some(format!(
                "Searched for \"{asked}\" as {searched} in the FDA biomarker column."
            )),
        }
    }

    pub(super) fn matches(&self, cell: &str) -> bool {
        self.terms.iter().any(|term| names(cell, term))
    }

    /// Called only on a matching cell. Every occurrence must be negated.
    pub(super) fn negated(&self, cell: &str) -> bool {
        !self.terms.is_empty()
            && self
                .terms
                .iter()
                .flat_map(|term| whole(cell, term))
                .all(|not| not)
    }
}
