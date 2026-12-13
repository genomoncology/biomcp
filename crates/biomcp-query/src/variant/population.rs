//! Exact GRCh38 source joins and bounded population observations.
use crate::{Ctx, status};
use biodata::{Build, Chromosome};

use biomcp_adapters::gnomad;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    GnomadCounts, Problem, ProblemCode, Reason, Section, Source, SourceNotice, SourceOutcome,
    VariantGet, VariantHeader, VariantPopulation,
};

/// Read only gnomAD after one unambiguous source allele has been established.
pub(super) fn section(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidates: &[VariantHeader],
    deadline: Deadline<'_>,
    blocked: Option<Reason>,
) -> super::sections::Result<VariantPopulation> {
    if super::population_scope::input_outside(query.input())
        || (blocked.is_none() && super::population_scope::candidate_outside(candidates))
    {
        return (
            Section::unavailable(Source::Gnomad, Reason::OutOfScope),
            vec![super::population_scope::skipped()],
            Vec::new(),
            None,
            false,
        );
    }
    if let Some(reason) = blocked {
        return (
            Section::unavailable(Source::Gnomad, reason),
            Vec::new(),
            Vec::new(),
            None,
            false,
        );
    }
    let joined = super::population_identity::read(cx, query, candidates, deadline);
    let Some(id) = joined.id else {
        let mut result = missing(joined.reason.unwrap_or(Reason::NoJoinId));
        result.1 = joined.sources;
        result.2.extend(joined.problems);
        result.3 = joined.local;
        return result;
    };
    let deadline = deadline.after_stage(joined.elapsed);
    let leg = cx.fetch.leg(&gnomad::SPEC, deadline).fresh(cx.fresh);
    let mut dropped = false;
    let mut problems = joined.problems;
    let result = gnomad::variant::population(&leg, &id, subject(candidates)).map(|read| {
        dropped |= read.refusals == biomcp_adapters::Refusal::Refused;
        problems.extend(read.problems);
        read.value.map(|read| summary(read, &problems))
    });
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::Gnomad, leg.finish(), error);
    let value = source_section(result, &id, dropped, joined.unnormalized, &mut source);
    (
        value,
        joined.sources.into_iter().chain([source]).collect(),
        problems,
        joined.local.or(error.and_then(status::local)),
        dropped,
    )
}
/// Apply the same source outcome to both population views.
pub(super) fn source_section(
    result: Result<Option<VariantPopulation>, RequestError>,
    id: &str,
    dropped: bool,
    unnormalized: bool,
    source: &mut SourceOutcome,
) -> Section<VariantPopulation> {
    match result {
        Ok(Some(data)) => Section::Data {
            source: Source::Gnomad,
            data,
        },
        Ok(None) if dropped => Section::unavailable(Source::Gnomad, Reason::BadReply),
        Ok(None) if unnormalized => Section::unavailable(Source::Gnomad, Reason::NoJoinId),
        Ok(None) => no_record(id, source),
        Err(e) => Section::unavailable(
            Source::Gnomad,
            crate::status::reason(e).unwrap_or(biomcp_types::Reason::Unavailable),
        ),
    }
}

/// Only the adapter's accepted variant miss reaches this state.
fn no_record(id: &str, source: &mut SourceOutcome) -> Section<VariantPopulation> {
    let dataset = gnomad::variant::DATASET;
    source.notices.push(SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "gnomAD found no variant record for {id} in {dataset}. This lookup has no measured allele frequency."
        )
        .into(),
        retry_after_seconds: None,
    });
    Section::Empty {
        source: Source::Gnomad,
        record: biomcp_types::SourceRecord::asked(Some(dataset), id),
    }
}

/// Derive an exact SNV key without a second registry request.
pub(super) fn join(candidates: &[VariantHeader]) -> Option<String> {
    let [row] = candidates else {
        return None;
    };
    let mut forms = std::collections::BTreeSet::new();
    for representation in &row.identity.representations {
        if representation.build() != Some(Build::GRCh38) {
            continue;
        }
        let Some(allele) = &representation.allele else {
            continue;
        };
        let chromosome =
            Chromosome::from_accession(allele.location().sequence, Build::GRCh38).ok()?;
        let reference = allele.reference().to_string();
        let alternate = allele.alternate().to_string();
        if allele.location().span.end() - allele.location().span.start() != 1
            || reference.len() != 1
            || alternate.len() != 1
            || !reference
                .bytes()
                .chain(alternate.bytes())
                .all(|b| b"ACGT".contains(&b))
        {
            continue;
        }
        forms.insert(format!(
            "{}-{}-{reference}-{alternate}",
            chromosome.name(),
            allele.location().span.start() + 1
        ));
    }
    if forms.len() != 1 {
        return None;
    }
    forms.into_iter().next()
}

/// The allele identity another source established, which gnomAD's frequency names.
pub(super) fn subject(candidates: &[VariantHeader]) -> Option<biodata::VariantId> {
    candidates
        .first()
        .and_then(|row| row.identity.ids.first())
        .cloned()
}

/// Hold the BioData counts with the joint totals' own reply state.
pub(super) fn summary(
    read: gnomad::variant::Population,
    problems: &[Problem],
) -> VariantPopulation {
    VariantPopulation {
        counts: read.counts,
        joint: joint(read.joint, problems),
    }
}
fn joint(counts: Option<Box<GnomadCounts>>, problems: &[Problem]) -> Section<Box<GnomadCounts>> {
    match counts {
        Some(data) => Section::Data {
            source: Source::Gnomad,
            data,
        },
        None if problems.iter().any(|p| p.field.as_ref() == "joint") => {
            Section::unavailable(Source::Gnomad, Reason::BadReply)
        }
        None => Section::Empty {
            source: Source::Gnomad,
            record: None,
        },
    }
}

fn missing(
    reason: Reason,
) -> (
    Section<VariantPopulation>,
    Vec<SourceOutcome>,
    Vec<Problem>,
    Option<RequestError>,
    bool,
) {
    (
        Section::Unavailable {
            source: Source::Gnomad,
            reason,
        },
        Vec::new(),
        if reason == Reason::NoJoinId {
            vec![Problem {
                source: Source::Gnomad,
                record: None,
                field: "GRCh38_allele".into(),
                code: ProblemCode::ValueUnknown,
            }]
        } else {
            Vec::new()
        },
        None,
        false,
    )
}
