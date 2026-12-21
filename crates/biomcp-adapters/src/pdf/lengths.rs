//! A referenced stream length must have one definition across all revisions.
//! lopdf can look it up while parsing the stream or after merging the object
//! streams. Never choose between competing definitions (1068 fourth review).
use super::fonts::entry;
use super::lexer::{Read, header, integer, skip_space, whitespace};
use super::scan::{
    Measured,
    Refusal::{Irregular, Unsupported},
};
use super::xref::{Table, index, whole};
use lopdf::{Dictionary, Object};
use std::collections::BTreeMap;

const LENGTH_OBJECT: usize = 1024;

pub(super) struct Lengths<'a> {
    pub(super) table: &'a Table,
    offsets: BTreeMap<u64, Option<(u64, usize)>>,
    known: BTreeMap<u64, usize>,
    members: BTreeMap<u64, Read<usize>>,
    costs: BTreeMap<u64, Measured>,
    pending: Vec<(u64, usize, usize)>,
}

impl<'a> Lengths<'a> {
    pub(super) fn new(table: &'a Table) -> Self {
        let mut offsets = BTreeMap::new();
        for &(number, generation, at) in &table.entries {
            let offset = offsets.entry(number).or_insert(Some((generation, at)));
            if *offset != Some((generation, at)) {
                *offset = None;
            }
        }
        Self {
            table,
            offsets,
            known: BTreeMap::new(),
            members: BTreeMap::new(),
            costs: BTreeMap::new(),
            pending: Vec::new(),
        }
    }

    /// Ordinary streams may precede the object stream containing their length.
    /// Defer only their endpoint check. Never follow a chain of containers.
    pub(super) fn of(
        &mut self,
        bytes: &[u8],
        dictionary: &Dictionary,
        data: usize,
        next: usize,
    ) -> Read<Option<usize>> {
        let (number, generation) = match entry(dictionary, b"Length") {
            Some(Object::Reference((number, generation))) => (u64::from(*number), *generation),
            direct => return index(whole(direct)?).map(Some),
        };
        if self.table.unavailable.contains(&number) {
            return Err(Unsupported);
        }
        if let Some(location) = self.table.compressed.get(&number) {
            if generation != 0 {
                return Err(Irregular);
            }
            if self.offsets.contains_key(&number) {
                return Err(Unsupported);
            }
            location.ok_or(Unsupported)?;
            self.pending.push((number, data, next));
            return Ok(None);
        }
        // The reference, every table entry and the physical header must agree,
        // even when the numeric value has already been cached.
        let (listed, offset) = self
            .offsets
            .get(&number)
            .ok_or(Irregular)?
            .ok_or(Unsupported)?;
        if listed != u64::from(generation) {
            return Err(Irregular);
        }
        if let Some(known) = self.known.get(&number) {
            return Ok(Some(*known));
        }
        let (_, _, body) = header(bytes, offset)?;
        let (value, end) = integer(bytes, skip_space(bytes, body))?;
        let after = skip_space(bytes, end);
        // lopdf reads the space on both sides of the marker again for every stream.
        let marker = b"endobj".as_slice();
        let past = skip_space(bytes, after + marker.len());
        if past.max(after) - offset > LENGTH_OBJECT {
            return Err(Unsupported);
        }
        if !bytes
            .get(after..)
            .is_some_and(|rest| rest.starts_with(marker))
        {
            return Err(Irregular);
        }
        let length = index(value)?;
        self.known.insert(number, length);
        Ok(Some(length))
    }

    /// Record only exact integers occupying their entire slot. A second
    /// occurrence, even in another stream, permanently disqualifies the number.
    pub(super) fn member(&mut self, container: u64, slot: usize, number: u64, body: &[u8]) {
        // A member can enter the loaded object map even without a table row.
        if let Some(offset) = self.offsets.get_mut(&number) {
            *offset = None;
        }
        let Some(location) = self.table.compressed.get(&number) else {
            return;
        };
        let valid = *location == Some((container, slot))
            && !self.table.compressed.contains_key(&container)
            && !self.table.unavailable.contains(&container)
            && matches!(self.offsets.get(&container), Some(Some((0, _))));
        let length = if valid {
            plain_integer(body)
        } else {
            Err(Irregular)
        };
        self.members
            .entry(number)
            .and_modify(|value| *value = Err(Irregular))
            .or_insert(length);
    }

    // lopdf 0.47 also caches an object stream when resolving a compressed
    // length. Charge the second decode once per container, not per reference.
    pub(super) fn cache_cost(&mut self, container: u64, cost: Measured) {
        self.costs.insert(container, cost);
    }

    pub(super) fn finish(mut self, bytes: &[u8], measured: &mut Measured) -> Read<()> {
        for number in self.known.keys() {
            if !matches!(self.offsets.get(number), Some(Some(_))) {
                return Err(Unsupported);
            }
        }
        for (number, data, next) in self.pending {
            let Some(&Ok(length)) = self.members.get(&number) else {
                return Err(Irregular);
            };
            let (container, _) = self
                .table
                .compressed
                .get(&number)
                .copied()
                .flatten()
                .ok_or(Irregular)?;
            if !matches!(self.offsets.get(&container), Some(Some((0, _)))) {
                return Err(Unsupported);
            }
            if let Some(cost) = self.costs.remove(&container) {
                measured.objects = measured.objects.saturating_add(cost.objects);
                measured.expanded = measured.expanded.saturating_add(cost.expanded);
            }
            if stream_end(bytes, data, length)? > next {
                return Err(Irregular);
            }
        }
        Ok(())
    }
}

fn plain_integer(body: &[u8]) -> Read<usize> {
    let at = body.iter().position(|b| !whitespace(*b)).ok_or(Irregular)?;
    let (value, end) = integer(body, at)?;
    if end > LENGTH_OBJECT
        || !body
            .get(end..)
            .ok_or(Irregular)?
            .iter()
            .all(|b| whitespace(*b))
    {
        return Err(Irregular);
    }
    index(value)
}

pub(super) fn stream_end(bytes: &[u8], data: usize, length: usize) -> Read<usize> {
    let mut after = data.checked_add(length).ok_or(Irregular)?;
    match bytes.get(after..).unwrap_or_default() {
        [b'\r', b'\n', ..] => after += 2,
        [b'\n' | b'\r', ..] => after += 1,
        _ => {}
    }
    if !bytes
        .get(after..)
        .unwrap_or_default()
        .starts_with(b"endstream")
    {
        return Err(Irregular);
    }
    Ok(after + b"endstream".len())
}
