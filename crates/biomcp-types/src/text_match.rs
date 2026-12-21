//! Text boundaries shared by query validation and source matching.

/// Nonempty runs of Unicode letters and numbers in their original spelling.
pub fn alphanumeric_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

/// Whether two spellings are the same text apart from letter case. This is not the drug identity
/// rule: it tells spellings apart that name one drug, such as "AB 7" and "AB-7".
pub fn same_spelling(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}
