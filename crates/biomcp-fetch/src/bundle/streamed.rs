//! Gzip XML parts read once as a stream; only rows the source emits are kept.
use super::{
    MAX_STREAMED_BYTES, MAX_STREAMED_DECODED_BYTES, Row,
    parse::{Decoded, Keep},
};
use crate::BadReply;
use std::io::{BufReader, Read};

/// Counts decoded bytes so a part over its bound fails instead of being read further, and
/// stops reading once the sync's time limit has passed (1429).
pub(super) struct Bounded<'a, R> {
    inner: R,
    left: u64,
    over: bool,
    expired: &'a dyn Fn() -> bool,
}
impl<'a, R> Bounded<'a, R> {
    pub(super) fn new(inner: R, limit: u64, expired: &'a dyn Fn() -> bool) -> Self {
        Self {
            inner,
            left: limit,
            over: false,
            expired,
        }
    }
}
impl<R: Read> Read for Bounded<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if (self.expired)() {
            return Err(std::io::Error::other("time limit"));
        }
        if self.left == 0 {
            // One probe byte tells an exact-size body from an oversized one.
            let n = self.inner.read(&mut [0_u8; 1])?;
            self.over |= n > 0;
            return if n > 0 {
                Err(std::io::Error::other("decoded limit"))
            } else {
                Ok(0)
            };
        }
        let want = buf
            .len()
            .min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let n = self.inner.read(buf.get_mut(..want).unwrap_or_default())?;
        self.left -= n as u64;
        Ok(n)
    }
}

pub(super) fn rows<R: Row>(
    body: impl Read,
    bytes: u64,
    (max_bytes, max_decoded_bytes): (u64, u64),
    expired: &dyn Fn() -> bool,
    keep: &mut Keep<'_, R>,
) -> Result<(), BadReply> {
    if max_bytes == 0
        || max_bytes > MAX_STREAMED_BYTES
        || max_decoded_bytes == 0
        || max_decoded_bytes > MAX_STREAMED_DECODED_BYTES
        || bytes > max_bytes
    {
        return Err(BadReply);
    }
    let mut xml = BufReader::new(Bounded::new(
        flate2::read::MultiGzDecoder::new(body),
        max_decoded_bytes,
        expired,
    ));
    let mut index = 0_usize;
    let mut failed = false;
    let mut emit = |row: Option<String>| {
        index += 1;
        if failed {
            return;
        }
        let row = match row {
            None => Decoded::Rejected(index, "cannot decode element"),
            Some(row) => match serde_json::from_str::<R>(&row) {
                Ok(decoded) if decoded.check_bundle(0).is_ok() => Decoded::Row(index, row, decoded),
                Ok(_) => {
                    failed = true;
                    return;
                }
                Err(_) => Decoded::Rejected(index, "cannot decode row"),
            },
        };
        failed = keep(row).is_err();
    };
    let streamed = R::stream_xml(&mut xml, &mut emit);
    if streamed.is_err() || failed || xml.get_ref().over {
        return Err(BadReply);
    }
    Ok(())
}
