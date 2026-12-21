//! Replay one case step, following typed actions and walking bounded pages.
use super::{
    action, assertions,
    case_data::{self, Step},
    continuation,
    execution::run_step,
    launch, schema,
};
use serde_json::Value;
use std::path::Path;

pub(super) fn run_sequence(
    step: &Step,
    environment: &launch::Environment,
    expectations: &assertions::Expectations<'_>,
    registry: &schema::Registry,
    replay: Option<&Path>,
    previous: Option<&Value>,
    previous_step: Option<&Step>,
) -> Result<Value, String> {
    let paired = assertions::markdown_pair(step, previous_step, previous)?;
    run_sequence_with(step, expectations, previous, |current, expectations| {
        run_step(current, environment, expectations, registry, replay, paired)
    })
}

fn follow_step(current: &mut Step, previous: &Value, kind: &str) -> Result<(), String> {
    let next = continuation(previous, kind)?;
    if let Some(name) = next.get("name").and_then(Value::as_str) {
        current.run = None;
        current.mcp_call = Some(case_data::McpCall {
            name: name.to_owned(),
            arguments: next
                .get("arguments")
                .ok_or("typed follow arguments")?
                .clone(),
        });
    } else {
        current.run = Some(action(previous, kind)?);
        current.mcp_call = None;
    }
    current.mcp = None;
    Ok(())
}

fn run_sequence_with(
    step: &Step,
    expectations: &assertions::Expectations<'_>,
    previous: Option<&Value>,
    mut execute: impl FnMut(&Step, &assertions::Expectations<'_>) -> Result<Value, String>,
) -> Result<Value, String> {
    let mut current = step.clone();
    if let Some(kind) = &step.follow {
        follow_step(
            &mut current,
            previous.ok_or("follow requires previous output")?,
            kind,
        )?;
    }
    let Some(walk) = &step.walk else {
        return execute(&current, expectations);
    };
    if walk.max_pages == 0 || walk.max_pages > 1000 {
        return Err("walk requires a bounded page count".into());
    }
    let mut actions = std::collections::BTreeSet::new();
    let mut offsets = std::collections::BTreeSet::new();
    let mut items = Vec::new();
    let mut aggregate = None;
    for _ in 0..walk.max_pages {
        if !actions.insert(current.run.clone().ok_or("walk requires run")?) {
            return Err("walk repeated action".into());
        }
        let value = execute(&current, &Vec::new())?;
        let offset = value
            .pointer("/page/offset")
            .and_then(Value::as_u64)
            .ok_or("walk requires page offset")?;
        if !offsets.insert(offset) {
            return Err("walk repeated offset".into());
        }
        items.extend(
            value
                .pointer(&walk.items)
                .and_then(Value::as_array)
                .ok_or("walk items must select an array")?
                .iter()
                .cloned(),
        );
        if aggregate.is_none() {
            aggregate = Some(value.clone());
        }
        let next = action(&value, "page");
        if let Ok(args) = next {
            current.run = Some(args);
            current.mcp = None;
        } else {
            let mut result = aggregate.ok_or("walk empty")?;
            *result
                .pointer_mut(&walk.items)
                .ok_or("walk missing aggregate pointer")? = Value::Array(items);
            let next = value
                .get("next")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new()));
            result
                .as_object_mut()
                .ok_or("walk result must be object")?
                .insert("next".into(), next);
            let mut checked = step.clone();
            checked.max_bytes = None;
            checked.max_tokens = None;
            assertions::check(
                &serde_json::to_vec(&result).map_err(|e| e.to_string())?,
                &checked,
                expectations,
            )?;
            return Ok(result);
        }
    }
    Err("walk exceeded max_pages".into())
}
