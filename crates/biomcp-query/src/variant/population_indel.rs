//! Left-align GRCh38 insertions and deletions against NCBI nuccore reference bases for gnomAD.
use super::population_identity::Join;
use crate::{Ctx, status};
use biodata::{Build, Chromosome};
use biomcp_adapters::clinvar;
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{Problem, ProblemCode, Reason, Source, VariantHeader};

const INITIAL_WINDOW: u64 = 64;
const NEXT_WINDOW: u64 = 256;
const MAX_LEFT_SHIFT: u64 = 1024;

#[derive(Debug, PartialEq, Eq)]
enum IndelError<E> {
    NoPrecedingBase,
    AmbiguousBase,
    RepeatTooLong,
    Source(E),
}

/// Derive a left-aligned gnomAD GRCh38 variant key for a pure insertion or deletion when CAR
/// has no `gnomAD_4` cross-reference. Never invents a reference base.
pub(super) fn derive(cx: &Ctx<'_>, row: &VariantHeader, deadline: Deadline<'_>, join: &mut Join) {
    let Some((chromosome, start, reference, alternate)) = unique_grch38_indel(row) else {
        return;
    };
    let leg = cx.fetch.leg(&clinvar::SPEC, deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let mut reader = ReferenceReader::new(&leg, chromosome);
    let result = left_align_vcf(start, &reference, &alternate, |pos1| reader.base(pos1));
    join.elapsed += started.saturating_sub(leg.remaining());
    let called = reader.called;
    let report = leg.finish();
    match result {
        Ok((pos1, ref_bases, alt_bases)) => {
            join.id = Some(format!(
                "{}-{pos1}-{ref_bases}-{alt_bases}",
                chromosome.name()
            ));
            if called || !report.replies.is_empty() {
                join.sources
                    .push(status::source(Source::ClinVar, report, None));
            }
        }
        Err(IndelError::Source(error)) => {
            let mut source = status::source(Source::ClinVar, report, Some(error));
            source.guide(
                "Could not fetch the preceding GRCh38 reference base from NCBI to build the gnomAD indel ID.",
            );
            join.sources.push(source);
            join.local = status::local(error);
            join.reason = Some(status::reason(error).unwrap_or(Reason::Unavailable));
            join.problems.push(problem(
                "GRCh38_reference_base: NCBI reference source could not supply the preceding base needed to build the gnomAD indel ID",
            ));
        }
        Err(IndelError::NoPrecedingBase) => {
            join.reason = Some(Reason::NoJoinId);
            join.problems.push(problem(
                "GRCh38_reference_base: allele starts at position 1 and has no preceding reference base to build a gnomAD indel ID",
            ));
        }
        Err(IndelError::AmbiguousBase) => {
            if called || !report.replies.is_empty() {
                let mut source = status::source(Source::ClinVar, report, None);
                source.guide(
                    "NCBI reference sequence returned a non-ACGT base before the indel; BioMCP never invents a padding base.",
                );
                join.sources.push(source);
            }
            join.reason = Some(Reason::NoJoinId);
            join.problems.push(problem(
                "GRCh38_reference_base: NCBI reference sequence returned a non-ACGT base before the indel; cannot build a gnomAD ID without inventing a base",
            ));
        }
        Err(IndelError::RepeatTooLong) => {
            if called || !report.replies.is_empty() {
                let mut source = status::source(Source::ClinVar, report, None);
                source.guide(
                    "Indel repeat exceeds the reference left-alignment window; could not confirm the gnomAD ID.",
                );
                join.sources.push(source);
            }
            join.reason = Some(Reason::NoJoinId);
            join.problems.push(problem(
                "GRCh38_reference_base: indel repeat exceeds the reference left-alignment window; cannot confirm gnomAD ID",
            ));
        }
    }
}

fn problem(field: &str) -> Problem {
    Problem {
        source: Source::Gnomad,
        record: None,
        field: field.into(),
        code: ProblemCode::ValueUnknown,
    }
}

fn unique_grch38_indel(row: &VariantHeader) -> Option<(Chromosome, u64, Vec<u8>, Vec<u8>)> {
    let mut keys = std::collections::BTreeSet::new();
    let mut chosen = None;
    for representation in &row.identity.representations {
        if representation.build() != Some(Build::GRCh38) {
            continue;
        }
        let Some(allele) = &representation.allele else {
            continue;
        };
        let chromosome = nuclear_grch38_chromosome(allele.location().sequence)?;
        let start = u64::from(allele.location().span.start());
        let end = u64::from(allele.location().span.end());
        let reference = allele.reference().to_string();
        let alternate = allele.alternate().to_string();
        if end < start || (end - start) as usize != reference.len() {
            continue;
        }
        if !(reference.is_empty() ^ alternate.is_empty()) {
            continue;
        }
        if !reference
            .bytes()
            .chain(alternate.bytes())
            .all(|b| b"ACGT".contains(&b))
        {
            continue;
        }
        let ref_bytes = reference.into_bytes();
        let alt_bytes = alternate.into_bytes();
        keys.insert((
            chromosome.number(),
            start,
            ref_bytes.clone(),
            alt_bytes.clone(),
        ));
        chosen = Some((chromosome, start, ref_bytes, alt_bytes));
    }
    (keys.len() == 1).then_some(chosen).flatten()
}

fn nuclear_grch38_chromosome(sequence: biodata::Accession) -> Option<Chromosome> {
    (1..=24)
        .filter_map(Chromosome::new)
        .find(|chromosome| chromosome.accession(Build::GRCh38) == sequence)
}

struct ReferenceReader<'a, 'b> {
    leg: &'a Leg<'b>,
    chromosome: Chromosome,
    window: Option<(u64, Vec<u8>)>,
    called: bool,
}

impl<'a, 'b> ReferenceReader<'a, 'b> {
    fn new(leg: &'a Leg<'b>, chromosome: Chromosome) -> Self {
        Self {
            leg,
            chromosome,
            window: None,
            called: false,
        }
    }

    fn base(&mut self, pos1: u64) -> Result<u8, RequestError> {
        if let Some((start, bases)) = &self.window
            && pos1 >= *start
            && pos1 - *start < bases.len() as u64
        {
            let offset = usize::try_from(pos1 - *start)
                .map_err(|_| biomcp_fetch::bad_reply(Source::ClinVar, None))?;
            if let Some(&base) = bases.get(offset) {
                return Ok(base);
            }
        }
        let width = if self.window.is_none() {
            INITIAL_WINDOW
        } else {
            NEXT_WINDOW
        };
        let start = pos1.saturating_sub(width - 1).max(1);
        self.called = true;
        let bases =
            clinvar::reference_window(self.leg, self.chromosome, Build::GRCh38, start, pos1)?
                .into_bytes();
        let offset = usize::try_from(pos1 - start)
            .map_err(|_| biomcp_fetch::bad_reply(Source::ClinVar, None))?;
        let base = *bases
            .get(offset)
            .ok_or_else(|| biomcp_fetch::bad_reply(Source::ClinVar, None))?;
        self.window = Some((start, bases));
        Ok(base)
    }
}

/// Parsimonious left-alignment (Tan et al. 2015, matching VCF and gnomAD) from a 0-based
/// half-open allele and a 1-based preceding-base oracle.
fn left_align_vcf<E>(
    mut pos0: u64,
    reference: &[u8],
    alternate: &[u8],
    mut preceding_base: impl FnMut(u64) -> Result<u8, E>,
) -> Result<(u64, String, String), IndelError<E>> {
    let mut r = reference.to_vec();
    let mut a = alternate.to_vec();
    let mut shifted: u64 = 0;

    let prepend = |pos0: &mut u64,
                   r: &mut Vec<u8>,
                   a: &mut Vec<u8>,
                   shifted: &mut u64,
                   preceding_base: &mut dyn FnMut(u64) -> Result<u8, E>|
     -> Result<(), IndelError<E>> {
        if *pos0 == 0 {
            return Err(IndelError::NoPrecedingBase);
        }
        if *shifted >= MAX_LEFT_SHIFT {
            return Err(IndelError::RepeatTooLong);
        }
        let base = preceding_base(*pos0).map_err(IndelError::Source)?;
        if !b"ACGT".contains(&base) {
            return Err(IndelError::AmbiguousBase);
        }
        *pos0 -= 1;
        *shifted += 1;
        r.insert(0, base);
        a.insert(0, base);
        Ok(())
    };

    if r.is_empty() || a.is_empty() {
        prepend(&mut pos0, &mut r, &mut a, &mut shifted, &mut preceding_base)?;
    }
    while r.last() == a.last() && !r.is_empty() && !a.is_empty() {
        r.pop();
        a.pop();
        if r.is_empty() || a.is_empty() {
            prepend(&mut pos0, &mut r, &mut a, &mut shifted, &mut preceding_base)?;
        }
    }
    let mut prefix = 0;
    while r.len() - prefix > 1 && a.len() - prefix > 1 && r.get(prefix) == a.get(prefix) {
        prefix += 1;
    }
    if prefix > 0 {
        r.drain(..prefix);
        a.drain(..prefix);
        pos0 += prefix as u64;
    }

    let pos1 = pos0 + 1;
    let ref_str: String = r.into_iter().map(char::from).collect();
    let alt_str: String = a.into_iter().map(char::from).collect();
    Ok((pos1, ref_str, alt_str))
}
