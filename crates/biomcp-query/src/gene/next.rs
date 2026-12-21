use crate::{Action, Bundle};
use biomcp_types::Paged;

use biomcp_types::{
    GeneGet, GeneHeader, GeneInput, GeneItem, GeneResolution, GeneSearch, PageInfo, PathwaySearch,
    Request, Section, Source, SourceOutcome, SourceState, StepKind,
};
fn retry(sources: &[biomcp_types::Source], request: Request) -> crate::next::Step {
    crate::next::Step::run(StepKind::Fresh, sources, request, true)
}
fn sync((source, bundle): (Source, Bundle)) -> crate::next::Step {
    crate::next::Step::new(StepKind::Sync, &[source], Action::Sync { bundle })
}
const HGNC: (Source, Bundle) = (Source::Hgnc, Bundle::HGNC);

fn hgnc_needs_recovery(source: &SourceOutcome) -> bool {
    matches!(
        source.state,
        SourceState::Stale | SourceState::Failed | SourceState::Syncing
    )
}
fn get_id(
    id: biodata::HgncId,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<crate::next::Step> {
    let query = crate::next::checked(
        GeneGet::new(vec![biomcp_types::GeneInput::HgncId(id)].into()),
        biomcp_types::Source::Hgnc,
        problems,
    )?;
    Some(crate::next::Step::run(
        StepKind::Disambiguate,
        &[biomcp_types::Source::Hgnc],
        Request::GetGene(query),
        false,
    ))
}
pub(crate) fn get(
    query: &GeneGet,
    items: &[GeneItem],
    sources: &[SourceOutcome],
    also_ids: &[biodata::HgncId],
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    let outcome = |source| sources.iter().find(|outcome| outcome.source == source);
    let mut bundles = Vec::new();
    if outcome(Source::Hgnc).is_some_and(hgnc_needs_recovery) {
        bundles.push(HGNC);
    }
    bundles.extend([
        (biomcp_types::Source::ClinGen, Bundle::CLIN_GEN),
        (biomcp_types::Source::Gencc, Bundle::GENCC),
    ]);
    if let Some(release) = query.constraint_release() {
        bundles.push((
            biomcp_types::Source::Gnomad,
            Bundle::gnomad_constraint(release),
        ));
    }
    // A bundle whose first read hit the local size or time limit fills only by an explicit
    // sync, so that sync comes first and the same read is not offered again (1247).
    let (limited, unsynced): (Vec<_>, Vec<_>) = bundles
        .into_iter()
        .filter(|(source, _)| outcome(*source).is_some_and(|o| o.state != SourceState::Ok))
        .partition(|(source, _)| outcome(*source).is_some_and(crate::next::over_limit));
    let mut steps: Vec<_> = limited.iter().copied().map(sync).collect();
    if sources.iter().any(|source| {
        matches!(
            source.state,
            SourceState::Stale | SourceState::Failed | SourceState::Syncing
        ) && !limited.iter().any(|(limit, _)| *limit == source.source)
    }) {
        steps.push(retry(&get_sources(query), Request::GetGene(query.clone())));
    }
    steps.extend(unsynced.into_iter().map(sync));
    if let Some(step) = live_constraint_fallback(query, outcome(Source::Gnomad)) {
        steps.push(step);
    }
    if sources.iter().any(|source| {
        source.source == biomcp_types::Source::Oncokb
            && source.state == SourceState::Skipped
            && source.reason == Some(biomcp_types::Reason::NoKey)
    }) {
        steps.push(crate::next::Step::new(
            StepKind::Key,
            &[biomcp_types::Source::Oncokb],
            Action::KeyHelp(biomcp_fetch::SecretName::OncokbApiKey),
        ));
    }
    for item in items {
        if steps.len() < 5
            && let Some(step) = pathway_page(item, problems)
            && !steps.contains(&step)
        {
            steps.push(step);
        }
    }
    for item in items {
        let candidates: Vec<_> = match &item.answer {
            Some(GeneResolution::Ambiguous { candidates }) => {
                candidates.iter().map(|row| row.gene.hgnc_id).collect()
            }
            Some(GeneResolution::AmbiguousWithdrawn { candidates }) => {
                candidates.iter().map(|row| row.hgnc_id).collect()
            }
            _ => continue,
        };
        for id in candidates {
            if let Some(step) = get_id(id, problems)
                && !steps.contains(&step)
                && steps.len() < 5
            {
                steps.push(step);
            }
        }
    }
    section_steps(items, &mut steps, problems);
    also(&mut steps, also_ids, problems);
    steps
}

/// Offer the live constraint read without a release when a named release table is not stored
/// locally, so MCP and hosted callers always have a route to constraint values (1588).
fn live_constraint_fallback(
    query: &GeneGet,
    gnomad: Option<&SourceOutcome>,
) -> Option<crate::next::Step> {
    query.constraint_release()?;
    let gnomad = gnomad?;
    if !matches!(gnomad.state, SourceState::Failed | SourceState::Syncing)
        || !gnomad
            .reason
            .is_some_and(super::sections::constraint_table_unavailable)
    {
        return None;
    }
    let live = query.without_constraint_release();
    Some(crate::next::Step::run(
        StepKind::Restart,
        &get_sources(&live),
        Request::GetGene(live),
        false,
    ))
}

/// Offer first each other gene a typed symbol is also an alias or previous symbol of (1430).
fn also(
    steps: &mut Vec<crate::next::Step>,
    ids: &[biodata::HgncId],
    problems: &mut Vec<biomcp_types::Problem>,
) {
    let offered: Vec<_> = ids
        .iter()
        .filter_map(|id| get_id(*id, problems))
        .filter(|step| !steps.contains(step))
        .take(5)
        .collect();
    steps.splice(0..0, offered);
}

/// Offer help first for a clean miss and preserve recovery steps for incomplete reads.
pub(super) fn insert_absence_help(
    steps: &mut Vec<crate::next::Step>,
    help: Option<crate::next::Step>,
    status: biomcp_types::Status,
) {
    if let Some(help) = help {
        if status == biomcp_types::Status::Complete {
            steps.insert(0, help);
        } else {
            steps.push(help);
        }
    }
}

fn pathway_page(
    item: &GeneItem,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<crate::next::Step> {
    let Some(GeneResolution::Resolved { gene, .. }) = &item.answer else {
        return None;
    };
    let Section::Data { data, .. } = item.sections.as_ref()?.pathways.as_ref()? else {
        return None;
    };
    let returned = data.items.len() as u32;
    if u64::from(returned) >= data.total {
        return None;
    }
    let search = crate::next::checked(
        PathwaySearch::for_gene(GeneInput::HgncId(gene.hgnc_id), returned),
        Source::Reactome,
        problems,
    )?;
    Some(crate::next::Step::run(
        StepKind::Page,
        &[Source::Hgnc, Source::Reactome],
        Request::SearchPathway(search.at_offset(returned)),
        false,
    ))
}

fn section_steps(
    items: &[GeneItem],
    steps: &mut Vec<crate::next::Step>,
    problems: &mut Vec<biomcp_types::Problem>,
) {
    for item in items {
        if !item.more.is_empty()
            && let Some(GeneResolution::Resolved { gene, .. }) = &item.answer
        {
            let words = item
                .more
                .iter()
                .filter_map(|section| {
                    crate::next::checked(
                        section.to_string().parse(),
                        biomcp_types::Source::Hgnc,
                        problems,
                    )
                })
                .collect();
            if let Some(query) = crate::next::checked(
                GeneGet::with_sections(
                    vec![biomcp_types::GeneInput::HgncId(gene.hgnc_id)].into(),
                    words,
                ),
                biomcp_types::Source::Hgnc,
                problems,
            ) {
                let step = crate::next::Step::run(
                    StepKind::Section,
                    &get_sources(&query),
                    Request::GetGene(query),
                    false,
                );
                if steps.len() < 5 && !steps.contains(&step) {
                    steps.push(step);
                }
            }
        }
    }
}
pub(crate) fn search(
    query: &GeneSearch,
    items: &[GeneHeader],
    page: &PageInfo,
    source: &SourceOutcome,
    regions: bool,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    let mut steps = Vec::new();
    let limited = crate::next::over_limit(source);
    if limited {
        steps.push(sync(HGNC));
    }
    // Regions follow every gene row, so offer a separate view.
    if regions
        && let Some(regions) = crate::next::checked(
            query.regions_only(),
            biomcp_types::Source::ClinGen,
            problems,
        )
    {
        steps.push(crate::next::Step::run(
            StepKind::Section,
            &[biomcp_types::Source::ClinGen],
            Request::SearchGene(regions),
            false,
        ));
    }
    if !limited && hgnc_needs_recovery(source) {
        steps.push(retry(
            &[biomcp_types::Source::Hgnc],
            Request::SearchGene(query.clone()),
        ));
        steps.push(sync(HGNC));
    }
    if let Some(offset) = page.offset.checked_add(page.returned)
        && u64::from(offset) < page.total
    {
        steps.push(crate::next::Step::run(
            StepKind::Page,
            &[biomcp_types::Source::Hgnc],
            Request::SearchGene(query.at_offset(offset)),
            false,
        ));
    }
    if let Some(header) = items.first()
        && let Some(step) = get_id(header.gene.hgnc_id, problems)
    {
        steps.push(step);
    }
    steps
}

fn get_sources(query: &GeneGet) -> Vec<biomcp_types::Source> {
    use biomcp_types::{GeneSectionWord as Section, Source};
    let mut sources = vec![Source::Hgnc];
    for section in query.sections() {
        match section {
            Section::Protein => sources.push(Source::UniProt),
            Section::Civic => sources.push(Source::Civic),
            Section::ClinGen => sources.push(Source::ClinGen),
            Section::Gencc => sources.push(Source::Gencc),
            Section::ClinVar => sources.push(Source::ClinVar),
            Section::Constraint => sources.push(Source::Gnomad),
            Section::Expression => sources.push(Source::Hpa),
            Section::Pathways => sources.push(Source::Reactome),
            Section::Oncokb => sources.push(Source::Oncokb),
            Section::All => sources.extend([
                Source::UniProt,
                Source::Civic,
                Source::ClinGen,
                Source::Gencc,
                Source::ClinVar,
                Source::Gnomad,
                Source::Hpa,
                Source::Reactome,
                Source::Oncokb,
            ]),
        }
    }
    sources
}

/// A missed band has its own search. Other trailing text may have been intended as a section.
pub(super) fn absence(
    query: &GeneGet,
    items: &[GeneItem],
    source: &mut SourceOutcome,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<crate::next::Step> {
    let band = items
        .iter()
        .filter(|item| item.status == biomcp_types::Status::Absent)
        .find_map(|item| item.input.cytoband());
    if let Some(band) = band {
        source.guide(format!(
            "{band} is a cytogenetic band. Search by band to find its genes."
        ));
        let search = crate::next::checked(
            GeneSearch::new(None, Some(band), 10, 0),
            Source::Hgnc,
            problems,
        )?;
        return Some(crate::next::Step::run(
            StepKind::Configure,
            &[Source::Hgnc],
            Request::SearchGene(search),
            false,
        ));
    }
    if !items.iter().skip(1).any(|item| {
        item.status == biomcp_types::Status::Absent && matches!(item.input, GeneInput::Text(_))
    }) {
        return None;
    }
    let sections = biomcp_types::GeneSectionWord::ALL
        .iter()
        .copied()
        .map(<&str>::from)
        .collect::<Vec<_>>()
        .join(", ");
    source.notices.push(biomcp_types::SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "Some gene IDs were absent. If you meant a section, use {sections}. Run biomcp help get gene."
        ).into(),
        retry_after_seconds: None,
    });
    Some(crate::next::Step::new(
        StepKind::Configure,
        &[],
        Action::QueryHelp(Request::GetGene(query.clone())),
    ))
}
