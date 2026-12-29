//! Candidate-specific source sections under one command deadline.
use crate::Ctx;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    AssertionSource, Problem, Reason, Section, Source, SourceOutcome, VariantGet, VariantHeader,
    VariantResolution, VariantSection, VariantSections,
};
pub(super) type Result<T> = (
    Section<T>,
    Vec<SourceOutcome>,
    Vec<Problem>,
    Option<RequestError>,
    bool,
);
type Completed<'a> = (VariantSections, Collected, Deadline<'a>);

pub(super) fn apply_resolved(
    cx: &Ctx<'_>,
    query: &VariantGet,
    found: &mut super::identity::Identity,
    deadline: &mut Deadline<'_>,
    resolution: &mut VariantResolution,
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    let population = super::identity::requested(query) && !cx.fetch.disabled(Source::Gnomad);
    let native = population && super::population_identity::use_native_coordinate(cx.fetch, query);
    let reason = if native && *resolution != VariantResolution::Candidates {
        None
    } else {
        super::population_reason(population, *resolution, found.reason)
    };
    if !found.rows.is_empty() && super::stated::applies(cx, query, found) {
        return checked(cx, query, found, deadline, reason);
    }
    let candidates = &mut found.rows;
    if !population || !candidates.is_empty() || *resolution == VariantResolution::Candidates {
        return apply(cx, query, candidates, deadline, reason);
    }
    let blocked = if native {
        None
    } else {
        Some(reason.unwrap_or(Reason::NoJoinId))
    };
    let mut collected = Collected::default();
    let population = collected.keep(super::population::section(
        cx,
        query,
        &[],
        *deadline,
        blocked,
    ));
    if *resolution != VariantResolution::Rejected {
        *resolution = if matches!(
            population,
            Section::Unavailable { .. } | Section::Skipped { .. }
        ) {
            VariantResolution::Unavailable
        } else {
            VariantResolution::Unresolved
        };
    }
    let mut candidate = super::direct::candidate(query, Source::Gnomad);
    candidate.sections = Some(Box::new(VariantSections {
        population: Some(population),
        ..VariantSections::default()
    }));
    candidates.push(candidate);
    (
        collected.sources,
        collected.problems,
        collected.local,
        collected.incomplete,
    )
}

/// Only sections missing their CAid need an identifier from the archive search.
fn checked(
    cx: &Ctx<'_>,
    query: &VariantGet,
    found: &mut super::identity::Identity,
    deadline: &mut Deadline<'_>,
    reason: Option<Reason>,
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    found.elapsed = std::time::Duration::ZERO;
    let mut rows = found.rows.clone();
    let mut first = Default::default();
    super::stated::alongside(cx, query, None, *deadline, found, || {
        first = apply_sections(cx, query, &mut rows, deadline, reason, Phase::Independent);
    });
    for (row, checked) in rows.iter_mut().zip(&mut found.rows) {
        if let Some(sections) = &mut row.sections {
            sections.clinvar = checked.sections.as_mut().and_then(|s| s.clinvar.take());
        }
        checked.sections = row.sections.take();
    }
    let more = apply_sections(
        cx,
        query,
        &mut found.rows,
        deadline,
        reason,
        Phase::Remaining,
    );
    first.0.extend(more.0);
    first.1.extend(more.1);
    (first.0, first.1, first.2.or(more.2), first.3 || more.3)
}

#[derive(Clone, Copy)]
enum Phase {
    All,
    Unresolved,
    Independent,
    Remaining,
}

pub(super) fn apply<'a>(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidates: &mut [VariantHeader],
    deadline: &mut Deadline<'a>,
    population_reason: Option<Reason>,
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    apply_sections(
        cx,
        query,
        candidates,
        deadline,
        population_reason,
        Phase::All,
    )
}

pub(super) fn apply_unresolved<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    candidates: &mut [VariantHeader],
    deadline: &mut Deadline<'a>,
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    apply_sections(cx, query, candidates, deadline, None, Phase::Unresolved)
}

fn apply_sections<'a>(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidates: &mut [VariantHeader],
    deadline: &mut Deadline<'a>,
    population_reason: Option<Reason>,
    phase: Phase,
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    let mut collected = Collected::default();
    for candidate in candidates {
        let mut sections = candidate
            .sections
            .take()
            .map(|sections| *sections)
            .unwrap_or_default();
        let existing_clinvar = sections.clinvar.is_some();
        let has_ca = candidate
            .identity
            .ids
            .iter()
            .any(|id| matches!(id, biodata::VariantId::Ca(_)));
        let archive_only = matches!(phase, Phase::Unresolved);
        let origin = *deadline;
        let candidate_ref = &*candidate;
        let jobs: Vec<Box<dyn FnOnce() -> Completed<'a> + Send + '_>> = selected(query)
            .filter(|section| *section != VariantSection::Clinvar || !existing_clinvar)
            .filter(|section| match (phase, section) {
                (Phase::Independent, VariantSection::Clinvar) => false,
                (Phase::Independent, VariantSection::Civic | VariantSection::Erepo) => has_ca,
                (Phase::Remaining, VariantSection::Civic) => sections.civic.is_none(),
                (Phase::Remaining, VariantSection::Erepo) => sections.erepo.is_none(),
                (Phase::Remaining, section) => *section == VariantSection::Clinvar,
                _ => true,
            })
            .map(|section| {
                Box::new(move || {
                    read(
                        cx,
                        query,
                        candidate_ref,
                        origin,
                        population_reason,
                        section,
                        archive_only,
                    )
                }) as Box<dyn FnOnce() -> Completed<'a> + Send + '_>
            })
            .collect();
        for (result, mut more, completed) in crate::fan_out::run(jobs) {
            sections.clinvar = sections.clinvar.or(result.clinvar);
            sections.erepo = sections.erepo.or(result.erepo);
            sections.population = sections.population.or(result.population);
            sections.gwas = sections.gwas.or(result.gwas);
            sections.civic = sections.civic.or(result.civic);
            sections.hotspots = sections.hotspots.or(result.hotspots);
            sections.oncokb = sections.oncokb.or(result.oncokb);
            sections.alphagenome = sections.alphagenome.or(result.alphagenome);
            sections.predict = sections.predict.or(result.predict);
            sections.conservation = sections.conservation.or(result.conservation);
            sections.cosmic = sections.cosmic.or(result.cosmic);
            collected.sources.append(&mut more.sources);
            collected.problems.append(&mut more.problems);
            collected.local = collected.local.or(more.local);
            collected.incomplete |= more.incomplete;
            if completed.remaining() < deadline.remaining() {
                *deadline = completed;
            }
        }
        if existing_clinvar || !query.sections().is_empty() {
            if candidate.label.label.is_none()
                && let Some(Section::Data { data, .. }) = &sections.clinvar
                && data.label.label.is_some()
            {
                candidate.label = data.label.clone();
            }
            candidate.sections = Some(Box::new(sections));
        }
    }
    if population_reason == Some(Reason::NoJoinId) {
        rewrite_no_join_problem(&mut collected.problems);
    }
    (
        collected.sources,
        collected.problems,
        collected.local,
        collected.incomplete,
    )
}
fn rewrite_no_join_problem(problems: &mut Vec<Problem>) {
    let missing = super::identity::missing(Source::Gnomad);
    if problems.contains(&missing) {
        problems.retain(|problem| problem != &missing);
        problems.push(Problem {
            field: concat!(
                "input: multiple candidate alleles match this input; ",
                "select one exact allele to read gnomAD population data"
            )
            .into(),
            ..missing
        });
    }
}
fn read<'a>(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidate: &VariantHeader,
    mut deadline: Deadline<'a>,
    population_reason: Option<Reason>,
    section: VariantSection,
    archive_only: bool,
) -> Completed<'a> {
    // Provider continuations carry only the section whose page advanced.
    let query = &query.for_section(section);
    let mut sections = VariantSections::default();
    let mut collected = Collected::default();
    let candidates = std::slice::from_ref(candidate);
    macro_rules! attach {
        ($field:ident, $read:expr) => {
            sections.$field = Some(collected.keep(permitted(cx, section, || {
                if archive_only {
                    no_join(section)
                } else {
                    $read
                }
            })))
        };
    }
    match section {
        VariantSection::Clinvar => attach!(
            clinvar,
            super::assertions::section(cx, query, candidates, deadline, AssertionSource::Clinvar)
        ),
        VariantSection::Erepo => attach!(
            erepo,
            super::assertions::section(cx, query, candidates, deadline, AssertionSource::Erepo)
        ),
        VariantSection::Predict => attach!(
            predict,
            super::predict::section(cx, query, candidates, &mut deadline)
        ),
        VariantSection::Conservation => attach!(
            conservation,
            super::conservation::section(cx, query, candidates, &mut deadline)
        ),
        VariantSection::Cosmic => attach!(
            cosmic,
            super::cosmic::section(cx, query, candidates, &mut deadline)
        ),
        VariantSection::Population => attach!(
            population,
            super::population::section(cx, query, candidates, deadline, population_reason)
        ),
        VariantSection::Gwas => {
            attach!(gwas, super::gwas::section(cx, query, candidates, deadline))
        }
        VariantSection::Civic => attach!(
            civic,
            super::civic::section(cx, query, candidates, deadline)
        ),
        VariantSection::Hotspots => attach!(
            hotspots,
            super::hotspots::section(cx, query, candidates, deadline)
        ),
        VariantSection::AlphaGenome => attach!(
            alphagenome,
            super::alphagenome::section(cx, query, candidates, deadline)
        ),
        VariantSection::Oncokb => attach!(
            oncokb,
            super::oncokb::section(cx, query, candidates, deadline)
        ),
        _ => {}
    }

    (sections, collected, deadline)
}
#[derive(Default)]
struct Collected {
    sources: Vec<SourceOutcome>,
    problems: Vec<Problem>,
    local: Option<RequestError>,
    incomplete: bool,
}
impl Collected {
    fn keep<T>(&mut self, value: Result<T>) -> Section<T> {
        retain(
            value,
            &mut self.sources,
            &mut self.problems,
            &mut self.local,
            &mut self.incomplete,
        )
    }
}
fn no_join<T>(section: VariantSection) -> Result<T> {
    (
        Section::unavailable(
            source(section).unwrap_or(Source::MyVariant),
            Reason::NoJoinId,
        ),
        Vec::new(),
        Vec::new(),
        None,
        false,
    )
}

pub(super) fn source(section: VariantSection) -> Option<Source> {
    section.direct_source()
}
fn permitted<T>(
    cx: &Ctx<'_>,
    section: VariantSection,
    read: impl FnOnce() -> Result<T>,
) -> Result<T> {
    if let Some(source) = source(section).filter(|source| cx.fetch.disabled(*source)) {
        return (
            if matches!(section, VariantSection::Clinvar | VariantSection::Erepo) {
                Section::Skipped {
                    source,
                    reason: Reason::Disabled,
                }
            } else {
                Section::unavailable(source, Reason::Disabled)
            },
            vec![biomcp_adapters::registry::outcome(
                source,
                biomcp_types::SourceStatus::Skipped(Some(Reason::Disabled)),
            )],
            Vec::new(),
            None,
            false,
        );
    }
    read()
}
pub(super) fn retain<T>(
    value: Result<T>,
    sources: &mut Vec<SourceOutcome>,
    problems: &mut Vec<Problem>,
    local: &mut Option<RequestError>,
    incomplete: &mut bool,
) -> Section<T> {
    let (section, more, issues, error, dropped) = value;
    *incomplete |= dropped || matches!(section, Section::Unavailable { .. });
    if let Section::Unavailable {
        source,
        reason: Reason::NoJoinId,
    } = &section
    {
        problems.push(super::identity::missing(*source));
    }
    sources.extend(more);
    problems.extend(issues);
    *local = local.or(error);
    section
}

pub(super) fn selected(query: &VariantGet) -> impl Iterator<Item = VariantSection> + '_ {
    [
        VariantSection::Clinvar,
        VariantSection::Erepo,
        VariantSection::Population,
        VariantSection::Gwas,
        VariantSection::Civic,
        VariantSection::Hotspots,
        VariantSection::Oncokb,
        VariantSection::AlphaGenome,
        VariantSection::Predict,
        VariantSection::Conservation,
        VariantSection::Cosmic,
    ]
    .into_iter()
    .filter(|section| {
        query.sections().contains(section) || query.sections().contains(&VariantSection::All)
    })
}

/// The CIViC section of a profile input whose profile lookup failed before the section read.
pub(super) fn failed_civic(
    candidates: &mut [VariantHeader],
    (source, error): (SourceOutcome, RequestError),
) -> (Vec<SourceOutcome>, Vec<Problem>, Option<RequestError>, bool) {
    let reason = crate::status::reason(error).unwrap_or(Reason::Unavailable);
    for candidate in candidates {
        candidate.sections = Some(Box::new(VariantSections {
            civic: Some(Section::unavailable(Source::Civic, reason)),
            ..VariantSections::default()
        }));
    }
    (vec![source], Vec::new(), crate::status::local(error), false)
}
