//! Spell each provider's typed continuation without changing source identity or page selectors.
use crate::Action;
use biomcp_types::Paged;

use biomcp_types::{
    Problem, Request, Section, Source, SourceNotice, SourceOutcome, StepKind, VariantGet,
    VariantHeader, VariantResolution,
};

pub(super) fn alternate_build(
    fetch: &biomcp_fetch::Fetch,
    query: &VariantGet,
    resolution: VariantResolution,
    sources: &mut [SourceOutcome],
    problems: &mut Vec<Problem>,
) -> Option<crate::next::Step> {
    if resolution != VariantResolution::Absent
        || !query.build_defaulted()
        || !query.input().single_base_coordinate()
    {
        return None;
    }
    let source = sources.iter_mut().find(|s| s.source == Source::MyVariant)?;
    source.notices.push(SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "{} was assumed because no genome build was supplied.",
            query.myvariant_build()
        )
        .into(),
        retry_after_seconds: None,
    });
    let retry = crate::next::checked(
        query.with_build(biodata::Build::GRCh37),
        source.source,
        problems,
    )?;
    Some(crate::next::Step::run(
        StepKind::Configure,
        &super::next_sources(fetch, &retry),
        Request::GetVariant(retry),
        false,
    ))
}

pub(super) fn collect(
    fetch: &biomcp_fetch::Fetch,
    candidates: &[VariantHeader],
    next: &mut Vec<crate::next::Step>,
) {
    for candidate in candidates {
        let Some(sections) = candidate.sections.as_deref() else {
            continue;
        };
        for (source, section) in [
            (Source::ClinVar, &sections.clinvar),
            (Source::Erepo, &sections.erepo),
        ] {
            let Some(section) = section else { continue };
            if let Section::Data { data, .. } = section
                && let Some(query) = &data.next
            {
                push(
                    next,
                    StepKind::Page,
                    &[source],
                    Request::VariantAssertions(query.clone()),
                );
            }
        }
        if let Some(query) =
            data(sections.gwas.as_ref()).and_then(|gwas| gwas.continuation.as_ref())
        {
            push(
                next,
                StepKind::Page,
                &super::next_sources(fetch, query),
                Request::GetVariant(query.clone()),
            );
        }
        for query in [
            data(sections.civic.as_ref()).and_then(|d| d.next.as_ref()),
            data(sections.hotspots.as_ref()).and_then(|d| d.next.as_ref()),
        ]
        .into_iter()
        .flatten()
        {
            push(
                next,
                StepKind::Page,
                &super::next_sources(fetch, query),
                Request::GetVariant(query.clone()),
            );
        }
        if let Some(civic) = data(sections.civic.as_ref()) {
            civic_steps(fetch, civic, next);
        }
        if let Some(alphagenome) = data(sections.alphagenome.as_ref()) {
            for query in alphagenome
                .scorers
                .iter()
                .filter_map(|scorer| scorer.next.as_ref())
            {
                push(
                    next,
                    StepKind::Page,
                    &super::next_sources(fetch, query),
                    Request::GetVariant(query.clone()),
                );
            }
        }
    }
}
/// Near-name profiles to choose among, then each profile's claim pages.
fn civic_steps(
    fetch: &biomcp_fetch::Fetch,
    civic: &biomcp_types::VariantCivic,
    next: &mut Vec<crate::next::Step>,
) {
    let near = civic
        .near
        .iter()
        .map(|query| (StepKind::Disambiguate, query));
    let pages = civic
        .profiles
        .iter()
        .flat_map(|profile| [&profile.evidence_page.next, &profile.assertion_page.next])
        .flatten()
        .map(|query| (StepKind::Page, query));
    for (kind, query) in near.chain(pages) {
        push(
            next,
            kind,
            &super::next_sources(fetch, query),
            Request::GetVariant(query.clone()),
        );
    }
}
fn data<T>(section: Option<&Section<T>>) -> Option<&T> {
    match section? {
        Section::Data { data, .. } => Some(data),
        _ => None,
    }
}
fn push(next: &mut Vec<crate::next::Step>, kind: StepKind, sources: &[Source], request: Request) {
    let action = Action::Run {
        request,
        fresh: false,
    };
    if !next.iter().any(|step| step.1 == action) {
        next.push(crate::next::Step::new(kind, sources, action));
    }
}

pub(super) fn next(
    fetch: &biomcp_fetch::Fetch,
    query: &VariantGet,
    resolution: VariantResolution,
    candidates: &[VariantHeader],
    page: Option<&biomcp_types::PageInfo>,
    (myvariant_build, rejected): (Option<biodata::Build>, &[biodata::Text]),
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    let mut next = Vec::new();
    if resolution == VariantResolution::Candidates
        || resolution == VariantResolution::Resolved
            && candidates.iter().any(|row| {
                row.source == Source::MyVariant
                    && row.record.entry.id.as_str() != query.input().as_str()
            })
    {
        for row in candidates {
            // An unchecked search or registry lookup would restore the discarded number.
            if rejected.contains(&row.record.entry.id)
                && super::identity::native_build(row).is_none()
            {
                continue;
            }
            if let Some((request, sources)) =
                candidate_request(fetch, query, resolution, row, myvariant_build, problems)
            {
                push(&mut next, StepKind::Disambiguate, &sources, request);
            }
        }
    }
    if let Some(page) = page
        && (page.offset as u64 + page.returned as u64) < page.total
    {
        next.push(crate::next::Step::run(
            StepKind::Page,
            &super::next_sources(fetch, query),
            Request::GetVariant(query.at_offset(page.offset + page.returned)),
            false,
        ));
    }
    if query.sections().is_empty()
        && !query.input().clinvar_archive_lookup()
        && candidates.iter().any(|candidate| {
            candidate
                .sections
                .as_ref()
                .is_none_or(|sections| sections.clinvar.is_none())
        })
    {
        let section = query
            .clone()
            .with_sections(vec![biomcp_types::VariantSection::Clinvar].into());
        next.push(crate::next::Step::run(
            StepKind::Section,
            &super::next_sources(fetch, &section),
            Request::GetVariant(section),
            false,
        ));
    }
    collect(fetch, candidates, &mut next);
    if query.input().namespace() == biomcp_types::VariantNamespace::Rs {
        for gene in candidates.iter().flat_map(|row| &row.identity.genes) {
            push(
                &mut next,
                StepKind::Pivot,
                &[Source::PubMed],
                Request::SearchArticle(biomcp_types::ArticleSearch::for_gene(
                    biomcp_types::GeneInput::Text(gene.label().clone()),
                )),
            );
        }
    }
    next
}

fn candidate_request(
    fetch: &biomcp_fetch::Fetch,
    query: &VariantGet,
    resolution: VariantResolution,
    row: &VariantHeader,
    myvariant_build: Option<biodata::Build>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<(Request, Vec<Source>)> {
    if super::identity::requested(query)
        || row.source == Source::MyVariant && super::identity::native_build(row).is_none()
    {
        let (request, source) = super::identity::choice(row, myvariant_build, problems)?;
        let (request, sources) = match request {
            Request::GetVariant(q) if resolution == VariantResolution::Candidates => {
                let q = q.with_sections(query.sections().into());
                let sources = super::next_sources(fetch, &q);
                (Request::GetVariant(q), sources)
            }
            request => (request, vec![source]),
        };
        return Some((request, sources));
    }
    let input = crate::next::checked(row.record.entry.id.as_str().parse(), row.source, problems)?;
    let query = crate::next::checked(
        VariantGet::new(input, query.resolver(), super::identity::native_build(row)),
        row.source,
        problems,
    )?;
    let sources = super::next_sources(fetch, &query);
    Some((Request::GetVariant(query), sources))
}
