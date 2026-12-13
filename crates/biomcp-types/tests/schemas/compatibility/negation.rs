//! Closed comparisons over combinations of stated property values.
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Combination = BTreeMap<String, BTreeSet<String>>;
pub(super) type Conflicts = BTreeSet<Combination>;

pub(super) fn collect(record: &Value, current: &mut Option<Conflicts>) -> Result<(), String> {
    if let Some(clause) = record.get("not") {
        let conflicts = read(record, clause)?;
        if current
            .as_ref()
            .is_some_and(|previous| *previous != conflicts)
        {
            return Err("intersecting negations".into());
        }
        *current = Some(conflicts);
    }
    Ok(())
}

/// Track a negation of property combinations as a same-major constraint. Other
/// negations have no structural comparison and remain unsupported.
fn read(record: &Value, clause: &Value) -> Result<Conflicts, String> {
    let conflicts = || -> Option<Conflicts> {
        if record["type"] != "object" || !only(clause, &["anyOf", "description"]) {
            return None;
        }
        let branches = clause["anyOf"].as_array()?;
        let conflicts: Conflicts = branches
            .iter()
            .map(|branch| combination(record, branch))
            .collect::<Option<_>>()?;
        (!branches.is_empty() && branches.len() == conflicts.len()).then_some(conflicts)
    };
    conflicts().ok_or_else(|| "unsupported negation".into())
}

fn combination(record: &Value, branch: &Value) -> Option<Combination> {
    if !only(branch, &["properties", "required"]) {
        return None;
    }
    let conditions = branch["properties"].as_object()?;
    let required = branch["required"].as_array()?;
    if conditions.is_empty() || required.len() != conditions.len() {
        return None;
    }
    let names = required
        .iter()
        .map(Value::as_str)
        .collect::<Option<BTreeSet<_>>>()?;
    if !names
        .iter()
        .copied()
        .eq(conditions.keys().map(String::as_str))
    {
        return None;
    }
    conditions
        .iter()
        .map(|(name, condition)| {
            record.get("properties")?.get(name)?;
            Some((name.clone(), values(condition)?))
        })
        .collect()
}

fn values(condition: &Value) -> Option<BTreeSet<String>> {
    if only(condition, &["const", "description"]) {
        return Some(BTreeSet::from([condition["const"].as_str()?.to_owned()]));
    }
    if only(condition, &["enum", "description"]) {
        let listed = condition["enum"].as_array()?;
        let values = listed
            .iter()
            .map(|value| Some(value.as_str()?.to_owned()))
            .collect::<Option<BTreeSet<_>>>()?;
        return (!listed.is_empty() && listed.len() == values.len()).then_some(values);
    }
    None
}

fn only(value: &Value, keys: &[&str]) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.keys().all(|key| keys.contains(&key.as_str())))
}
