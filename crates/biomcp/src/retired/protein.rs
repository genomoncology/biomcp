//! Protein migration guidance never repairs or rewrites a query.
use biomcp_types::ErrorMessage;
pub(super) const SEARCH: &[(&str, ErrorMessage)] = &[
    ("-q", ErrorMessage::ProteinQuery),
    ("--query", ErrorMessage::ProteinQuery),
    ("--all-species", ErrorMessage::ProteinSpecies),
    ("--disease", ErrorMessage::ProteinSelectorRemoved),
    ("--existence", ErrorMessage::ProteinSelectorRemoved),
    ("--next-page", ErrorMessage::ProteinPage),
    (
        "--include-unreviewed",
        ErrorMessage::ProteinUnreviewedRemoved,
    ),
];
pub(super) fn message(words: &super::Words<'_>) -> Option<ErrorMessage> {
    match words.positional.as_slice() {
        ["search", "protein", ..] => words.retired_option,
        _ => None,
    }
}
