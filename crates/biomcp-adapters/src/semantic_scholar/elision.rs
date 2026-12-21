//! Semantic Scholar's own notice that a publisher elided paper fields.
use serde_json::Value;

/// True when the paper's notice names `field`, as in
/// "The following paper fields have been elided by the publisher: {'references'}."
pub(super) fn names(paper: Option<&Value>, field: &str) -> bool {
    paper
        .and_then(|paper| paper.pointer("/openAccessPdf/disclaimer"))
        .and_then(Value::as_str)
        .and_then(|text| text.split_once("elided by the publisher:"))
        .and_then(|(_, fields)| fields.trim_start().strip_prefix('{'))
        .and_then(|fields| fields.split_once('}'))
        .is_some_and(|(fields, _)| {
            fields
                .split(',')
                .any(|name| name.trim().trim_matches(['\'', '"']) == field)
        })
}
