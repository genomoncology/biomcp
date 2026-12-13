//! Publish input constraints separately from extensible output descriptions.
use super::{generate, policy::ContractKind};
use schemars::JsonSchema;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(super) fn reply<T: JsonSchema>() -> Value {
    let mut schema = generate::<T>();
    prepare(&mut schema, ContractKind::Reply);
    schema
}

pub(super) fn query<T: JsonSchema>() -> Value {
    let mut schema = generate::<T>();
    prepare(&mut schema, ContractKind::Query);
    schema
}

/// BioData publishes each `biodata.*` document; core serves those bytes and generates none.
pub(super) fn published(id: &str) -> Option<&'static str> {
    biodata::schema::published()
        .iter()
        .find_map(|(published, document)| (*published == id).then_some(*document))
}

/// Read a published BioData document the way a reply embeds its definitions: renamed, and
/// only those its fields reach, as core generates them (1502). A document core generated
/// before it served BioData's, as a release baseline may hold, has the reply names already.
pub(super) fn reply_view(mut document: Value) -> Value {
    let generated = document
        .get("$defs")
        .and_then(Value::as_object)
        .is_some_and(|definitions| definitions.keys().any(|name| name.starts_with("Reply_")));
    if !generated {
        prepare(&mut document, ContractKind::Reply);
    }
    super::reachable::prune(&mut document);
    document
}

/// A `biodata.*` ID must name the document of the type core's replies embed. BioData adds
/// descriptions when it publishes, so the comparison leaves description text out.
pub(super) fn same_shape(published: Value, generated: &Value, id: &str) {
    fn shape(value: &Value) -> Value {
        match value {
            Value::Object(fields) => Value::Object(
                fields
                    .iter()
                    // The annotation is a string; a property named `description` is a schema.
                    .filter(|(name, field)| !(*name == "description" && field.is_string()))
                    .map(|(name, field)| (name.clone(), shape(field)))
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.iter().map(shape).collect()),
            _ => value.clone(),
        }
    }
    assert_eq!(
        shape(&reply_view(published)),
        shape(generated),
        "{id}: BioData's published document and the pinned type differ"
    );
}

fn prepare(node: &mut Value, kind: ContractKind) {
    match node {
        Value::Object(object) => {
            let growable = object.remove("x-enum-open") == Some(Value::Bool(true));
            if matches!(kind, ContractKind::Reply) {
                if let Some(Value::Object(definitions)) = object.get_mut("$defs") {
                    *definitions = std::mem::take(definitions)
                        .into_iter()
                        .map(|(name, body)| (format!("Reply_{name}"), body))
                        .collect();
                }
                if let Some(Value::String(reference)) = object.get_mut("$ref")
                    && let Some(name) = reference.strip_prefix("#/$defs/")
                {
                    *reference = format!("#/$defs/Reply_{name}");
                }
                if object.get("additionalProperties") == Some(&Value::Bool(false)) {
                    object.remove("additionalProperties");
                }
                if growable && let Some(known) = object.remove("enum") {
                    object.insert("x-extensible-enum".into(), known);
                }
            }
            for child in object.values_mut() {
                prepare(child, kind);
            }
        }
        Value::Array(children) => {
            for child in children {
                prepare(child, kind);
            }
        }
        _ => {}
    }
}

/// Publish the same choice documentation for CLI help, schema readers and MCP discovery.
pub(super) fn command_descriptions(schema: &mut Value, id: &str) {
    let Some(command) = biomcp_types::COMMANDS.iter().find(|row| row.schema == id) else {
        return;
    };
    let root = schema.clone();
    if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        for (name, property) in properties {
            let original = property
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if name == "section"
                && let Some(object) = property.as_object_mut()
            {
                object.insert("x-section-rule".into(), original.clone().into());
            }
            let form = choice_form(property, &root);
            if form.is_none() && name != "section" {
                continue;
            }
            let first = (name == "section")
                .then(|| property.get("title").and_then(Value::as_str))
                .flatten()
                .unwrap_or_else(|| original.lines().next().unwrap_or_default());
            if first.contains("; help ") {
                continue;
            }
            let suffix = if form.is_some() {
                format!("; help {} {}", command.verb, command.entity)
            } else {
                String::new()
            };
            let wording = if first.is_empty() {
                format!("{} {}", name.replace('_', " "), form.unwrap_or("text"))
            } else {
                first.into()
            };
            let prefix: String = wording
                .chars()
                .take(80_usize.saturating_sub(suffix.len()))
                .collect();
            let prefix = if prefix.len() < wording.len() {
                prefix
                    .rsplit_once(' ')
                    .map_or(prefix.as_str(), |(words, _)| words)
            } else {
                prefix.as_str()
            };
            let summary = if suffix.is_empty() {
                prefix.to_owned()
            } else {
                format!("{}{suffix}", prefix.trim_end_matches('.'))
            };
            let description = if name == "section" {
                summary
            } else {
                format!("{summary}\n{original}")
            };
            if let Some(object) = property.as_object_mut() {
                object.insert("description".into(), description.into());
            }
        }
    }
}
fn choice_form(node: &Value, root: &Value) -> Option<&'static str> {
    if let Some(values) = node.get("enum").and_then(Value::as_array) {
        return values
            .first()
            .map(|value| if value.is_string() { "text" } else { "value" });
    }
    if let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        return choice_form(root.pointer(reference.strip_prefix('#')?)?, root);
    }
    if let Some(items) = node.get("items") {
        return choice_form(items, root);
    }
    ["anyOf", "oneOf"].into_iter().find_map(|key| {
        node.get(key)
            .and_then(Value::as_array)?
            .iter()
            .find_map(|branch| choice_form(branch, root))
    })
}

pub(super) fn section_rules_keep_the_complete_source_owned_prose() -> Result<(), String> {
    for contract in super::commands::registry() {
        if !biomcp_types::COMMANDS
            .iter()
            .any(|row| row.schema == contract.id)
        {
            continue;
        }
        let mut schema = (contract.generate)();
        let Some(original) = schema.pointer("/properties/section/description").cloned() else {
            continue;
        };
        command_descriptions(&mut schema, contract.id);
        if schema.pointer("/properties/section/x-section-rule") != Some(&original) {
            return Err(format!("{}: lost full section rule", contract.id));
        }
        let description = schema
            .pointer("/properties/section/description")
            .and_then(Value::as_str)
            .ok_or("missing compact section description")?;
        if description.contains('\n') || description.chars().count() > 80 {
            return Err(format!(
                "{}: invalid compact section description",
                contract.id
            ));
        }
    }
    Ok(())
}

/// Refuse a file in the schema folder that no contract writes: the server serves every `.json`
/// there with an `$id`, so a stray one would be published as a schema.
pub(super) fn refuse_stray_files<'a>(root: &Path, written: impl Iterator<Item = &'a PathBuf>) {
    let stray = stray_files(root, &written.collect());
    assert!(
        stray.as_ref().is_ok_and(Vec::is_empty),
        "schema files no contract writes: {stray:?}; delete them or register a contract"
    );
}

#[expect(
    clippy::disallowed_methods,
    reason = "Schema contract tests own file I/O outside the pure library"
)]
fn stray_files(root: &Path, written: &BTreeSet<&PathBuf>) -> std::io::Result<Vec<String>> {
    let mut stray = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if !written.contains(&path) {
            stray.push(path.display().to_string());
        }
    }
    stray.sort();
    Ok(stray)
}

#[expect(
    clippy::disallowed_methods,
    reason = "The stray-file proof writes its own temporary schema folder"
)]
pub(super) fn a_schema_file_no_contract_writes_is_refused() -> std::io::Result<()> {
    let root = std::env::temp_dir().join(format!("biomcp-stray-schemas-{}", std::process::id()));
    std::fs::create_dir_all(&root)?;
    let (kept, stray) = (root.join("gene-card.json"), root.join("stray.json"));
    for path in [&kept, &stray] {
        std::fs::write(path, "{\"$id\":\"biomcp.stray/1\"}\n")?;
    }
    let found = stray_files(&root, &BTreeSet::from([&kept]));
    let all_written = stray_files(&root, &BTreeSet::from([&kept, &stray]));
    std::fs::remove_dir_all(&root)?;
    assert_eq!(
        found?,
        vec![stray.display().to_string()],
        "a file no contract writes is stray"
    );
    assert_eq!(
        all_written?,
        Vec::<String>::new(),
        "written files are not stray"
    );
    Ok(())
}
