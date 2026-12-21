//! The cross-reference sections lopdf follows when it loads a document strictly, read from the
//! raw bytes so every object it will parse is known before it parses any (PDF 32000-1 §7.5.4,
//! §7.5.6 and §7.5.8).
//!
//! The sections are found as lopdf finds them: from the last `startxref` near the end, then
//! each trailer's `/Prev` and `/XRefStm`. Every in-use entry of every section is kept, so the
//! table read here holds every offset lopdf will parse and possibly more. A section that does
//! not read refuses the document as irregular; more than [`SECTIONS`] sections or [`ENTRIES`]
//! entries, or a cross-reference stream over its limit, as too large.

use super::fonts::entry;
use super::lexer::{Read, integer, skip_space};
use super::scan::Refusal::{Irregular, TooLarge, Unsupported};
use lopdf::{Dictionary, Object, Stream};
use std::collections::{BTreeMap, BTreeSet};

/// Most cross-reference sections a document may have; the FDA corpus has at most five.
pub(super) const SECTIONS: usize = 32;
/// Most entries all sections may hold together.
pub(super) const ENTRIES: usize = 1 << 20;
/// Most bytes a section dictionary may take.
const DICTIONARY: usize = 64 << 10;

/// The in-use entries of every section, as number, generation and offset, the bytes their
/// cross-reference streams expanded to, and the objects any section places in object streams.
#[derive(Default)]
pub(super) struct Table {
    pub(super) entries: Vec<(u64, u64, usize)>,
    pub(super) expanded: usize,
    /// Every object number any cross-reference stream lists as held in an object stream.
    pub(super) compressed: BTreeMap<u64, Option<(u64, usize)>>,
    pub(super) encryption: Option<lopdf::EncryptionState>,
    pub(super) containers: BTreeSet<u64>,
    /// Numbers freed by a section at least as new as any that defines them.
    pub(super) unavailable: BTreeSet<u64>,
    /// Numbers the sections read so far define, and those the current one frees and defines.
    newer: BTreeSet<u64>,
    freed: Vec<u64>,
    defined: Vec<u64>,
    rows: usize,
}

impl Table {
    /// An older free entry cannot hide what a newer section defines.
    fn settle(&mut self) {
        let newer = &self.newer;
        self.unavailable.extend(
            self.freed
                .drain(..)
                .filter(|number| !newer.contains(number)),
        );
        self.newer.extend(self.defined.drain(..));
    }
}

/// A non-negative integer object.
pub(super) fn whole(object: Option<&Object>) -> Read<u64> {
    match object {
        Some(Object::Integer(value)) => u64::try_from(*value).map_err(|_| Irregular),
        _ => Err(Irregular),
    }
}

/// A count or offset as an index into memory.
pub(super) fn index(value: u64) -> Read<usize> {
    usize::try_from(value).map_err(|_| Irregular)
}

/// Every section of the document.
pub(super) fn read(bytes: &[u8], stream_limit: usize, start: u64) -> Read<Table> {
    let mut table = Table::default();
    let mut protected = None;
    let (mut queue, mut seen) = (vec![(start, false)], BTreeSet::new());
    while let Some((offset, hybrid)) = queue.pop() {
        let offset = index(offset)?;
        if !seen.insert((offset, hybrid)) {
            continue;
        }
        if seen.len() > SECTIONS {
            return Err(TooLarge);
        }
        let trailer = section(bytes, offset, stream_limit, &mut table)?;
        table.settle();
        if seen.len() == 1 && trailer.has(b"Encrypt") {
            protected = Some(trailer.clone());
        }
        // lopdf follows nothing from a section that /XRefStm names.
        if hybrid {
            continue;
        }
        // The last one queued is read next, so a hybrid section comes before older ones.
        for (key, hybrid) in [(b"Prev".as_slice(), false), (b"XRefStm", true)] {
            if let Some(next) = entry(&trailer, key) {
                queue.push((whole(Some(next))?, hybrid));
            }
        }
    }
    if let Some(trailer) = protected {
        table.encryption = Some(encryption(bytes, &table, trailer)?);
    }
    Ok(table)
}

/// Use lopdf's empty-password handling on the bounded security dictionary
/// alone. Object streams must be measured after decryption.
fn encryption(bytes: &[u8], table: &Table, trailer: Dictionary) -> Read<lopdf::EncryptionState> {
    let Some(Object::Reference(id)) = entry(&trailer, b"Encrypt") else {
        return Err(Unsupported);
    };
    let id = *id;
    let number = u64::from(id.0);
    let mut offsets = table.entries.iter().filter(|row| row.0 == number);
    let &(_, generation, offset) = offsets.next().ok_or(Unsupported)?;
    if generation != u64::from(id.1)
        || offsets.any(|row| row.1 != generation || row.2 != offset)
        || table.unavailable.contains(&number)
        || table.compressed.contains_key(&number)
    {
        return Err(Unsupported);
    }
    let (_, _, body) = super::lexer::header(bytes, offset)?;
    let (security, _) = small_dictionary(bytes, body)?;
    let mut document = lopdf::Document::new();
    document.trailer = trailer;
    document.objects.insert(id, Object::Dictionary(security));
    document
        .authenticate_password("")
        .map_err(|_| Unsupported)?;
    lopdf::EncryptionState::decode(&document, b"").map_err(|_| Unsupported)
}

/// The section at `offset`, its entries added to `table`, and its trailer dictionary.
fn section(bytes: &[u8], offset: usize, limit: usize, table: &mut Table) -> Read<Dictionary> {
    let at = skip_space(bytes, offset);
    if bytes.get(at..).unwrap_or_default().starts_with(b"xref") {
        return classic(bytes, at + 4, table);
    }
    let (_, _, at) = super::lexer::header(bytes, at)?;
    let (dictionary, at) = small_dictionary(bytes, at)?;
    let length = index(whole(entry(&dictionary, b"Length"))?)?;
    let start = payload(bytes, at).ok_or(Irregular)?;
    let end = start.checked_add(length).ok_or(Irregular)?;
    let content = bytes.get(start..end).ok_or(Irregular)?.to_vec();
    let expanded = super::scan::expand(
        Stream::new(dictionary.clone(), content),
        limit,
        &mut table.expanded,
    )?;
    stream_entries(&dictionary, &expanded, table)?;
    Ok(dictionary)
}

/// A dictionary at `from` no longer than [`DICTIONARY`] bytes, and where it ends.
pub(super) fn small_dictionary(bytes: &[u8], from: usize) -> Read<(Dictionary, usize)> {
    let (end, _) = super::lexer::measure(bytes, from)?;
    if end.saturating_sub(from) > DICTIONARY {
        return Err(super::scan::Refusal::Unsupported);
    }
    // lopdf exposes its dictionary parser through content operands. Append
    // one operator and require exactly one dictionary. This also gives us
    // lopdf's last-key-wins semantics, name escapes and binary strings.
    let mut input = bytes
        .get(skip_space(bytes, from)..end)
        .ok_or(Irregular)?
        .to_vec();
    input.extend(b" Q");
    let mut parsed = lopdf::content::Content::decode_strict(&input).map_err(|_| Irregular)?;
    let [operation] = parsed.operations.as_mut_slice() else {
        return Err(Irregular);
    };
    match operation.operands.pop() {
        Some(Object::Dictionary(dictionary))
            if operation.operands.is_empty() && operation.operator == "Q" =>
        {
            Ok((dictionary, end))
        }
        _ => Err(Irregular),
    }
}

/// Where a stream's data starts, after the `stream` keyword and its end of line that follow a
/// dictionary ending at `from`; `None` when no stream follows.
pub(super) fn payload(bytes: &[u8], from: usize) -> Option<usize> {
    let at = skip_space(bytes, from);
    if !bytes.get(at..)?.starts_with(b"stream") {
        return None;
    }
    let mut at = at + b"stream".len();
    while matches!(bytes.get(at), Some(b' ' | b'\t')) {
        at += 1;
    }
    match bytes.get(at..)? {
        [b'\r', b'\n', ..] => Some(at + 2),
        [b'\n' | b'\r', ..] => Some(at + 1),
        _ => None,
    }
}

/// A classic table's subsections from `from` up to its trailer.
fn classic(bytes: &[u8], from: usize, table: &mut Table) -> Read<Dictionary> {
    let mut at = from;
    loop {
        at = skip_space(bytes, at);
        if bytes.get(at..).unwrap_or_default().starts_with(b"trailer") {
            return small_dictionary(bytes, at + b"trailer".len()).map(|(trailer, _)| trailer);
        }
        let (first, next) = integer(bytes, at)?;
        let (count, next) = integer(bytes, skip_space(bytes, next))?;
        at = next;
        for number in first..first.checked_add(count).ok_or(Irregular)? {
            let (offset, next) = integer(bytes, skip_space(bytes, at))?;
            let (generation, next) = integer(bytes, skip_space(bytes, next))?;
            let kind = skip_space(bytes, next);
            match bytes.get(kind) {
                Some(b'n') => {
                    table.entries.push((number, generation, index(offset)?));
                    table.defined.push(number);
                }
                Some(b'f') => table.freed.push(number),
                _ => return Err(Irregular),
            }
            at = kind + 1;
            table.rows += 1;
            if table.rows > ENTRIES {
                return Err(TooLarge);
            }
        }
    }
}

/// The entries of a cross-reference stream (PDF 32000-1 §7.5.8.3).
fn stream_entries(dictionary: &Dictionary, content: &[u8], table: &mut Table) -> Read<()> {
    let integers = |key: &[u8]| -> Option<Read<Vec<u64>>> {
        match entry(dictionary, key)? {
            Object::Array(items) => Some(items.iter().map(|item| whole(Some(item))).collect()),
            _ => Some(Err(Irregular)),
        }
    };
    let widths = integers(b"W").ok_or(Irregular)??;
    let [kind, second, third] = widths.as_slice() else {
        return Err(Irregular);
    };
    let widths = [index(*kind)?, index(*second)?, index(*third)?];
    if widths.iter().any(|width| *width > 8) || widths.iter().sum::<usize>() == 0 {
        return Err(Irregular);
    }
    let size = whole(entry(dictionary, b"Size"))?;
    let ranges = integers(b"Index").unwrap_or_else(|| Ok(vec![0, size]))?;
    let mut rows = content.chunks_exact(widths.iter().sum());
    for pair in ranges.chunks_exact(2) {
        let [first, count] = pair else {
            return Err(Irregular);
        };
        for number in *first..first.checked_add(*count).ok_or(Irregular)? {
            let Some(row) = rows.next() else {
                return Err(Irregular);
            };
            let field = |from: usize, width: usize| {
                row.get(from..from + width)
                    .unwrap_or_default()
                    .iter()
                    .fold(0u64, |value, byte| value << 8 | u64::from(*byte))
            };
            let kind = if widths[0] == 0 {
                1
            } else {
                field(0, widths[0])
            };
            let second = field(widths[0], widths[1]);
            let third = field(widths[0] + widths[1], widths[2]);
            // lopdf accumulates fields in u32 and narrows generations and slots to u16.
            if kind > u64::from(u32::MAX)
                || second > u64::from(u32::MAX)
                || third > u64::from(u16::MAX)
            {
                return Err(Irregular);
            }
            if kind == 1 {
                table.entries.push((number, third, index(second)?));
            } else if kind == 2 {
                table.containers.insert(second);
                let location = Some((second, index(third)?));
                let previous = table.compressed.entry(number).or_insert(location);
                if *previous != location {
                    *previous = None;
                }
            }
            if matches!(kind, 1 | 2) {
                table.defined.push(number);
            } else {
                table.freed.push(number);
            }
            table.rows += 1;
            if table.rows > ENTRIES {
                return Err(TooLarge);
            }
        }
    }
    Ok(())
}
