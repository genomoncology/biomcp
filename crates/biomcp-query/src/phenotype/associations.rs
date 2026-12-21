//! Exact direct source association pages, without joins or clinical inference.
use super::{empty, problem, recovery, run};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::monarch;
use biomcp_fetch::RequestError;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiseaseGet, PageInfo, PhenotypeDiseases, PhenotypeGenes, PhenotypeGet, PhenotypeSection,
    Reason, ReplyData, Request, Source, StepKind,
};
pub(super) fn get(cx: &Ctx<'_>, q: &PhenotypeGet) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&monarch::SPEC, deadline).fresh(cx.fresh);
    let reply = monarch::phenotype::associations::get(&leg, q);
    let held = crate::obsolete::monarch_retirement(&leg, q.id().as_str(), &reply);
    let unknown =
        |e: &RequestError| matches!(e, RequestError::Source(s) if s.reason == Reason::NotFound);
    let error = held.err().filter(|e| reply.is_err() || !unknown(e));
    let mut out = empty(body(q, Vec::new(), Box::default(), None));
    let mut source = status::source(Source::Monarch, leg.finish(), error);
    source.notices.push(monarch::phenotype_scope());
    if matches!(held, Ok(None)) {
        source.guide(crate::obsolete::MONARCH_UNCHECKED);
    }
    out.sources.push(source);
    let record: Option<biodata::Text> = q.id().as_str().parse().ok();
    out.local = error.and_then(status::local);
    if let Ok(page) = reply {
        out.include_refusals(page.refusals);
        crate::status::native_page(
            &mut out,
            Source::Monarch,
            q.section_offset(),
            q.section_limit(),
            Some(page.total),
            page.received,
        );
        out.problems.extend(page.problems);
        let alternate = page.total == 0
            && matches!(&held, Err(e) if unknown(e))
            && super::obsolete::alternate(cx, deadline, q, &mut out);
        if matches!(held, Ok(Some(true))) {
            super::obsolete::monarch(cx, deadline, q, &mut out, record.clone());
        } else if !alternate {
            let returned = page.items.len() as u32;
            out.page = Some(PageInfo {
                offset: q.section_offset(),
                returned,
                total: page.total,
                pool: None,
                truncated: None,
            });
            pivots(&mut out, q, &page.items);
            if page.received > 0
                && u64::from(q.section_offset()) + u64::from(page.received) < page.total
            {
                out.next.push(crate::next::Step::new(
                    StepKind::Page,
                    &[Source::Monarch],
                    run(Request::GetPhenotype(q.at_section_offset(
                        q.section_offset().saturating_add(page.received),
                    ))),
                ));
            }
            let unchecked_empty = page.total == 0 && matches!(held, Ok(None));
            out.body = body(
                q,
                page.items,
                page.components,
                page.metadata
                    .fetched
                    .and_then(|value| u64::try_from(value).ok()),
            );
            match held {
                // Monarch holds the term: no direct associations is a complete answer.
                Err(e) => {
                    let unchecked = out.sources.iter().any(|source| {
                        source.source == Source::Hpo
                            && matches!(source.state, biomcp_types::SourceState::Failed)
                    });
                    crate::status::item(&mut out, false, !unknown(&e) || unchecked, false);
                }
                _ => crate::status::item(&mut out, true, false, unchecked_empty),
            }
        }
    }
    problem(&mut out, Source::Monarch, record);
    recovery(&mut out, Request::GetPhenotype(q.clone()));
    command.finish(deadline.remaining());
    out
}
fn body(
    q: &PhenotypeGet,
    items: Vec<biomcp_types::DiseaseAssociationItem>,
    components: Box<[biomcp_types::ComponentLabel]>,
    fetched: Option<u64>,
) -> ReplyData {
    if q.section() == Some(PhenotypeSection::Genes) {
        (PhenotypeGenes {
            items: items.into(),
            components,
            fetched,
            direct: true,
        })
        .with_query(q.clone())
    } else {
        (PhenotypeDiseases {
            items: items.into(),
            components,
            fetched,
            direct: true,
        })
        .with_query(q.clone())
    }
}
fn pivots(out: &mut Outcome, q: &PhenotypeGet, rows: &[biomcp_types::DiseaseAssociationItem]) {
    for row in rows {
        let id = &row.association.subject.id;
        let id = id.to_string();
        let request = if q.section() == Some(PhenotypeSection::Genes) {
            crate::disease::monarch::gene_query(&id, &mut out.problems).map(Request::GetGene)
        } else {
            if biomcp_adapters::mydisease::supported_id(&id) {
                crate::next::checked(
                    id.parse::<biodata::Curie>(),
                    Source::Monarch,
                    &mut out.problems,
                )
                .and_then(|id| {
                    crate::next::checked(
                        DiseaseGet::from_id(id),
                        Source::Monarch,
                        &mut out.problems,
                    )
                })
                .map(Request::GetDisease)
            } else {
                None
            }
        };
        if let Some(request) = request {
            let step = crate::next::Step::new(
                StepKind::Pivot,
                &[if q.section() == Some(PhenotypeSection::Genes) {
                    Source::Hgnc
                } else {
                    Source::MyDisease
                }],
                run(request),
            );
            if !out.next.contains(&step) {
                out.next.push(step);
            }
        }
    }
}
