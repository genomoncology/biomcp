//! Native quoted TSV has required empty cells and an independent decoded bound.
use super::{
    Row,
    parse::{Decoded, Keep},
    streamed::Bounded,
};
use crate::BadReply;
use std::{collections::BTreeSet, io::Read};
const MAX_DECODED_BYTES: u64 = 256 * 1024 * 1024;

/// Hand over each row as it is read, so the text is never held whole.
pub(super) fn rows<R: Row>(
    body: impl Read,
    gzip: bool,
    limit: u64,
    expired: &dyn Fn() -> bool,
    keep: &mut Keep<'_, R>,
) -> Result<(), BadReply> {
    if limit == 0 || limit > MAX_DECODED_BYTES {
        return Err(BadReply);
    }
    let plain: Box<dyn Read + '_> = if gzip {
        Box::new(flate2::read::MultiGzDecoder::new(body))
    } else {
        Box::new(body)
    };
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(Text {
            inner: Bounded::new(plain, limit, expired),
            quotes: Quotes::default(),
            cut: Vec::new(),
        });
    let names = reader.headers().map_err(|_| BadReply)?.clone();
    let unique: BTreeSet<_> = names.iter().collect();
    if names.is_empty() || names.iter().any(str::is_empty) || unique.len() != names.len() {
        return Err(BadReply);
    }
    for (index, record) in reader.records().enumerate() {
        let number = index + 2;
        let record = match record {
            Ok(record) => record,
            Err(error) if matches!(error.kind(), csv::ErrorKind::UnequalLengths { .. }) => {
                keep(Decoded::Rejected(number, "wrong number of columns"))?;
                continue;
            }
            Err(_) => return Err(BadReply),
        };
        let object: serde_json::Map<_, _> = names
            .iter()
            .zip(record.iter())
            .map(|(key, value)| (key.to_owned(), value.into()))
            .collect();
        let value = serde_json::Value::Object(object);
        let Ok(decoded) = serde_json::from_value::<R>(value.clone()) else {
            keep(Decoded::Rejected(number, "cannot decode row"))?;
            continue;
        };
        decoded.check_bundle(0)?;
        keep(Decoded::Row(number, value.to_string(), decoded))?;
    }
    Ok(())
}

/// Passes text on as it is read, refusing invalid UTF-8 and misplaced quotes.
struct Text<R> {
    inner: R,
    quotes: Quotes,
    /// The start of a character that the last read cut in two.
    cut: Vec<u8>,
}
impl<R: Read> Read for Text<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let bad = || std::io::Error::other("not quoted text");
        if buf.is_empty() {
            return Ok(0);
        }
        let n = self.inner.read(buf)?;
        if n == 0 {
            return if self.quotes.quoted || !self.cut.is_empty() {
                Err(bad())
            } else {
                Ok(0)
            };
        }
        let bytes = buf.get(..n).ok_or_else(bad)?;
        self.quotes.check(bytes).map_err(|_| bad())?;
        self.cut.extend_from_slice(bytes);
        let whole = match std::str::from_utf8(&self.cut) {
            Ok(text) => text.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => return Err(bad()),
        };
        self.cut.drain(..whole);
        Ok(n)
    }
}

// The publisher may use literal quotes inside unquoted fields. A quoted field,
// however, must close and may be followed only by its delimiter or record end.
struct Quotes {
    start: bool,
    quoted: bool,
    closed: bool,
}
impl Default for Quotes {
    fn default() -> Self {
        Self {
            start: true,
            quoted: false,
            closed: false,
        }
    }
}
impl Quotes {
    fn check(&mut self, bytes: &[u8]) -> Result<(), BadReply> {
        for byte in bytes {
            if self.quoted {
                if *byte == b'"' {
                    self.quoted = false;
                    self.closed = true;
                }
            } else if self.closed {
                match byte {
                    b'"' => {
                        self.quoted = true;
                        self.closed = false;
                    }
                    b'\t' | b'\r' | b'\n' => {
                        self.start = true;
                        self.closed = false;
                    }
                    _ => return Err(BadReply),
                }
            } else if self.start && *byte == b'"' {
                self.quoted = true;
                self.start = false;
            } else {
                self.start = matches!(byte, b'\t' | b'\r' | b'\n');
            }
        }
        Ok(())
    }
}
