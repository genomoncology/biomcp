use crate::raw::Field;
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
#[derive(Deserialize)]
pub(super) struct Participants(pub Vec<Participant>);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Participant {
    pub pe_db_id: NonZeroU64,
    pub display_name: Option<Field<String>>,
    pub schema_class: Option<Field<String>>,
    pub ref_entities: Vec<Reference>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Reference {
    pub st_id: String,
    pub identifier: String,
    pub display_name: Option<Field<String>>,
    pub schema_class: Option<Field<String>>,
    pub url: Option<Field<String>>,
}
impl Reply for Participants {
    fn check(&self) -> Result<(), BadReply> {
        self.0
            .iter()
            .all(|p| {
                p.ref_entities.iter().all(|r| {
                    r.st_id.split_once(':').is_some_and(|(namespace, id)| {
                        biodata::Text::new(namespace).is_ok()
                            && id == r.identifier
                            && biodata::Text::new(id).is_ok()
                    })
                })
            })
            .then_some(())
            .ok_or(BadReply)
    }
}
#[derive(Deserialize)]
#[serde(try_from = "Vec<Value>")]
pub(super) struct Events(pub Vec<Event>);
pub(super) enum Event {
    Object(Object),
    Database(NonZeroU64),
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Object {
    pub db_id: NonZeroU64,
    pub st_id: Option<String>,
    pub st_id_version: Option<Field<String>>,
    pub display_name: Option<Field<String>>,
    pub schema_class: Option<Field<String>>,
    pub species_name: Option<String>,
}
impl TryFrom<Vec<Value>> for Events {
    type Error = &'static str;

    fn try_from(raw_items: Vec<Value>) -> Result<Self, Self::Error> {
        // Reactome serializes @JsonIdentityInfo graphs in full on first traversal and emits bare
        // integer dbIds on later top-level entries. Index nested objects for those dbIds so each
        // bare reference hydrates with zero extra HTTP calls.
        let needed: BTreeSet<NonZeroU64> = raw_items
            .iter()
            .filter_map(|item| item.as_u64().and_then(NonZeroU64::new))
            .collect();
        let mut indexed: BTreeMap<NonZeroU64, &Value> = BTreeMap::new();
        if !needed.is_empty() {
            let mut stack: Vec<&Value> = raw_items.iter().rev().collect();
            while let Some(node) = stack.pop() {
                match node {
                    Value::Object(map) => {
                        if let Some(db_id) = map
                            .get("dbId")
                            .and_then(Value::as_u64)
                            .and_then(NonZeroU64::new)
                            && needed.contains(&db_id)
                        {
                            indexed.entry(db_id).or_insert(node);
                        }
                        stack.extend(map.values().rev());
                    }
                    Value::Array(items) => stack.extend(items.iter().rev()),
                    _ => {}
                }
            }
        }
        let mut events = Vec::with_capacity(raw_items.len());
        for item in &raw_items {
            if let Some(id) = item.as_u64() {
                let db_id = NonZeroU64::new(id).ok_or("event dbId must be nonzero")?;
                match indexed.get(&db_id) {
                    Some(&nested) => {
                        let object =
                            Object::deserialize(nested).map_err(|_| "invalid nested event")?;
                        events.push(Event::Object(object));
                    }
                    None => events.push(Event::Database(db_id)),
                }
            } else if item.is_object() {
                let object = Object::deserialize(item).map_err(|_| "invalid event object")?;
                events.push(Event::Object(object));
            } else {
                return Err("expected event object or nonzero dbId");
            }
        }
        Ok(Self(events))
    }
}
impl Reply for Events {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
