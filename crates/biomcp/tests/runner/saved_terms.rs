//! Which source replies the public repository may save as captured from the publisher.
//!
//! A source or field whose registered terms are licensed or noncommercial, and Orphadata, may
//! appear in saved replies only as synthetic replies marked in a README (the noncommercial-replies
//! ratchet). The help-example recorder uses the same rule to leave such replies unsaved.
use biomcp_types::{Source, Use};
use serde_json::Value;

/// Ian, 2026-11-16 (`sdlc/decisions/2026-11-16-review-follow-ups.md`, item 1): the public
/// Orphadata captures also require synthetic replies, though its terms are attribution.
const SYNTHETIC_ONLY: &[Source] = &[Source::Orphadata];

fn requires_synthetic(usage: Use) -> bool {
    matches!(usage, Use::Licensed | Use::Noncommercial)
}

/// Whether the source's own terms keep its captured replies out of the repository.
pub(crate) fn synthetic_source(source: &str) -> bool {
    Source::ALL.iter().any(|&known| {
        known.to_string() == source
            && (SYNTHETIC_ONLY.contains(&known)
                || biomcp_adapters::registry::terms(known)
                    .is_some_and(|terms| requires_synthetic(terms.usage)))
    })
}

/// Why a recording may be saved only as a synthetic reply: its source, or a licensed or
/// noncommercial field it carries.
pub(crate) fn synthetic_recording(record: &Value) -> Option<String> {
    let source = record.get("source").and_then(Value::as_str)?;
    if synthetic_source(source) {
        return Some(source.to_owned());
    }
    let exchanges = record.get("exchanges")?;
    biomcp_adapters::registry::components()
        .filter(|component| requires_synthetic(component.terms.usage))
        .find(|component| {
            component.source.to_string() == source
                && has_component(exchanges, component.source, component.name)
        })
        .map(|component| format!("{source} field {}", component.name))
}

fn has_component(exchanges: &Value, source: Source, name: &str) -> bool {
    if source != Source::MyDisease {
        return has_key(exchanges, name);
    }
    // MyDisease components are document fields. MONDO's xrefs can name OMIM IDs
    // under `mondo.xrefs.omim` without carrying the licensed `omim` component.
    exchanges
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|exchange| exchange.pointer("/body/value"))
        .any(|body| {
            body.get(name).is_some()
                || body
                    .as_array()
                    .or_else(|| body.get("hits").and_then(Value::as_array))
                    .is_some_and(|rows| rows.iter().any(|row| row.get(name).is_some()))
        })
}

fn has_key(value: &Value, name: &str) -> bool {
    match value {
        Value::Object(map) => map
            .iter()
            .any(|(key, item)| key == name || has_key(item, name)),
        Value::Array(items) => items.iter().any(|item| has_key(item, name)),
        _ => false,
    }
}
