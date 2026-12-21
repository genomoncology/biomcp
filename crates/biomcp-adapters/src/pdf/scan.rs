//! What lopdf builds while it loads a document, measured on the raw bytes before it loads.
//!
//! lopdf parses every object the cross-reference sections list, at the offset listed, and
//! expands every object stream with every object its index lists, keeping them all; nothing
//! interrupts a load. It does not check that entries point at distinct objects: 200 entries at
//! one 4 MB array took 17 s and 50 GB, and an object stream whose index lists one array 100
//! times took 3 GB from 1,271 bytes (1068). So before loading, [`loadable`] reads every section
//! (see [`super::xref`]) and measures every object listed: each must end before the next listed
//! offset, a stream's data must run exactly its `/Length`, and an object stream's index must
//! list its objects in order, each ending before the next. The first object is counted again for linearization, and
//! the document is refused when it holds more than [`OBJECTS`] objects, counting those inside
//! arrays and dictionaries, or its object and cross-reference streams expand past
//! [`LOAD_BYTES`] together. The load is strict, so lopdf repairs nothing: a repair reads
//! offsets not measured here. All 164 FDA labels and letters read on 2026-11-19 load strictly
//! as they load leniently, and read the same text.

use super::fonts::entry;
use super::lengths::{Lengths, stream_end};
use super::lexer::{Read, header, measure, skip_space};
use super::xref::{index, payload, small_dictionary, whole};
use Refusal::{Expired, Irregular, TooLarge};
use lopdf::{Dictionary, Object, Stream};
use std::borrow::Cow;

/// Most bytes one object or cross-reference stream may expand to while loading.
pub(super) const LOAD_STREAM_BYTES: usize = 1 << 20;
/// Most bytes all object and cross-reference streams may expand to together.
pub(super) const LOAD_BYTES: usize = 16 << 20;
/// Most objects a document may hold, those inside arrays and dictionaries included; lopdf
/// peaked at 604 MB for 1,040,000 empty arrays (about 580 bytes each).
/// The most in one FDA document was 588,311.
pub(super) const OBJECTS: usize = 1 << 20;

/// Why a document is not loaded.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// It holds more than the bounds allow.
    TooLarge,
    /// Its objects overlap or its sections do not read, so lopdf's work cannot be measured.
    Irregular,
    /// A format outside the supported subset.
    Unsupported,
    /// The time limit passed while measuring.
    Expired,
}

/// Objects measured between checks of the time limit.
const CHECK_EVERY: usize = 1024;

/// Whether lopdf may load `bytes` within the bounds; `expired` stops the measuring.
pub(super) fn loadable<'a>(input: &'a [u8], expired: &dyn Fn() -> bool) -> Read<Cow<'a, [u8]>> {
    let prepared = super::trailer::prepare(input)?;
    let bytes = prepared.0.as_ref();
    let table = super::xref::read(bytes, LOAD_STREAM_BYTES, prepared.1)?;
    let mut lengths = Lengths::new(&table);
    let mut listed: Vec<_> = table.entries.iter().map(|&(n, g, at)| (at, n, g)).collect();
    listed.sort_unstable();
    listed.dedup();
    let mut measured = Measured {
        objects: listed.len(),
        expanded: table.expanded,
    };
    // read_linearization parses this object separately, listed or not.
    if let Some(offset) = super::trailer::first_object(bytes) {
        let next = listed
            .iter()
            .find(|row| row.0 > offset)
            .map_or(bytes.len(), |row| row.0);
        indirect(bytes, offset, None, next, &mut lengths, &mut measured)?;
    }
    for (index, &(offset, number, generation)) in listed.iter().enumerate() {
        if index.is_multiple_of(CHECK_EVERY) && expired() {
            return Err(Expired);
        }
        let next = listed.get(index + 1).map_or(bytes.len(), |row| row.0);
        indirect(
            bytes,
            offset,
            Some((number, generation)),
            next,
            &mut lengths,
            &mut measured,
        )?;
        if measured.objects > OBJECTS || measured.expanded > LOAD_BYTES {
            return Err(TooLarge);
        }
    }
    lengths.finish(bytes, &mut measured)?;
    if measured.objects > OBJECTS || measured.expanded > LOAD_BYTES {
        return Err(TooLarge);
    }
    Ok(prepared.0)
}

/// What the objects measured so far hold.
pub(super) struct Measured {
    pub(super) objects: usize,
    pub(super) expanded: usize,
}

/// Measure the indirect object and any stream within its own span.
fn indirect(
    bytes: &[u8],
    offset: usize,
    expected: Option<(u64, u64)>,
    next: usize,
    lengths: &mut Lengths<'_>,
    measured: &mut Measured,
) -> Read<()> {
    let span = bytes.get(..next).ok_or(Irregular)?;
    let (number, generation, body) = header(span, offset)?;
    if expected.is_some_and(|id| id != (number, generation)) {
        return Err(Irregular);
    }
    // An encrypted load retains the raw bytes through the first endobj.
    // Requiring that marker in this span bounds all copies by the input size.
    if lengths.table.encryption.is_some()
        && !span
            .get(body..)
            .ok_or(Irregular)?
            .windows(6)
            .any(|w| w == b"endobj")
    {
        return Err(Irregular);
    }
    let (end, count) = measure(span, body)?;
    measured.objects = measured.objects.saturating_add(count);
    let starts_dictionary = bytes
        .get(skip_space(bytes, body)..)
        .is_some_and(|rest| rest.starts_with(b"<<"));
    let Some(data) = payload(bytes, end).filter(|_| starts_dictionary) else {
        return Ok(());
    };
    let (dictionary, _) = small_dictionary(bytes, body)?;
    let container = dictionary.has_type(b"ObjStm") || lengths.table.containers.contains(&number);
    let Some(length) = lengths.of(bytes, &dictionary, data, next)? else {
        return if container { Err(Irregular) } else { Ok(()) };
    };
    let end = stream_end(bytes, data, length)?;
    if end > next {
        return Err(Irregular);
    }
    if expected.is_some() && container {
        if generation != 0 {
            return Err(Irregular);
        }
        let raw = bytes.get(data..data + length).ok_or(Irregular)?;
        object_stream(dictionary, raw.to_vec(), measured, number, lengths)?;
    }
    Ok(())
}

/// Check an object stream's index and count its objects (PDF 32000-1 §7.5.7).
fn object_stream(
    dictionary: Dictionary,
    raw: Vec<u8>,
    measured: &mut Measured,
    container: u64,
    lengths: &mut Lengths<'_>,
) -> Read<()> {
    let before = measured.objects;
    let count = index(whole(entry(&dictionary, b"N"))?)?;
    let first = index(whole(entry(&dictionary, b"First"))?)?;
    let previous_bytes = measured.expanded;
    let mut stream = Object::Stream(Stream::new(dictionary, raw));
    if let Some(state) = &lengths.table.encryption {
        let id = (u32::try_from(container).map_err(|_| Irregular)?, 0);
        lopdf::encryption::decrypt_object(state, id, &mut stream)
            .map_err(|_| Refusal::Unsupported)?;
    }
    let Object::Stream(stream) = stream else {
        return Err(Irregular);
    };
    let content = expand(stream, LOAD_STREAM_BYTES, &mut measured.expanded)?;
    let listing = content.get(..first).ok_or(Irregular)?;
    // Match lopdf's line comments and whitespace splitting exactly. In
    // particular a NUL must not change the pairing of numbers and offsets.
    let mut tokens = std::str::from_utf8(listing)
        .map_err(|_| Irregular)?
        .split(['\r', '\n'])
        .flat_map(|line| {
            line.split('%')
                .next()
                .unwrap_or_default()
                .split_whitespace()
        });
    let mut starts = Vec::new();
    let mut previous = None;
    while let Some(token) = tokens.next() {
        let number = token.parse::<u32>().map_err(|_| Irregular)?;
        let offset = tokens
            .next()
            .ok_or(Irregular)?
            .parse::<u32>()
            .map_err(|_| Irregular)?;
        if previous.is_some_and(|previous| offset <= previous) {
            return Err(Irregular);
        }
        previous = Some(offset);
        starts.push((
            u64::from(number),
            first.checked_add(offset as usize).ok_or(Irregular)?,
        ));
    }
    if count != starts.len() {
        return Err(Irregular);
    }
    measured.objects = measured.objects.saturating_add(starts.len());
    for (position, &(number, start)) in starts.iter().enumerate() {
        let next = starts
            .get(position + 1)
            .map_or(content.len(), |pair| pair.1);
        let (end, count) = measure(&content, start)?;
        if end > next {
            return Err(Irregular);
        }
        let body = content.get(start..next).ok_or(Irregular)?;
        lengths.member(container, position, number, body);
        measured.objects = measured.objects.saturating_add(count);
    }
    lengths.cache_cost(
        container,
        Measured {
            objects: measured.objects - before,
            expanded: measured.expanded - previous_bytes,
        },
    );
    Ok(())
}

fn stream_error(issue: lopdf::Error) -> Refusal {
    if super::page::too_large(&issue) {
        TooLarge
    } else if matches!(issue, lopdf::Error::Unimplemented(_)) {
        Refusal::Unsupported
    } else {
        Irregular
    }
}

/// The content lopdf will load, with the output of every filter charged. The stages are decoded
/// again only for their cost, so a difference between them and lopdf cannot hide an object.
pub(super) fn expand(mut stream: Stream, limit: usize, total: &mut usize) -> Read<Vec<u8>> {
    let filters = stream.filters().unwrap_or_default();
    if filters.len() > Stream::MAX_FILTERS {
        return Err(TooLarge);
    }
    if filters.len() < 2 {
        let data = stream
            .get_plain_content_with_limit(limit)
            .map_err(stream_error)?;
        charge(total, data.len())?;
        return Ok(data);
    }
    let loaded = stream
        .get_plain_content_with_limit(limit)
        .map_err(stream_error)?;
    let names: Vec<_> = filters.into_iter().map(<[u8]>::to_vec).collect();
    let params = stream.dict.remove(b"DecodeParms");
    for (i, name) in names.into_iter().enumerate() {
        let param = match &params {
            Some(Object::Array(items)) => items.get(i).filter(|item| item.as_dict().is_ok()),
            other => other.as_ref(),
        };
        stream.dict.set("Filter", Object::Name(name));
        stream
            .dict
            .set("DecodeParms", param.cloned().unwrap_or(Object::Null));
        stream.content = stream
            .get_plain_content_with_limit(limit)
            .map_err(stream_error)?;
        charge(total, stream.content.len())?;
    }
    Ok(loaded)
}

fn charge(total: &mut usize, count: usize) -> Read<()> {
    *total = total.saturating_add(count);
    if *total > LOAD_BYTES {
        Err(TooLarge)
    } else {
        Ok(())
    }
}
