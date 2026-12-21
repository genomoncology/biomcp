//! Borrow protobuf fields before allocating provider messages.
use super::preflight;
use biomcp_decode::BadReply;
pub(super) fn fields<'a>(
    mut bytes: &'a [u8],
    mut visit: impl FnMut(u64, &'a [u8]) -> Result<(), BadReply>,
) -> Result<(), BadReply> {
    while !bytes.is_empty() {
        let key = preflight::varint(&mut bytes).map_err(|_| BadReply)?;
        if key & 7 != 2 {
            return Err(BadReply);
        }
        let value = preflight::length(&mut bytes).map_err(|_| BadReply)?;
        visit(key >> 3, value)?;
    }
    Ok(())
}
pub(super) fn single(bytes: &[u8]) -> Result<(u64, &[u8]), BadReply> {
    let mut found = None;
    fields(bytes, |tag, value| {
        if found.is_some() {
            return Err(BadReply);
        }
        found = Some((tag, value));
        Ok(())
    })?;
    found.ok_or(BadReply)
}
