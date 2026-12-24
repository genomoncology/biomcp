use super::{BundleRejection, Keys, Row, RowFormat};
use crate::{BadReply, CacheError};
use std::{collections::BTreeSet, io::Read};

/// One source row as a decoder reads it, with its logical row number.
pub(super) enum Decoded<R> {
    /// The row as stored JSON, and decoded.
    Row(usize, String, R),
    Rejected(usize, &'static str),
}
/// Takes each row as it is decoded; an error stops the decoder.
pub(super) type Keep<'a, R> = dyn FnMut(Decoded<R>) -> Result<(), BadReply> + 'a;
/// Why one set part's rows were not all staged.
pub(super) enum PartError {
    BadReply,
    Local(CacheError),
}
impl From<BadReply> for PartError {
    fn from(_: BadReply) -> Self {
        Self::BadReply
    }
}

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
    /// Keep a row that a query can find, or reject it. Says whether it was kept.
    pub(super) fn accept(&mut self, value: String, keys: Keys, row: usize) -> bool {
        if !keys.exact.iter().any(|(_, key)| !key.trim().is_empty())
            && !keys.words.iter().any(|key| super::query_word(key))
        {
            self.reject(row, "no usable query key");
            return false;
        }
        self.rows.push(Parsed {
            number: row as u64,
            row: value,
            keys,
        });
        true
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

/// Check one set part's rows and hand them to `stage` in batches, so a large part's rows are never
/// held together. Return the rejected ones. `expired` stops a long check once the sync's time
/// limit has passed (1429); the caller reports that as the time limit, not as a bad reply.
pub(super) fn part_rows<R: Row>(
    body: &mut dyn Read,
    bytes: u64,
    format: RowFormat,
    part: &str,
    expired: &dyn Fn() -> bool,
    stage: &mut dyn FnMut(Vec<Parsed>) -> Result<(), CacheError>,
) -> Result<Vec<BundleRejection>, PartError> {
    let mut parsed = ParsedRows::default();
    let mut local = None;
    let mut refused = Vec::new();
    let mut keep = |row: Decoded<R>| {
        match row {
            Decoded::Rejected(number, reason) => parsed.reject(number, reason),
            Decoded::Row(number, json, row) => {
                if parsed.accept(json, row.keys(), number) {
                    row.check_part(part)?;
                }
            }
        }
        if parsed.rows.len() >= super::publish::BATCH_ROWS {
            stage(std::mem::take(&mut parsed.rows)).map_err(|error| {
                local = Some(error);
                BadReply
            })?;
        }
        Ok(())
    };
    let read = match format {
        RowFormat::StreamedXml {
            max_bytes,
            max_decoded_bytes,
        } => super::streamed::rows::<R>(
            body,
            bytes,
            (max_bytes, max_decoded_bytes),
            expired,
            &mut keep,
        ),
        RowFormat::NativeTsv {
            gzip,
            max_decoded_bytes,
        } => super::native::rows::<R>(body, gzip, max_decoded_bytes, expired, &mut keep),
        // Every other format is small and decoded whole.
        _ => {
            let mut whole = Vec::new();
            body.read_to_end(&mut whole)
                .map_err(|_| PartError::Local(CacheError::Filesystem))?;
            let whole = rows::<R>(&whole, format)?;
            refused = whole.rejections;
            whole.rows.into_iter().try_for_each(|row| {
                let decoded: R = serde_json::from_str(&row.row).map_err(|_| BadReply)?;
                keep(Decoded::Row(row.number as usize, row.row, decoded))
            })
        }
    };
    if let Some(error) = local {
        return Err(PartError::Local(error));
    }
    read?;
    stage(parsed.rows).map_err(PartError::Local)?;
    refused.append(&mut parsed.rejections);
    Ok(refused)
}

/// Decode every row of a single published bundle.
fn collect<R: Row>(
    decode: impl FnOnce(&mut Keep<'_, R>) -> Result<(), BadReply>,
) -> Result<ParsedRows, BadReply> {
    let mut parsed = ParsedRows::default();
    decode(&mut |row| {
        match row {
            Decoded::Rejected(number, reason) => parsed.reject(number, reason),
            Decoded::Row(number, json, row) => {
                parsed.accept(json, row.keys(), number);
            }
        }
        Ok(())
    })?;
    Ok(parsed)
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
        } => {
            collect(|keep| super::native::rows::<R>(body, gzip, max_decoded_bytes, &|| false, keep))
        }
        RowFormat::StreamedXml {
            max_bytes,
            max_decoded_bytes,
        } => collect(|keep| {
            let limits = (max_bytes, max_decoded_bytes);
            super::streamed::rows::<R>(body, body.len() as u64, limits, &|| false, keep)
        }),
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
