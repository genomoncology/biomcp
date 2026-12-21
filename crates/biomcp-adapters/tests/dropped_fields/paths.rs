//! Compare each recorded source property with the real adapter projection.
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Step<'a> {
    Key(&'a str),
    Item,
}

pub(super) fn paths<'a>(
    value: &'a Value,
    path: &mut Vec<Step<'a>>,
    found: &mut BTreeSet<Vec<Step<'a>>>,
) {
    match value {
        Value::Object(object) => {
            for (key, member) in object {
                path.push(Step::Key(key));
                found.insert(path.clone());
                paths(member, path, found);
                path.pop();
            }
        }
        Value::Array(items) => {
            path.push(Step::Item);
            for item in items {
                paths(item, path, found);
            }
            path.pop();
        }
        _ => {}
    }
}

pub(super) fn remove(value: &mut Value, path: &[Step<'_>]) {
    match (value, path) {
        (Value::Object(object), [Step::Key(key)]) => {
            object.remove(*key);
        }
        (Value::Object(object), [Step::Key(key), rest @ ..]) => {
            if let Some(member) = object.get_mut(*key) {
                remove(member, rest);
            }
        }
        (Value::Array(items), [Step::Item, rest @ ..]) => {
            for item in items {
                remove(item, rest);
            }
        }
        _ => {}
    }
}

pub(super) fn pointer(path: &[Step<'_>]) -> String {
    path.iter()
        .map(|step| match step {
            Step::Key(key) => format!(
                "/{}",
                key.replace('~', "~0").replace('/', "~1").replace('*', "~2")
            ),
            Step::Item => "/*".into(),
        })
        .collect()
}
