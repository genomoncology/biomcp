//! Vocabulary supported by the schema compatibility checker.
use super::{Check, STRING_FORMATS, selectors};
use serde_json::Value;

const ANNOTATIONS: &str = concat!(
    "$schema $id $defs title description default x-enum-descriptions x-extensible-enum ",
    "x-enum-by-field x-positional x-trailing-section x-section-rule x-comma-separated x-cli-flags x-reply-query-titles x-identifier ",
    "x-required-component x-required-components x-alias-of x-kept"
);
pub(super) fn validate(object: &serde_json::Map<String, Value>, path: &str) -> Check<()> {
    for key in object.keys() {
        if !concat!(
            "$ref type enum properties required additionalProperties propertyNames patternProperties ",
            "anyOf oneOf const items minLength maxLength pattern minimum maximum format ",
            "minItems maxItems uniqueItems not"
        ).split_whitespace().chain(ANNOTATIONS.split_whitespace()).any(|allowed| allowed == key) {
            return Err(format!("unsupported keyword {key} at {path}"));
        }
    }
    super::super::annotations::validate(object)?;
    // Assertion siblings would intersect, but Shape stores one constraint per path.
    // A `pattern` sibling on `$ref` is kept in its own Shape field and compared exactly.
    for composition in ["$ref", "anyOf", "oneOf"] {
        if object.contains_key(composition)
            && !(composition == "anyOf" && selectors(&Value::Object(object.clone()))?.is_some())
            && object
                .keys()
                .any(|key| !is_allowed_sibling(object, composition, key))
        {
            return Err(format!(
                "unsupported assertion sibling of {composition} at {path}"
            ));
        }
    }
    Ok(())
}

fn is_allowed_sibling(
    object: &serde_json::Map<String, Value>,
    composition: &str,
    key: &str,
) -> bool {
    key == composition
        || (composition == "$ref" && key == "pattern")
        || (key == "format"
            && object
                .get(key)
                .and_then(Value::as_str)
                .is_some_and(|format| STRING_FORMATS.contains(&format)))
        || ANNOTATIONS.split_whitespace().any(|allowed| allowed == key)
}
