use super::{empty, finish, next, unsupported};
use crate::{Ctx, Outcome, status};
use biodata::{GtrConditionRow, GtrGeneRow, GtrTestId, GtrTestRelation, Text};
use biomcp_adapters::gtr;
use biomcp_fetch::RequestError;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiagnosticCard, DiagnosticConditions, DiagnosticCountUnit, DiagnosticGenes, DiagnosticGet,
    DiagnosticGetSource, DiagnosticId, DiagnosticMethods, DiagnosticSection, PageInfo, Request,
    Source, StepKind,
};
use std::collections::BTreeSet;
/// Read a diagnostic record or an independently paged native section.
pub(crate) fn get(cx: &Ctx<'_>, q: &DiagnosticGet) -> Outcome {
    if let Some(id) = q.recall_number() {
        return super::recall::get(cx, q, id);
    }
    if q.source() == DiagnosticGetSource::WhoIvd {
        return super::who::get(cx, q);
    }
    if q.source() == DiagnosticGetSource::Fda510k {
        return super::clearance::get(cx, q);
    }
    if q.source() == DiagnosticGetSource::FdaPma {
        return super::pma::get(cx, q);
    }
    gtr_get(cx, q)
}

fn gtr_get(cx: &Ctx<'_>, q: &DiagnosticGet) -> Outcome {
    let mut out = empty(DiagnosticCard::into_reply(q.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&gtr::SPEC, deadline);
    let guidance = match q.id() {
        DiagnosticId::Gtr(id) => gtr::get(&leg, q, id)
            .and_then(|record| describe_record(&mut out, q, q.clone(), id, record, cx.fresh)),
        DiagnosticId::GtrAccession(accession) => gtr::get_accession(&leg, q, accession)
            .and_then(|record| describe_accession(&mut out, q, accession, record, cx.fresh))
            .map(Some),
        _ => return unsupported(Source::FdaPma, out),
    };
    let (error, message) = match guidance {
        Ok(message) => (None, message),
        Err(error) => (Some(error), None),
    };
    finish(&mut out, leg, error);
    if let Some(message) = message
        && let Some(source) = out.sources.last_mut()
    {
        source.guide(message);
    }
    command.finish(deadline.remaining());
    out
}

fn describe_record(
    out: &mut Outcome,
    echo: &DiagnosticGet,
    exact: DiagnosticGet,
    id: &GtrTestId,
    record: gtr::Record,
    fresh: bool,
) -> Result<Option<Box<str>>, RequestError> {
    if let Some(problem) = record.conflict {
        out.problems.push(problem);
        return Ok(None);
    }
    let query = pinned(exact, record.info.content_revision.as_deref())?;
    let non_current = record
        .card
        .as_ref()
        .is_some_and(|card| &*card.details.native_status.now_current == "0");
    selected(out, echo, &query, id, record, fresh);
    Ok(non_current.then(|| "GTR marks this exact test version as non-current.".into()))
}

fn describe_accession(
    out: &mut Outcome,
    q: &DiagnosticGet,
    accession: &Text,
    record: gtr::Accession,
    fresh: bool,
) -> Result<Box<str>, RequestError> {
    let message = match record {
        gtr::Accession::Current(id, record) => {
            let conflict = record.conflict.is_some();
            describe_record(out, q, q.with_gtr_version(&id), &id, *record, fresh)?;
            if conflict {
                format!("GTR lists conflicting records for current version {id}.")
            } else {
                format!("GTR resolved {accession} to current version {id}.")
            }
        }
        gtr::Accession::Historical { version, revision } => {
            let id = &version.header.id;
            let deletion_date = &version.details.test_deletion_date;
            let exact = pinned(q.with_gtr_version(id), revision.as_deref())?;
            status::item(out, false, false, false);
            next::push(
                out,
                StepKind::Configure,
                &[Source::Gtr],
                Request::GetDiagnostic(exact),
                fresh,
            );
            let date = if deletion_date.is_empty() {
                String::new()
            } else {
                format!(" GTR reports a deletion date of {deletion_date}.")
            };
            format!(
                "GTR has no current version for {accession}. Historical lookup: {id}, the last recorded version.{date}"
            )
        }
        gtr::Accession::Missing => {
            status::item(out, false, false, false);
            format!("GTR has no version records for {accession}.")
        }
        gtr::Accession::Conflict => {
            format!(
                "GTR lists more than one current version for {accession}. Supply an exact version."
            )
        }
    };
    Ok(message.into())
}

fn pinned(query: DiagnosticGet, revision: Option<&str>) -> Result<DiagnosticGet, RequestError> {
    let Some(revision) = revision else {
        return Ok(query);
    };
    let revision = revision
        .parse()
        .map_err(|_| biomcp_fetch::bad_reply(Source::Gtr, None))?;
    Ok(query.with_bundle_revision(revision))
}

fn selected(
    out: &mut Outcome,
    echo: &DiagnosticGet,
    q: &DiagnosticGet,
    id: &GtrTestId,
    record: gtr::Record,
    fresh: bool,
) {
    out.include_refusals(record.refusals);
    status::append(&mut out.problems, record.problems);
    let found = record.card.is_some() || q.section().is_some() && !record.relations.is_empty();
    status::item(out, found, false, false);
    let count_unit = (record.label_genes.is_empty() && record.label_conditions.is_empty())
        .then_some(DiagnosticCountUnit::NativeRelationRows);
    match q.section() {
        None => {
            if let Some(card) = &record.card {
                for &section in &card.sections {
                    if let Some(query) = crate::next::checked(
                        q.with_section(section),
                        biomcp_types::Source::Gtr,
                        &mut out.problems,
                    ) {
                        next::push(
                            out,
                            StepKind::Section,
                            &[query.source().source()],
                            Request::GetDiagnostic(query),
                            fresh,
                        );
                    }
                }
            }
            out.body = biomcp_types::DiagnosticCard::into_reply(
                echo.clone(),
                record.card.map(|v| DiagnosticCard::GtrTest(Box::new(v))),
            );
        }
        Some(DiagnosticSection::Genes) => {
            let rows = gene_rows(record.relations, record.label_genes);
            genes(out, echo, q, id, rows, count_unit, fresh);
        }
        Some(DiagnosticSection::Conditions) => {
            let rows = condition_rows(record.relations, record.label_conditions);
            conditions(out, echo, q, id, rows, count_unit, fresh);
        }
        Some(DiagnosticSection::Methods) => {
            let total = record.methods.len();
            let items = record
                .methods
                .into_iter()
                .skip(q.section_offset() as usize)
                .take(q.section_limit() as usize)
                .collect::<Box<[_]>>();
            page(out, q, items.len(), total, fresh);
            out.body = (DiagnosticMethods {
                items,
                count_unit: Some(biomcp_types::DiagnosticCountUnit::NativeMethodEntries),
                distinct_id_total: None,
            })
            .with_query(echo.clone());
        }
        _ => {}
    }
}
fn page(out: &mut Outcome, q: &DiagnosticGet, returned: usize, total: usize, fresh: bool) {
    out.page = Some(PageInfo {
        offset: q.section_offset(),
        returned: returned as u32,
        total: total as u64,
        pool: None,
        truncated: None,
    });
    if (q.section_offset() as usize) + returned < total {
        next::push(
            out,
            StepKind::Page,
            &[q.source().source()],
            Request::GetDiagnostic(q.at_section_offset(q.section_offset() + returned as u32)),
            fresh,
        );
    }
}

fn relation_page(out: &mut Outcome, q: &DiagnosticGet, returned: usize, total: usize, fresh: bool) {
    if total == 0
        && matches!(
            out.status(),
            biomcp_types::Status::Complete | biomcp_types::Status::Partial
        )
    {
        status::item(out, true, false, true);
        status::missing(out, biodata::text!("/result/items"), Source::Gtr, None);
    }
    page(out, q, returned, total, fresh);
}

fn gene_rows(relations: Vec<GtrTestRelation>, labels: Vec<GtrGeneRow>) -> Vec<GtrGeneRow> {
    relations
        .into_iter()
        .filter_map(|row| match row {
            GtrTestRelation::Gene(gene) => Some(gene.into()),
            _ => None,
        })
        .chain(labels)
        .collect()
}

fn condition_rows(
    relations: Vec<GtrTestRelation>,
    labels: Vec<GtrConditionRow>,
) -> Vec<GtrConditionRow> {
    relations
        .into_iter()
        .filter_map(|row| match row {
            GtrTestRelation::Condition(condition) => Some(condition.into()),
            _ => None,
        })
        .chain(labels)
        .collect()
}

fn genes(
    out: &mut Outcome,
    echo: &DiagnosticGet,
    q: &DiagnosticGet,
    test_id: &GtrTestId,
    rows: Vec<GtrGeneRow>,
    count_unit: Option<DiagnosticCountUnit>,
    fresh: bool,
) {
    let distinct_id_total = Some(
        rows.iter()
            .filter_map(|r| r.gene.ncbi_gene_id())
            .map(|id| id.to_string())
            .collect::<BTreeSet<_>>()
            .len() as u64,
    );
    let total = rows.len();
    let items: Box<[_]> = rows
        .into_iter()
        .skip(q.section_offset() as usize)
        .take(q.section_limit() as usize)
        .collect();
    let mut seen = BTreeSet::new();
    for id in items
        .iter()
        .filter_map(|r| r.gene.ncbi_gene_id())
        .filter(|id| seen.insert(id.to_string()))
    {
        if let Some(input) = crate::next::checked(
            biomcp_types::GeneInput::new(&id.to_string()),
            biomcp_types::Source::Gtr,
            &mut out.problems,
        ) && let Some(query) = crate::next::checked(
            biomcp_types::GeneGet::new(vec![input].into()),
            biomcp_types::Source::Gtr,
            &mut out.problems,
        ) {
            next::push(
                out,
                StepKind::Disambiguate,
                &[biomcp_types::Source::Hgnc],
                Request::GetGene(query),
                fresh,
            );
        }
    }
    relation_page(out, q, items.len(), total, fresh);
    out.body = (DiagnosticGenes {
        test_id: test_id.clone(),
        items,
        count_unit,
        distinct_id_total,
    })
    .with_query(echo.clone());
}

fn conditions(
    out: &mut Outcome,
    echo: &DiagnosticGet,
    q: &DiagnosticGet,
    test_id: &GtrTestId,
    rows: Vec<GtrConditionRow>,
    count_unit: Option<DiagnosticCountUnit>,
    fresh: bool,
) {
    let distinct_id_total = Some(
        rows.iter()
            .filter_map(|r| r.condition.id.as_ref())
            .map(ToString::to_string)
            .collect::<BTreeSet<_>>()
            .len() as u64,
    );
    let total = rows.len();
    let items = rows
        .into_iter()
        .skip(q.section_offset() as usize)
        .take(q.section_limit() as usize)
        .collect::<Box<[_]>>();
    relation_page(out, q, items.len(), total, fresh);
    out.body = (DiagnosticConditions {
        test_id: test_id.clone(),
        items,
        count_unit,
        distinct_id_total,
    })
    .with_query(echo.clone());
}
