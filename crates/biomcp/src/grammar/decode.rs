//! Decode each field once and retain only its grammar-owned identity on failure.
use biomcp_types::{CheckedQuery, QueryInvalid};
use serde::de::{DeserializeSeed, IntoDeserializer, MapAccess};
use serde_json::Value;

/// Namespace prefixes people type before an ID the field already names, as in PMID:21639808.
const REDUNDANT_PREFIXES: [&str; 2] = ["pmid:", "doi:"];

/// Decode one checked query and retain only fixed guidance and field identities.
///
/// An ID typed in another letter case, with surrounding spaces or with a redundant namespace,
/// or in an ontology's PURL spelling, such as nct04303780, RS113488022, PMID:21639808 or
/// MONDO_0005105, names the same record as its usual
/// spelling. When a value is refused, those spellings of each field the refusal names are tried
/// before refusing, so every way of writing the ID gets the same answer (1405).
pub(super) fn decode_query<T: CheckedQuery>(value: Value) -> Result<T, QueryInvalid> {
    let cause = match decode_once::<T>(value.clone()) {
        Ok(query) => return Ok(query),
        Err(cause) => cause,
    };
    let Value::Object(fields) = &value else {
        return Err(cause);
    };
    // A rule over several fields names each, such as a PMA number and its source.
    for field in cause.arguments() {
        let Some(typed) = fields.get(field.as_ref()) else {
            continue;
        };
        for respelled in respellings(typed) {
            let mut retry = fields.clone();
            retry.insert(field.to_string(), respelled);
            if let Ok(query) = decode_once::<T>(Value::Object(retry)) {
                return Ok(query);
            }
        }
    }
    Err(cause)
}

/// The other spellings of a refused text value, or of every text in a refused list.
fn respellings(typed: &Value) -> Vec<Value> {
    let forms: [fn(&str) -> String; 6] = [
        |text| text.trim().to_owned(),
        |text| text.trim().to_ascii_uppercase(),
        // dbSNP IDs and cytogenetic bands, such as 9p21.3, are the lower-case IDs; lowering any
        // other refused value could turn an ID the field refuses, such as NDA202155 in a widened
        // name search, into free text.
        |text| {
            let text = text.trim();
            let digits = text.get(2..).unwrap_or_default();
            let rsid = text
                .get(..2)
                .is_some_and(|rs| rs.eq_ignore_ascii_case("rs"))
                && !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit());
            let band = text.bytes().next().is_some_and(|b| b.is_ascii_digit())
                && text.bytes().any(|b| matches!(b, b'p' | b'q' | b'P' | b'Q'));
            if rsid || band {
                text.to_ascii_lowercase()
            } else {
                text.to_owned()
            }
        },
        |text| {
            let text = text.trim();
            REDUNDANT_PREFIXES
                .iter()
                .find(|prefix| {
                    text.get(..prefix.len())
                        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
                })
                .map_or_else(
                    || text.to_owned(),
                    |prefix| text.get(prefix.len()..).unwrap_or(text).trim().to_owned(),
                )
        },
        |text| obo_curie(text.trim()),
        |text| obo_curie(text.trim()).to_ascii_uppercase(),
    ];
    let respell = |value: &Value, form: fn(&str) -> String| match value {
        Value::String(text) => Some(Value::String(form(text))),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(|text| Value::String(form(text))))
            .collect::<Option<Vec<_>>>()
            .map(Value::Array),
        _ => None,
    };
    let mut values: Vec<Value> = Vec::new();
    for form in forms {
        if let Some(value) = respell(typed, form)
            && value != *typed
            && !values.contains(&value)
        {
            values.push(value);
        }
    }
    values
}

/// An ontology ID in its OBO PURL spelling, such as MONDO_0005105, Orphanet_586 or
/// HP_0001250, in its CURIE spelling; any other text unchanged. An ontology's local ID holds a
/// digit, so a name such as breast_cancer stays a name.
pub(crate) fn obo_curie(text: &str) -> String {
    match text.split_once('_') {
        Some((prefix, local))
            if !prefix.is_empty()
                && prefix.bytes().all(|b| b.is_ascii_alphabetic())
                && local.bytes().any(|b| b.is_ascii_digit())
                && local.bytes().all(|b| b.is_ascii_alphanumeric()) =>
        {
            format!("{prefix}:{local}")
        }
        _ => text.to_owned(),
    }
}

fn decode_once<T: CheckedQuery>(value: Value) -> Result<T, QueryInvalid> {
    let Value::Object(fields) = value else {
        return Err(QueryInvalid::default());
    };
    let message = T::USAGE_MESSAGE;
    T::from_fields(serde::de::value::MapAccessDeserializer::new(Fields {
        fields: fields.into_iter(),
        pending: None,
        invalid_field: T::invalid_field,
    }))
    .map_err(|cause| {
        if cause.message().is_none() {
            if let Some(message) = message {
                cause.with_message(message)
            } else {
                cause
            }
        } else {
            cause
        }
    })
}
struct Fields {
    fields: serde_json::map::IntoIter,
    pending: Option<(String, Value)>,
    invalid_field: fn(&str) -> QueryInvalid,
}
impl<'de> MapAccess<'de> for Fields {
    type Error = QueryInvalid;
    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        let Some((key, value)) = self.fields.next() else {
            return Ok(None);
        };
        self.pending = Some((key.clone(), value));
        seed.deserialize(key.into_deserializer()).map(Some)
    }
    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let (key, value) = self.pending.take().ok_or_else(QueryInvalid::default)?;
        seed.deserialize(value)
            .map_err(|_| (self.invalid_field)(&key))
    }
}
