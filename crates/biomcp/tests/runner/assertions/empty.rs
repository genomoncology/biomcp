//! An explicitly empty complete result needs an asserted explanation.
use super::{Assertion, Expectations};
use serde_json::Value;

const TOTALS: &[&str] = &["/page/total", "/result/page/total", "/result/total"];
const PAGE_COUNTS: &[&str] = &["/page/returned", "/result/page/returned"];
const COLLECTIONS: &[&str] = &["/result/items", "/result/assertions", "/result/regions"];

pub(super) fn validate(expectations: Expectations<'_>) -> Result<Expectations<'_>, String> {
    let mut asserted = Vec::new();
    for (pointer, _, assertions) in &expectations {
        for assertion in assertions {
            if let Assertion::Equals(value) = assertion {
                expand_equality(&mut asserted, (*pointer).into(), value);
            } else {
                asserted.push(((*pointer).into(), assertion.clone()));
            }
        }
    }
    for envelope in ["", "/metadata/envelope"] {
        let fields = asserted
            .iter()
            .filter_map(|(pointer, assertion)| {
                pointer.strip_prefix(envelope).map(|path| (path, assertion))
            })
            .collect::<Vec<_>>();
        if unexplained(&fields) {
            return Err("complete empty result requires an asserted notice, hint or reason".into());
        }
    }
    Ok(expectations)
}

// Whole-object equality asserts the same fields as individual pointers.
fn expand_equality<'a>(fields: &mut Vec<(String, Assertion<'a>)>, path: String, value: &'a Value) {
    match value {
        Value::Object(values) => {
            for (name, value) in values {
                let name = name.replace('~', "~0").replace('/', "~1");
                expand_equality(fields, format!("{path}/{name}"), value);
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                expand_equality(fields, format!("{path}/{index}"), value);
            }
        }
        _ => {}
    }
    fields.push((path, Assertion::Equals(value)));
}

fn unexplained(fields: &[(&str, &Assertion<'_>)]) -> bool {
    let mut complete = false;
    let mut empty = false;
    let mut has_rows = false;
    let mut explained = false;
    for (pointer, assertion) in fields {
        complete |= matches!(assertion, Assertion::Equals(value) if *pointer == "/status" && value.as_str() == Some("complete"));
        if TOTALS.contains(pointer) || PAGE_COUNTS.contains(pointer) {
            empty |= matches!(assertion, Assertion::Equals(value) if value.as_u64() == Some(0));
        }
        if TOTALS.contains(pointer) {
            has_rows |= matches!(assertion, Assertion::Equals(value) if value.as_u64().is_some_and(|n| n > 0));
        }
        if COLLECTIONS.iter().any(|path| {
            pointer
                .strip_prefix(*path)
                .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with('/'))
        }) {
            empty |= COLLECTIONS.contains(pointer)
                && matches!(
                    assertion,
                    Assertion::Count(0) | Assertion::Equals(Value::Array(_))
                )
                && !positive(assertion);
            has_rows |= positive(assertion);
        }
        explained |= explanation(pointer, assertion)
            || native_zero(pointer, assertion, fields)
            || disambiguation(pointer, assertion, fields);
    }
    complete && empty && !has_rows && !explained
}

fn positive(assertion: &Assertion<'_>) -> bool {
    match assertion {
        Assertion::Count(count) => *count > 0,
        Assertion::Equals(Value::Array(values))
        | Assertion::IncludesAllOf(Value::Array(values)) => !values.is_empty(),
        Assertion::Equals(value) | Assertion::Includes(value) => !value.is_null(),
        Assertion::RankOf(..) => true,
        _ => false,
    }
}

fn explanation(pointer: &str, assertion: &Assertion<'_>) -> bool {
    let value = match assertion {
        Assertion::Equals(value) | Assertion::Includes(value) | Assertion::IncludesAllOf(value) => {
            *value
        }
        _ => return false,
    };
    match pointer.rsplit('/').next() {
        Some("reason" | "hint" | "notice") => contains_text(value),
        Some("message") if pointer.contains("/notices/") => contains_text(value),
        Some("notices") => {
            let message = |notice: &Value| notice.get("message").is_some_and(contains_text);
            message(value)
                || value
                    .as_array()
                    .is_some_and(|notices| notices.iter().any(message))
        }
        Some("excluded") => value.get("reason").is_some_and(contains_text),
        Some("included_in") if pointer.starts_with("/result/included_only/") => {
            contains_text(value)
        }
        _ => false,
    }
}

fn contains_text(value: &Value) -> bool {
    match value {
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => items.iter().any(contains_text),
        _ => false,
    }
}

fn native_zero(
    pointer: &str,
    assertion: &Assertion<'_>,
    fields: &[(&str, &Assertion<'_>)],
) -> bool {
    if !matches!(assertion, Assertion::Equals(value) if value.as_u64() == Some(0)) {
        return false;
    }
    if matches!(
        pointer,
        "/result/native_total" | "/result/reference_occurrences"
    ) {
        return true;
    }
    let Some(row) = pointer
        .strip_prefix("/sources/")
        .and_then(|path| path.strip_suffix("/count"))
        .filter(|row| row.parse::<usize>().is_ok())
    else {
        return false;
    };
    // A source-specific zero is evidence only when the case checks whose count it is
    // and that the read succeeded. The outer page total alone cannot tell us that.
    asserts_text(fields, &format!("/sources/{row}/source"), |name| {
        !name.is_empty()
    }) && asserts_text(fields, &format!("/sources/{row}/state"), |state| {
        state == "ok"
    })
}

fn disambiguation(
    pointer: &str,
    assertion: &Assertion<'_>,
    fields: &[(&str, &Assertion<'_>)],
) -> bool {
    let Some(row) = pointer
        .strip_prefix("/next/")
        .and_then(|path| {
            path.strip_suffix("/args")
                .or_else(|| path.strip_suffix("/arguments"))
        })
        .filter(|row| row.parse::<usize>().is_ok())
    else {
        return false;
    };
    matches!(assertion, Assertion::Equals(value) if !value.is_null())
        && positive(assertion)
        && asserts_text(fields, &format!("/next/{row}/kind"), |kind| {
            kind == "disambiguate"
        })
}

fn asserts_text(
    fields: &[(&str, &Assertion<'_>)],
    expected: &str,
    check: fn(&str) -> bool,
) -> bool {
    fields.iter().any(|(path, assertion)| {
        *path == expected
            && matches!(assertion, Assertion::Equals(value) if value.as_str().is_some_and(check))
    })
}
