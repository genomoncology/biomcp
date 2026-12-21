use super::page::{empty, page_info, run};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::monarch;
use biomcp_fetch::RequestError;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiseaseGenes, DiseaseGet, DiseasePhenotypes, DiseaseSection, GeneGet, GeneInput, Reason,
    ReplyData, Request, Source, StepKind,
};
/// Read one native association page for a MONDO ID, or for the MONDO record that MyDisease finds
/// cross-referencing another ID. An obsolete entity can use OLS for its replacement.
pub(crate) fn get(cx: &Ctx<'_>, query: &DiseaseGet, id: &biodata::Curie) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut mapped = None;
    let mut out = empty(body(query, Vec::new(), Box::default(), None));
    let id = if id.as_str().starts_with("MONDO:") {
        id.clone()
    } else {
        let Some(card) = super::mydisease::mondo(cx, query, id, deadline, &mut out) else {
            command.finish(deadline.remaining());
            return out;
        };
        if super::obsolete::card(&mut out, query, &card, Source::MyDisease) {
            command.finish(deadline.remaining());
            return out;
        }
        mapped = Some(out);
        card.returned_id
    };
    let id = &id;
    let leg = cx.fetch.leg(&monarch::SPEC, deadline).fresh(cx.fresh);
    let reply = monarch::associations(&leg, query, id);
    let held = crate::obsolete::monarch_retirement(&leg, id.as_str(), &reply);
    let unknown =
        |e: &RequestError| matches!(e, RequestError::Source(s) if s.reason == Reason::NotFound);
    let error = held.err().filter(|e| reply.is_err() || !unknown(e));
    let mut out = empty(body(query, Vec::new(), Box::default(), None));
    // The MyDisease read that named the MONDO record stays first, with its mapping notice.
    if let Some(resolved) = mapped {
        out.sources = resolved.sources;
        out.problems = resolved.problems;
    }
    let mut source = status::source(Source::Monarch, leg.finish(), error);
    source
        .notices
        .extend(monarch::disease_scope(query.section()));
    if matches!(held, Ok(None)) {
        source.guide(crate::obsolete::MONARCH_UNCHECKED);
    }
    out.sources.push(source);
    out.local = error.and_then(status::local);
    if matches!(held, Ok(Some(true))) {
        super::obsolete::monarch(cx, deadline, query, id, &mut out);
        command.finish(deadline.remaining());
        return out;
    }
    match reply {
        Ok(page) => {
            let unchecked_empty = page.total == 0 && matches!(held, Ok(None));
            apply_page(&mut out, query, page);
            match held {
                // Monarch holds the disease: no associations is a complete answer.
                Ok(_) => status::item(&mut out, true, false, unchecked_empty),
                Err(e) => status::item(&mut out, false, !unknown(&e), false),
            }
        }
        Err(_) => status::item(&mut out, false, true, false),
    }
    super::page::record_problem(&mut out, query, Source::Monarch);
    command.finish(deadline.remaining());
    out
}

fn apply_page(out: &mut Outcome, query: &DiseaseGet, page: monarch::Page) {
    out.include_refusals(page.refusals);
    status::native_page(
        out,
        Source::Monarch,
        query.section_offset(),
        query.section_limit(),
        Some(page.total),
        page.received,
    );
    out.problems.extend(page.problems);
    let returned = page.items.len() as u32;
    out.page = Some(page_info(query.section_offset(), returned, page.total));
    if query.section() == Some(DiseaseSection::Genes) {
        gene_steps(out, &page.items);
    }
    if page.received > 0
        && u64::from(query.section_offset()) + u64::from(page.received) < page.total
    {
        out.next.push(crate::next::Step::new(
            StepKind::Page,
            &[Source::Monarch],
            run(Request::GetDisease(query.at_section_offset(
                query.section_offset().saturating_add(page.received),
            ))),
        ));
    }
    out.body = body(
        query,
        page.items,
        page.components,
        page.metadata
            .fetched
            .and_then(|value| (value >= 0).then_some(value.cast_unsigned())),
    );
}

fn body(
    query: &DiseaseGet,
    items: Vec<biomcp_types::DiseaseAssociationItem>,
    components: Box<[biomcp_types::ComponentLabel]>,
    fetched: Option<u64>,
) -> ReplyData {
    if query.section() == Some(DiseaseSection::Genes) {
        (DiseaseGenes {
            items: items.into(),
            components,
            fetched,
        })
        .with_query(query.clone())
    } else {
        (DiseasePhenotypes {
            items: items.into(),
            components,
            fetched,
        })
        .with_query(query.clone())
    }
}
fn gene_steps(out: &mut Outcome, items: &[biomcp_types::DiseaseAssociationItem]) {
    for row in items {
        let id = &row.association.subject.id;
        let id = id.to_string();
        if let Some(query) = gene_query(&id, &mut out.problems) {
            let step = crate::next::Step::new(
                StepKind::Disambiguate,
                &[biomcp_types::Source::Hgnc],
                run(Request::GetGene(query)),
            );
            if !out.next.contains(&step) {
                out.next.push(step);
            }
        }
    }
}

/// Accept only an identifier the existing gene command understands, without symbol repair.
pub(crate) fn gene_query(id: &str, problems: &mut Vec<biomcp_types::Problem>) -> Option<GeneGet> {
    let input = if let Some(value) = id.strip_prefix("NCBIGene:") {
        crate::next::checked(
            value.parse::<biodata::NcbiGeneId>(),
            Source::Monarch,
            problems,
        )
        .map(GeneInput::EntrezId)?
    } else if id.starts_with("HGNC:")
        || id.starts_with("ENSG")
        || id.bytes().all(|byte| byte.is_ascii_digit())
    {
        crate::next::checked(GeneInput::new(id), Source::Monarch, problems)?
    } else {
        return None;
    };
    crate::next::checked(GeneGet::new(vec![input].into()), Source::Monarch, problems)
}
