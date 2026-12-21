//! A published schema carries only the definitions its fields reach (1502).
//!
//! Flattening a record leaves the definitions of its nested types behind; no reply field
//! reaches them, yet readers and the site's Shared types list would show them.
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

/// Drop every definition that no `$ref` reaches from the root, directly or through kept ones.
pub(super) fn prune(schema: &mut Value) {
    let kept = reached(schema);
    if let Some(Value::Object(definitions)) = schema.get_mut("$defs") {
        definitions.retain(|name, _| kept.contains(name));
    }
}

/// The definitions in `schema` that no field reaches.
pub(super) fn unreached(schema: &Value) -> Vec<String> {
    let kept = reached(schema);
    definitions(schema)
        .keys()
        .filter(|name| !kept.contains(*name))
        .cloned()
        .collect()
}

fn definitions(schema: &Value) -> Map<String, Value> {
    schema
        .get("$defs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

fn reached(schema: &Value) -> BTreeSet<String> {
    let definitions = definitions(schema);
    let mut pending = Vec::new();
    references(schema, &mut pending);
    let mut kept = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if let Some(body) = definitions.get(&name)
            && kept.insert(name)
        {
            references(body, &mut pending);
        }
    }
    kept
}

/// Collect the definition names that `node` refers to, outside any nested `$defs`.
fn references(node: &Value, found: &mut Vec<String>) {
    match node {
        Value::Object(object) => {
            if let Some(name) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|reference| reference.strip_prefix("#/$defs/"))
            {
                let name = name.split('/').next().unwrap_or(name);
                found.push(name.replace("~1", "/").replace("~0", "~"));
            }
            for (key, child) in object {
                if key != "$defs" {
                    references(child, found);
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| references(item, found)),
        _ => {}
    }
}

pub(super) fn pruning_keeps_definitions_reached_through_kept_ones() {
    let mut schema = json!({
        "properties": {"a": {"$ref": "#/$defs/A"}},
        "$defs": {
            "A": {"items": {"$ref": "#/$defs/B"}},
            "B": {"anyOf": [{"$ref": "#/$defs/A"}, {"type": "null"}]},
            "Orphan": {"$ref": "#/$defs/OrphanChild"},
            "OrphanChild": {"type": "string"}
        }
    });
    assert_eq!(
        unreached(&schema),
        ["Orphan", "OrphanChild"],
        "an unreferenced definition and everything only it reaches are unreached"
    );
    prune(&mut schema);
    assert_eq!(
        definitions(&schema).keys().collect::<Vec<_>>(),
        ["A", "B"],
        "an orphan's own references must not keep its children"
    );
    assert!(
        unreached(&schema).is_empty(),
        "a pruned schema has no unreached definition"
    );
}

#[expect(
    clippy::disallowed_methods,
    reason = "Schema contract tests read the checked-in schemas outside the pure library"
)]
pub(super) fn checked_in_schemas_carry_only_reached_definitions()
-> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&root)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }
    paths.sort();
    assert!(
        !paths.is_empty(),
        "no checked-in schemas under {}",
        root.display()
    );
    // BioData's generator drops unreached definitions too, so core serves its bytes unchanged.
    let mut found = Vec::new();
    for path in paths {
        let schema: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        let id = schema
            .get("$id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let dead = unreached(&schema);
        if !dead.is_empty() {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            found.push(format!("{name} ({id}): {}", dead.join(", ")));
        }
    }
    assert!(
        found.is_empty(),
        "published schemas carry definitions no field reaches; run make schema-generate:\n{}",
        found.join("\n")
    );
    Ok(())
}
