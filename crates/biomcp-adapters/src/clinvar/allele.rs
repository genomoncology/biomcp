//! Only a proven difference can displace a number supplied by MyVariant.
use crate::xml_element::Element;
use biodata::Build;
use biomcp_decode::BadReply;
use biomcp_types::VariantHeader;

/// What ClinVar's own description establishes on a shared reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    /// The record describes exactly this change.
    Same,
    /// The record describes a different change or several changes.
    Other,
    /// The published forms do not settle the comparison.
    Unknown,
}

#[derive(Debug)]
pub(super) enum Allele {
    Several,
    Single {
        canonical: Option<String>,
        genomic: Vec<String>,
    },
}

pub(super) fn subject(
    record: Element<'_>,
    kind: Option<&str>,
) -> Result<Option<Allele>, BadReply> {
    let mut alleles = record.children("SimpleAllele")?;
    for haplotype in record.children("Haplotype")? {
        alleles.extend(haplotype.children("SimpleAllele")?);
    }
    if kind == Some("Genotype") || record.child("Genotype")?.is_some() || alleles.len() > 1
    {
        return Ok(Some(Allele::Several));
    }
    let [allele] = alleles.as_slice() else {
        return Ok(None);
    };
    let canonical = allele.value(&["CanonicalSPDI"])?;
    let mut genomic = Vec::new();
    if let Some(list) = allele.child("HGVSlist")? {
        for item in list.children("HGVS")? {
            if let Some(value) = item.value(&["NucleotideExpression", "Expression"])?
                && value.starts_with("NC_")
            {
                genomic.push(value.replace(":m.", ":g."));
            }
        }
    }
    // A deletion can have a left-aligned location and a right-aligned HGVS name.
    if kind == Some("Deletion")
        && let Some(location) = allele.child("Location")?
    {
        for site in location.children("SequenceLocation")? {
            let id = site.attr("Accession")?;
            let range = (id, site.attr("start")?, site.attr("stop")?);
            if let (Some(id), Some(start), Some(stop)) = range {
                genomic.push(format!("{id}:g.{start}_{stop}del"));
            }
        }
    }
    Ok(Some(Allele::Single { canonical, genomic }))
}

impl super::Assertions {
    /// Compare on the first common assembly, trying each spelling on that reference.
    pub fn compare(&self, row: &VariantHeader, index: Build) -> Comparison {
        use Comparison::{Other, Same, Unknown};
        let (canonical, genomic) = match (&self.archive, &self.allele) {
            (Ok(Some(_)), Some(Allele::Several)) => return Other,
            (Ok(Some(_)), Some(Allele::Single { canonical, genomic })) => (canonical, genomic),
            _ => return Unknown,
        };
        let change = canonical.as_deref().and_then(super::stated::spdi);
        for build in [Build::GRCh38, Build::GRCh37] {
            let mut result = Unknown;
            for rep in &row.identity.representations {
                let text = rep.expression.value().as_str();
                let source = (text == row.record.entry.id.as_str()).then_some(index);
                if rep.build().or(source) != Some(build) {
                    continue;
                }
                let locus = text.split_once(":g.").or_else(|| text.split_once(":m."));
                let Some((id, edit)) = locus else {
                    continue;
                };
                let accession = match biodata::parse_chromosome(id) {
                    Ok(chr) => chr.accession(build).to_string(),
                    Err(_) if id.starts_with("NC_") => id.to_owned(),
                    Err(_) => continue,
                };
                if edit.bytes().any(ambiguous) {
                    continue;
                }
                let name = format!("{accession}:g.{edit}");
                if genomic.contains(&name) {
                    return Same;
                }
                // Equal reference, position and deleted base but a different substitution.
                if let Some(site) = substitution_site(&name)
                    && genomic.iter().any(|v| substitution_site(v) == Some(site))
                {
                    result = Other;
                }
                if let Some([sequence, start, deleted, inserted]) = change
                    && sequence == accession
                    && deleted != inserted
                    && (deleted.is_empty() || dna(deleted))
                    && (inserted.is_empty() || dna(inserted))
                {
                    match makes(edit, start, deleted, inserted) {
                        Ok(true) => return Same,
                        Ok(false) => result = Other,
                        Err(Unread) => continue,
                    }
                }
            }
            if result == Other {
                return Other;
            }
        }
        Unknown
    }
}

fn substitution_site(name: &str) -> Option<&str> {
    let (site, alternate) = name.split_once('>')?;
    (alternate.len() == 1 && dna(alternate)).then_some(site)
}

/// The change is written in a form not read here, or lies outside the bases compared.
#[derive(Debug, PartialEq)]
struct Unread;

/// Whether a genomic change such as `117559592_117559594del` or `43124028CT[1]`, applied to the
/// reference bases that begin at `start`, makes `alternate`.
fn makes(notation: &str, start: &str, reference: &str, alternate: &str) -> Result<bool, Unread> {
    let start = start.parse::<i64>().map_err(|_| Unread)?;
    let within = |place: i64| {
        usize::try_from(place.checked_sub(start).ok_or(Unread)?).map_err(|_| Unread)
    };
    let (first, rest) = position(notation)?;
    let (last, edit) = match rest.strip_prefix('_') {
        Some(rest) => position(rest)?,
        None => (first, rest),
    };
    // A different length proves a different duplication even across a shifted repeat.
    let span = (last - first).checked_add(1).ok_or(Unread)?;
    let length = usize::try_from(span).map_err(|_| Unread)?;
    if edit == "dup" && alternate.len().checked_sub(reference.len()) != Some(length) {
        return Ok(false);
    }
    // An insertion stands between its two positions and replaces nothing.
    if let Some(bases) = edit.strip_prefix("ins").filter(|bases| dna(bases)) {
        let (before, after) = reference
            .split_at_checked(within(first)?)
            .filter(|_| length == 2)
            .ok_or(Unread)?;
        return Ok([before, bases, after].concat() == alternate);
    }
    let (from, mut to) = (within(first - 1)?, within(last)?);
    let replaced = reference.get(from..to).ok_or(Unread)?;
    let made = if edit == "del" {
        String::new()
    } else if edit == "dup" {
        replaced.repeat(2)
    } else if let Some(bases) = edit.strip_prefix("delins").filter(|bases| dna(bases)) {
        bases.to_owned()
    } else if let Some((old, new)) = edit.split_once('>') {
        if old != replaced || !dna(new) {
            return Err(Unread);
        }
        new.to_owned()
    } else {
        let units = repeats(edit, alternate.len())?;
        // One repeated unit states how many copies stand where all its copies stood.
        if let [(unit, _)] = units.as_slice() {
            let tail = reference.get(from..).ok_or(Unread)?;
            to = from + tail.len() - tail.trim_start_matches(unit).len();
        }
        units.into_iter().map(|(unit, n)| unit.repeat(n)).collect()
    };
    let before = reference.get(..from).ok_or(Unread)?;
    let after = reference.get(to..).ok_or(Unread)?;
    Ok([before, &made, after].concat() == alternate)
}

fn position(text: &str) -> Result<(i64, &str), Unread> {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = text.strip_suffix(rest).ok_or(Unread)?;
    Ok((number.parse().map_err(|_| Unread)?, rest))
}

/// The units of `CT[3]` or `C[4]GCC[1]` with their counts, none longer than `most` bases.
fn repeats(mut edit: &str, most: usize) -> Result<Vec<(&str, usize)>, Unread> {
    let mut units = Vec::new();
    while !edit.is_empty() {
        let (unit, rest) = edit.split_once('[').ok_or(Unread)?;
        let (count, rest) = rest.split_once(']').ok_or(Unread)?;
        let count = count.parse::<usize>().map_err(|_| Unread)?;
        if !dna(unit) || count > most / unit.len() {
            return Err(Unread);
        }
        units.push((unit, count));
        edit = rest;
    }
    Ok(units)
}

fn ambiguous(base: u8) -> bool {
    base.is_ascii_uppercase() && !b"ACGT".contains(&base)
}

fn dna(bases: &str) -> bool {
    !bases.is_empty() && bases.bytes().all(|base| b"ACGT".contains(&base))
}
