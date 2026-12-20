//! lopdf searches only 25 bytes before the final %%EOF. Linearized files can
//! reserve more space for the decimal offset. Validate the entire final suffix
//! before shortening it, keeping every object offset intact. Both readers get
//! the very same bytes. Never search past junk or fall back to an earlier table.
use super::lexer::{Read, integer};
use super::scan::Refusal::Irregular;
use super::xref::index;
use std::borrow::Cow;

pub(super) fn prepare(bytes: &[u8]) -> Read<(Cow<'_, [u8]>, u64)> {
    let end = bytes
        .iter()
        .rposition(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0c'))
        .map_or(0, |at| at + 1);
    let seek = end.saturating_sub(1024);
    let eof = bytes
        .get(seek..end)
        .and_then(|tail| tail.windows(5).rposition(|w| w == b"%%EOF"))
        .map(|at| seek + at)
        .filter(|at| *at > 25 && at + 5 == end)
        .ok_or(Irregular)?;
    let keyword = bytes
        .get(seek..eof)
        .and_then(|window| window.windows(9).rposition(|w| w == b"startxref"))
        .ok_or(Irregular)?
        + seek;
    let mut at = keyword + b"startxref".len();
    at += usize::from(bytes.get(at) == Some(&b' '));
    at = line_end(bytes, at)?;
    while bytes.get(at) == Some(&b' ') {
        at += 1;
    }
    let (start, mut at) = integer(bytes, at)?;
    while bytes.get(at) == Some(&b' ') {
        at += 1;
    }
    if line_end(bytes, at)? != eof || index(start)? >= keyword {
        return Err(Irregular);
    }
    if eof - keyword <= 25 {
        return Ok((Cow::Borrowed(bytes), start));
    }
    let mut normalized = bytes.get(..keyword).ok_or(Irregular)?.to_vec();
    normalized.extend(format!("startxref\n{start}\n%%EOF\n").bytes());
    Ok((Cow::Owned(normalized), start))
}

/// Past the end of line at `at`.
fn line_end(bytes: &[u8], at: usize) -> Read<usize> {
    match bytes.get(at..).unwrap_or_default() {
        [b'\r', b'\n', ..] => Ok(at + 2),
        [b'\n' | b'\r', ..] => Ok(at + 1),
        _ => Err(Irregular),
    }
}

/// Match lopdf's linearization probe, which uses a narrower header syntax
/// than the general PDF lexer. Only the start must lie inside the window.
pub(super) fn first_object(bytes: &[u8]) -> Option<usize> {
    fn space(byte: u8) -> bool {
        matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
    }
    fn field(bytes: &[u8], max_digits: usize, max: u64) -> Option<&[u8]> {
        let n = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if n == 0 || n > max_digits || !space(*bytes.get(n)?) {
            return None;
        }
        let value = bytes
            .iter()
            .take(n)
            .fold(0u64, |value, digit| value * 10 + u64::from(digit - b'0'));
        let tail = bytes.get(n..)?;
        (value <= max).then_some(tail.get(tail.iter().position(|b| !space(*b))?..)?)
    }
    bytes
        .windows(2)
        .take(1023)
        .enumerate()
        .find_map(|(i, pair)| {
            let [before, digit] = pair else { return None };
            if !space(*before) || !digit.is_ascii_digit() {
                return None;
            }
            let rest = field(bytes.get(i + 1..)?, 10, u64::from(u32::MAX))?;
            let rest = field(rest, 5, u64::from(u16::MAX))?.strip_prefix(b"obj")?;
            (!rest.first().is_some_and(u8::is_ascii_alphanumeric)).then_some(i + 1)
        })
}
