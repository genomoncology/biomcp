//! FDA PDF metadata fields are inventoried against the embedded text reader.
use super::{Check, verify};
use biomcp_adapters::pdf;
use biomcp_fetch::SourceSpec;
use lopdf::Document;
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

#[expect(
    clippy::disallowed_methods,
    reason = "Read retained FDA binary replay fixtures"
)]
pub(super) fn check(spec: &SourceSpec, recording: &str, expected: &str) -> Check {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(recording);
    let envelope: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let url = envelope
        .get("url")
        .and_then(Value::as_str)
        .ok_or("PDF URL missing")?;
    if !url
        .strip_prefix(spec.base)
        .is_some_and(|path| path.starts_with('/'))
    {
        return Err("recorded document URL does not match the FDA request specification".into());
    }
    let sidecar = envelope
        .pointer("/exchanges/0/body/value")
        .and_then(Value::as_str)
        .ok_or("PDF sidecar missing")?;
    let bytes = fs::read(path.with_file_name(sidecar))?;
    let read = read_document(&bytes)?;
    if read.text.as_str().trim().is_empty() {
        return Err("recorded FDA PDF has no text".into());
    }
    let baseline = format!("{read:?}");
    let mut document = Document::load_mem(&bytes)?;
    let mut rewritten = Vec::new();
    document.save_to(&mut rewritten)?;
    if format!("{:?}", read_document(&rewritten)?) != baseline {
        return Err("resaving the PDF changed its projected text".into());
    }
    let id = document.trailer.get(b"Info")?.as_reference()?;
    let fields = document.get_dictionary(id)?.iter();
    let mut dropped = BTreeSet::new();
    for (key, _) in fields {
        let mut edited = document.clone();
        edited.get_object_mut(id)?.as_dict_mut()?.remove(key);
        let mut bytes = Vec::new();
        edited.save_to(&mut bytes)?;
        if read_document(&bytes).is_ok_and(|value| format!("{value:?}") == baseline) {
            dropped.insert(format!("/Info/{}", std::str::from_utf8(key)?));
        }
    }
    verify(recording, expected, &dropped)
}

fn read_document(bytes: &[u8]) -> Check<pdf::Embedded> {
    pdf::embedded(bytes, pdf::MAX_PAGES, &|| false)
        .map_err(|reason| format!("PDF reader refused the document: {reason:?}").into())
}
