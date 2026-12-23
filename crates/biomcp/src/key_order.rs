//! Name order for JSON that readers and command words expect alphabetical.
//!
//! serde_json keeps insertion order (0972) so MCP replies list fields as CLI JSON does.
//! Markdown, query fields and command words kept their alphabetical order before that.
use serde_json::{Map, Value};

/// A copy whose objects list their names alphabetically, at every depth.
pub(crate) fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut names: Vec<_> = fields.iter().collect();
            names.sort_unstable_by(|left, right| left.0.cmp(right.0));
            Value::Object(
                names
                    .into_iter()
                    .map(|(name, field)| (name.clone(), sorted(field)))
                    .collect::<Map<_, _>>(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        _ => value.clone(),
    }
}

/// Put a reply in the order a person reads it: what went wrong or is missing, the result with
/// its rows first, then where it came from and what to ask next.
pub(crate) fn answer_first(reply: &mut Value) {
    const ORDER: [&str; 11] = [
        "error",
        "status",
        "incomplete",
        "absent",
        "local_error",
        "result",
        "problems",
        "sources",
        "page",
        "next",
        "query",
    ];
    // A complete reply says so at its end.
    let complete = reply
        .get("status")
        .is_some_and(|status| status == "complete");
    lead(
        reply,
        ORDER
            .iter()
            .filter(|name| !(complete && **name == "status")),
    );
    // `items` can also be a count, which keeps its place.
    if let Some(result) = reply.get_mut("result")
        && result.get("items").is_some_and(Value::is_array)
    {
        lead(result, &["items"]);
    }
}
// Move the named fields to the front, in this order.
fn lead<'a>(value: &mut Value, names: impl IntoIterator<Item = &'a &'a str>) {
    let Some(fields) = value.as_object_mut() else {
        return;
    };
    let mut rest = std::mem::take(fields);
    for name in names {
        if let Some(field) = rest.shift_remove(*name) {
            fields.insert((*name).to_owned(), field);
        }
    }
    fields.extend(rest);
}
