//! Numeric concept identifiers used for disease source routing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// A disease concept in a namespace whose local code consists of ASCII digits.
pub enum NumericDiseaseId<'a> {
    /// MONDO concept code.
    Mondo(&'a str),
    /// Disease Ontology concept code.
    Doid(&'a str),
    /// OMIM entry number.
    Omim(&'a str),
    /// Orphanet code, published with either ORPHA or Orphanet as prefix.
    Orpha(&'a str),
}

impl<'a> NumericDiseaseId<'a> {
    /// Check the namespace case-insensitively and retain the code's original digits.
    pub fn parse(id: &'a str) -> Option<Self> {
        let (prefix, code) = id.split_once(':')?;
        if code.is_empty() || !code.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        match canonical_prefix(prefix)? {
            "MONDO" => Some(Self::Mondo(code)),
            "DOID" => Some(Self::Doid(code)),
            "OMIM" => Some(Self::Omim(code)),
            "ORPHA" | "Orphanet" => Some(Self::Orpha(code)),
            _ => None,
        }
    }
}

/// A known disease namespace in its published letter case, with an uppercase local part, since sources
/// match IDs exactly. Every disease ID check reads IDs in this one spelling.
pub fn canonical_disease_id(id: &str) -> String {
    match id.split_once(':') {
        Some((prefix, local)) => canonical_prefix(prefix).map_or_else(
            || id.to_owned(),
            |known| format!("{known}:{}", local.to_ascii_uppercase()),
        ),
        None => id.to_owned(),
    }
}

fn canonical_prefix(prefix: &str) -> Option<&'static str> {
    ["MONDO", "DOID", "NCIT", "OMIM", "ORPHA", "Orphanet", "HP"]
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(prefix))
}
