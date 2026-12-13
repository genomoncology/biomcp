//! A drug header's identity fields, with `namespace` written and read as `source`.
use super::DrugSource;
use biodata::{DrugId, DrugIdentity, DrugIdentityLevel, Text};
use serde::de::{self, IgnoredAny, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserializer, Serializer};
use std::fmt;

const NAMESPACE: &str = "namespace";
const SOURCE: &str = "source";

pub(super) fn namespace(source: DrugSource) -> Text {
    source.source().text()
}

/// The identity's fields in its own order, leaving out what `DrugIdentity` leaves out.
pub(super) fn serialize<S: Serializer>(
    identity: &DrugIdentity,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(None)?;
    map.serialize_entry("id", &identity.id)?;
    map.serialize_entry(SOURCE, &identity.namespace)?;
    if let Some(name) = &identity.name {
        map.serialize_entry("name", name)?;
    }
    map.serialize_entry("identity_level", &identity.identity_level)?;
    if let Some(kind) = &identity.r#type {
        map.serialize_entry("type", kind)?;
    }
    if let Some(version) = &identity.version {
        map.serialize_entry("version", version)?;
    }
    if let Some(date) = &identity.effective_date {
        map.serialize_entry("effective_date", date)?;
    }
    if !identity.application_numbers.is_empty() {
        map.serialize_entry("application_numbers", &identity.application_numbers)?;
    }
    if !identity.route.is_empty() {
        map.serialize_entry("route", &identity.route)?;
    }
    if let Some(url) = &identity.url {
        map.serialize_entry("url", url)?;
    }
    map.end()
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<DrugIdentity, D::Error> {
    deserializer.deserialize_map(IdentityKeys)
}

/// The identity read from a header's keys; keys a header does not own are passed over.
#[derive(Debug)]
struct IdentityKeys;
impl<'de> Visitor<'de> for IdentityKeys {
    type Value = DrugIdentity;
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a drug header")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<DrugIdentity, M::Error> {
        let mut id: Option<DrugId> = None;
        let mut source: Option<DrugSource> = None;
        let mut level: Option<DrugIdentityLevel> = None;
        let mut identity = DrugIdentity::new(
            placeholder()?,
            namespace(DrugSource::Mychem),
            DrugIdentityLevel::Unknown,
        );
        while let Some(key) = map.next_key::<Box<str>>()? {
            match &*key {
                "id" => id = Some(map.next_value()?),
                SOURCE => source = Some(map.next_value()?),
                "identity_level" => level = Some(map.next_value()?),
                _ => optional(&key, &mut map, &mut identity)?,
            }
        }
        identity.id = id.ok_or_else(|| de::Error::missing_field("id"))?;
        // The reply's source must still be a drug source, as when the header held one.
        identity.namespace = namespace(source.ok_or_else(|| de::Error::missing_field(SOURCE))?);
        identity.identity_level =
            level.ok_or_else(|| de::Error::missing_field("identity_level"))?;
        Ok(identity)
    }
}

/// Read one optional identity field, or pass over a key the identity does not own.
fn optional<'de, M: MapAccess<'de>>(
    key: &str,
    map: &mut M,
    identity: &mut DrugIdentity,
) -> Result<(), M::Error> {
    match key {
        "name" => identity.name = map.next_value()?,
        "type" => identity.r#type = map.next_value()?,
        "version" => identity.version = map.next_value()?,
        "effective_date" => identity.effective_date = map.next_value()?,
        "application_numbers" => identity.application_numbers = map.next_value()?,
        "route" => identity.route = map.next_value()?,
        "url" => identity.url = map.next_value()?,
        // A header names its namespace `source`; BioData's own key is not read twice.
        NAMESPACE => {
            map.next_value::<IgnoredAny>()?;
        }
        _ => {
            map.next_value::<IgnoredAny>()?;
        }
    }
    Ok(())
}

/// A valid identifier to hold the place until the header's own `id` is read.
fn placeholder<E: de::Error>() -> Result<DrugId, E> {
    "unread".parse().map_err(|_| E::custom("drug identifier"))
}

/// `DrugIdentity`'s schema with `namespace` replaced by the reply's `source`.
#[cfg(feature = "schema")]
pub(super) fn schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut schema = <DrugIdentity as schemars::JsonSchema>::json_schema(generator);
    let mut source = generator.subschema_for::<DrugSource>();
    source.insert(
        "description".into(),
        "The single source responsible for this header.".into(),
    );
    for key in ["title", "description", "x-identifier", "$schema"] {
        schema.remove(key);
    }
    if let Some(properties) = schema.get_mut("properties").and_then(|p| p.as_object_mut()) {
        let entries: Vec<_> = std::mem::take(properties).into_iter().collect();
        for (key, value) in entries {
            if key == NAMESPACE {
                properties.insert(SOURCE.to_owned(), source.clone().to_value());
            } else {
                properties.insert(key, value);
            }
        }
    }
    if let Some(required) = schema.get_mut("required").and_then(|r| r.as_array_mut()) {
        for name in required.iter_mut() {
            if name.as_str() == Some(NAMESPACE) {
                *name = SOURCE.into();
            }
        }
    }
    schema
}
