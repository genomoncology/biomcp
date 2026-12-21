use super::{BundleRejection, Keys, Row, RowFormat};
use crate::BadReply;
use std::collections::BTreeSet;
#[derive(Default)]
pub(super) struct ParsedRows {
    pub rows: Vec<Parsed>,
    pub rejections: Vec<BundleRejection>,
}
impl std::ops::Deref for ParsedRows {
    type Target = [Parsed];
    fn deref(&self) -> &Self::Target {
        &self.rows
    }
}
impl ParsedRows {
    pub(super) fn reject(&mut self, row: usize, reason: &str) {
        self.rejections.push(BundleRejection {
            row: row as u64,
            reason: reason.into(),
        });
    }
    pub(super) fn admit<R: Row>(&mut self, value: serde_json::Value, row: usize) {
        let Ok(decoded) = serde_json::from_value::<R>(value.clone()) else {
            self.reject(row, "cannot decode row");
            return;
        };
        self.accept(value.to_string(), decoded.keys(), row);
    }
    pub(super) fn accept(&mut self, value: String, keys: Keys, row: usize) {
        if !keys.exact.iter().any(|(_, key)| !key.trim().is_empty())
            && !keys.words.iter().any(|key| super::query_word(key))
        {
            self.reject(row, "no usable query key");
            return;
        }
        self.rows.push(Parsed {
            number: row as u64,
            row: value,
            keys,
        });
    }
}
pub(super) struct Parsed {
    pub number: u64,
    pub row: String,
    pub keys: Keys,
}
pub(super) fn tsv<R: Row>(body: &[u8]) -> Result<ParsedRows, BadReply> {
    Ok(admit_lines::<R>(biomcp_decode::table::tsv(body)?))
}
/// Leading `#` lines are a banner; the last of them names the columns.
pub(super) fn commented_tsv<R: Row>(body: &[u8]) -> Result<ParsedRows, BadReply> {
    Ok(admit_lines::<R>(biomcp_decode::table::commented_tsv(body)?))
}
/// Admit each table line as one row, rejecting a line with the wrong number of cells.
fn admit_lines<R: Row>(lines: Vec<biomcp_decode::table::Line>) -> ParsedRows {
    let mut rows = ParsedRows::default();
    for line in lines {
        let Some(cells) = line.cells else {
            rows.reject(line.number, "wrong number of columns");
            continue;
        };
        let object: serde_json::Map<_, _> = cells
            .into_iter()
            .map(|(name, value)| (name, serde_json::Value::String(value)))
            .collect();
        rows.admit::<R>(serde_json::Value::Object(object), line.number);
    }
    rows
}

/// Check one set part's rows. `expired` stops a long check once the sync's time limit has
/// passed (1429); the caller reports that as the time limit, not as a bad reply.
pub(super) fn part_rows<R: Row>(
    body: &[u8],
    format: RowFormat,
    part: &str,
    expired: &dyn Fn() -> bool,
) -> Result<ParsedRows, BadReply> {
    let rows = match format {
        RowFormat::StreamedXml {
            max_bytes,
            max_decoded_bytes,
        } => super::streamed::rows::<R>(body, max_bytes, max_decoded_bytes, expired)?,
        _ => rows::<R>(body, format)?,
    };
    for (index, row) in rows.iter().enumerate() {
        if index % 4096 == 0 && expired() {
            return Err(BadReply);
        }
        let decoded: R = serde_json::from_str(&row.row).map_err(|_| BadReply)?;
        decoded.check_part(part)?;
    }
    Ok(rows)
}

pub(super) fn rows<R: Row>(body: &[u8], format: RowFormat) -> Result<ParsedRows, BadReply> {
    match format {
        RowFormat::Document { .. } => {
            let mut parsed = ParsedRows::default();
            for (index, row) in R::decode_document(body)?.into_iter().enumerate() {
                match serde_json::from_str::<R>(&row) {
                    Ok(decoded) => {
                        decoded.check_bundle(0)?;
                        parsed.accept(row, decoded.keys(), index + 2);
                    }
                    Err(_) => parsed.reject(index + 2, "cannot decode row"),
                }
            }
            Ok(parsed)
        }
        RowFormat::Json { rows, metadata } => json::<R>(body, rows, metadata),
        RowFormat::NativeTsv {
            gzip,
            max_decoded_bytes,
        } => super::native::rows::<R>(body, gzip, max_decoded_bytes),
        RowFormat::StreamedXml {
            max_bytes,
            max_decoded_bytes,
        } => super::streamed::rows::<R>(body, max_bytes, max_decoded_bytes, &|| false),
        RowFormat::Tsv => tsv::<R>(body),
        RowFormat::CommentedTsv => commented_tsv::<R>(body),
        RowFormat::Csv { banner_lines } => csv::<R>(body, banner_lines, false),
        RowFormat::NativeCsv { max_bytes } => {
            if max_bytes == 0
                || max_bytes > super::MAX_BUNDLE_BYTES
                || body.len() as u64 > max_bytes
            {
                return Err(BadReply);
            }
            csv::<R>(body, 0, true)
        }
    }
}
fn csv<R: Row>(body: &[u8], banner_lines: usize, native: bool) -> Result<ParsedRows, BadReply> {
    Ok(admit_lines::<R>(biomcp_decode::table::csv(
        body,
        banner_lines,
        native,
    )?))
}

fn json<R: Row>(body: &[u8], field: &str, metadata: &str) -> Result<ParsedRows, BadReply> {
    let document: serde_json::Value = serde_json::from_slice(body).map_err(|_| BadReply)?;
    let meta = document
        .get(metadata)
        .filter(|v| v.is_object())
        .ok_or(BadReply)?;
    let values = document
        .get(field)
        .and_then(serde_json::Value::as_array)
        .filter(|rows| !rows.is_empty())
        .ok_or(BadReply)?;
    let mut ids = BTreeSet::new();
    let mut parsed = ParsedRows::default();
    for (index, value) in values.iter().enumerate() {
        let Some(object) = value.as_object() else {
            parsed.reject(index + 1, "cannot decode row");
            continue;
        };
        let mut object = object.clone();
        if object.insert("_bundle_meta".into(), meta.clone()).is_some() {
            return Err(BadReply);
        }
        let value = serde_json::Value::Object(object);
        let Ok(decoded) = serde_json::from_value::<R>(value.clone()) else {
            parsed.reject(index + 1, "cannot decode row");
            continue;
        };
        decoded.check_bundle(values.len())?;
        let keys = decoded.keys();
        for (kind, id) in &keys.exact {
            if matches!(kind, super::KeyKind::Id) && !ids.insert(id.to_ascii_lowercase()) {
                return Err(BadReply);
            }
        }
        parsed.accept(value.to_string(), keys, index + 1);
    }
    if parsed.is_empty() {
        return Err(BadReply);
    }
    Ok(parsed)
}
