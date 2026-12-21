use super::{empty, next};
use crate::{Ctx, Outcome, status};
use biodata::DeviceSubmission;
use biomcp_adapters::fda_pma;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiagnosticCard, DiagnosticGet, DiagnosticPmaCard, DiagnosticRegulatory,
    DiagnosticRegulatoryField, DiagnosticRegulatoryFragment, DiagnosticSearch, DiagnosticSection,
    DiagnosticSupplements, PageInfo, Problem, ProblemCode, Request, Source, Status, StepKind,
};
pub(super) fn get(cx: &Ctx<'_>, q: &DiagnosticGet) -> Outcome {
    if matches!(q.id(), biomcp_types::DiagnosticId::HumanitarianDevice(_)) {
        let mut out = empty(biomcp_types::DiagnosticCard::into_reply(q.clone(), None));
        let mut source = biomcp_adapters::registry::outcome(
            Source::FdaPma,
            biomcp_types::SourceStatus::Skipped(Some(biomcp_types::Reason::OutOfScope)),
        );
        source.guide(fda_pma::HUMANITARIAN_DEVICE_SCOPE);
        out.sources.push(source);
        status::item(&mut out, false, false, false);
        return out;
    }
    if q.section() == Some(DiagnosticSection::Summary) {
        return super::summary::get(cx, q);
    }
    let mut out = empty(biomcp_types::DiagnosticCard::into_reply(q.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&fda_pma::SPEC, deadline).fresh(cx.fresh);
    let result = fda_pma::get(&leg, q).and_then(|records| {
        let gap = records.revision_gap;
        let data_date = leg.retained_data_date();
        let missing = selected(&mut out, q, records, data_date.as_deref(), cx.fresh)?;
        Ok((gap, missing))
    });
    let ((gap, missing_supplement), error) = match result {
        Ok(notes) => (notes, None),
        Err(error) => ((None, None), Some(error)),
    };
    out.local = error.and_then(status::local);
    let mut source = status::source(Source::FdaPma, leg.finish(), error);
    if let Some(gap) = gap {
        source.guide(format!(
            "{gap} The requested rows are still returned, but they may not all come from one FDA \
             PMA release."
        ));
        let at = if out.page.is_some() {
            biodata::text!("/page")
        } else {
            biodata::text!("/result")
        };
        status::unread(&mut out, at, Source::FdaPma);
    }
    if let Some(note) = missing_supplement {
        source.guide(note);
    }
    out.sources.push(source);
    if error.is_some() {
        crate::status::item(&mut out, false, true, false);
    } else if out.status() == Status::Complete
        && out
            .sources
            .iter()
            .any(|source| source.state == biomcp_types::SourceState::Stale)
    {
        crate::status::item(&mut out, true, false, true);
    }
    command.finish(deadline.remaining());
    out
}
fn selected(
    out: &mut Outcome,
    q: &DiagnosticGet,
    records: fda_pma::Records,
    data_date: Option<&str>,
    fresh: bool,
) -> Result<Option<String>, biomcp_fetch::RequestError> {
    out.problems.extend(records.problems);
    if let Some(field) = records.identity_conflict {
        crate::status::item(out, false, true, false);
        out.problems.push(Problem {
            source: Source::FdaPma,
            record: Some(q.record().clone()),
            field: field.into(),
            code: ProblemCode::IdentityConflict,
        });
        return Err(biomcp_fetch::SourceError {
            source: Source::FdaPma,
            reason: biomcp_types::Reason::BadReply,
            status: Some(200),
            tls_cause: None,
            retry_after: None,
        }
        .into());
    }
    let selected = records.rows.iter().find(|row| {
        row.supplement_number
            .as_ref()
            .is_some_and(|cell| cell.as_str() == q.supplement().map_or("", |s| s.as_str()))
    });
    {
        let found = selected.is_some();
        crate::status::item(out, found, false, false);
    };
    let Some(row) = selected else {
        return Ok(Some(missing_record(out, q, data_date, fresh)));
    };
    match q.section() {
        None => card(out, q, row, fresh)?,
        Some(DiagnosticSection::Supplements) => {
            supplements(out, q, &records.rows, records.supplement_total, fresh)?
        }
        Some(DiagnosticSection::Regulatory) => regulatory(out, q, row, fresh)?,
        _ => {}
    }
    if !fresh {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[biomcp_types::Source::FdaPma],
            Request::GetDiagnostic(q.clone()),
            true,
        ));
    }
    Ok(None)
}
fn missing_record(
    out: &mut Outcome,
    q: &DiagnosticGet,
    data_date: Option<&str>,
    fresh: bool,
) -> String {
    let url = fda_pma::record_url(
        q.id().as_str(),
        q.supplement().map(biodata::PmaSupplement::as_str),
    );
    let copy_note = match data_date {
        Some(date) => {
            format!("not in openFDA's copy dated {date}; a later decision may not be there yet")
        }
        None => {
            "not in openFDA's copy (dataset date unknown); a later decision may not be there yet"
                .to_owned()
        }
    };
    if let Some(supplement) = q.supplement() {
        if let Some(query) = crate::next::checked(
            q.with_supplement(None)
                .and_then(|base| base.with_section(DiagnosticSection::Supplements)),
            Source::FdaPma,
            &mut out.problems,
        ) {
            next::push(
                out,
                StepKind::Configure,
                &[Source::FdaPma],
                Request::GetDiagnostic(query),
                fresh,
            );
        }
        return format!(
            "Supplement {supplement} for {} is {copy_note}. Check FDA's record at {url}. \
             List existing supplements with: get diagnostic {} supplements --source fda-pma",
            q.id(),
            q.id()
        );
    }
    format!("{} is {copy_note}. Check FDA's record at {url}.", q.id())
}
fn card(
    out: &mut Outcome,
    q: &DiagnosticGet,
    row: &DeviceSubmission,
    fresh: bool,
) -> Result<(), biomcp_fetch::RequestError> {
    let sections: Box<[_]> = if q.supplement().is_some() {
        vec![DiagnosticSection::Regulatory]
    } else {
        q.source().sections().to_vec()
    }
    .into();
    for section in &sections {
        if let Some(query) = crate::next::checked(
            q.with_section(*section),
            biomcp_types::Source::FdaPma,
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
    association(out, q, fresh);
    out.body = (DiagnosticCard::PmaSubmission(DiagnosticPmaCard {
        header: fda_pma::header(row)?,
        sections,
    }))
    .with_query(q.clone());
    Ok(())
}
fn association(out: &mut Outcome, q: &DiagnosticGet, fresh: bool) {
    let id = format!(
        "{}{}",
        q.id(),
        q.supplement().map_or(String::new(), |s| format!("/{s}"))
    );
    if let Some(search) = crate::next::checked(
        id.parse()
            .map_err(|_| biomcp_types::QueryInvalid::new(&["device_id"]))
            .and_then(DiagnosticSearch::companion),
        biomcp_types::Source::FdaCdx,
        &mut out.problems,
    ) {
        next::push(
            out,
            StepKind::Pivot,
            &[search.source().source()],
            Request::SearchDiagnostic(search),
            fresh,
        );
    }
}
fn page(out: &mut Outcome, q: &DiagnosticGet, returned: usize, total: u64, fresh: bool) {
    let returned = returned as u32;
    out.page = Some(PageInfo {
        offset: q.section_offset(),
        returned,
        total,
        pool: None,
        truncated: None,
    });
    if let Some(offset) = q.section_offset().checked_add(returned)
        && u64::from(offset) < total
    {
        next::push(
            out,
            StepKind::Page,
            &[q.source().source()],
            Request::GetDiagnostic(q.at_section_offset(offset)),
            fresh,
        );
    }
}
fn supplements(
    out: &mut Outcome,
    q: &DiagnosticGet,
    rows: &[DeviceSubmission],
    native_total: Option<u64>,
    fresh: bool,
) -> Result<(), biomcp_fetch::RequestError> {
    let rows: Vec<_> = rows
        .iter()
        .filter(|row| {
            row.supplement_number
                .as_ref()
                .is_some_and(|s| !s.as_str().is_empty())
        })
        .collect();
    let offset = native_total.map_or(q.section_offset(), |_| 0);
    let items = rows
        .iter()
        .skip(offset as usize)
        .take(q.section_limit() as usize)
        .map(|row| fda_pma::header(row))
        .collect::<Result<Vec<_>, _>>()?;
    for row in &items {
        if let Some(query) = crate::next::checked(
            row.submission
                .supplement_number
                .as_ref()
                .map(|supplement| supplement.as_str().parse())
                .transpose()
                .map_err(|_| biomcp_types::QueryInvalid::new(&["supplement"]))
                .and_then(|supplement| q.with_supplement(supplement)),
            biomcp_types::Source::FdaPma,
            &mut out.problems,
        ) {
            next::push(
                out,
                StepKind::Disambiguate,
                &[query.source().source()],
                Request::GetDiagnostic(query),
                fresh,
            );
        }
    }
    page(
        out,
        q,
        items.len(),
        native_total.unwrap_or(rows.len() as u64),
        fresh,
    );
    out.body = (DiagnosticSupplements {
        items: items.into(),
        count_unit: None,
        distinct_id_total: None,
    })
    .with_query(q.clone());
    Ok(())
}
fn regulatory(
    out: &mut Outcome,
    q: &DiagnosticGet,
    row: &DeviceSubmission,
    fresh: bool,
) -> Result<(), biomcp_fetch::RequestError> {
    let all = fda_pma::fragments(row);
    let total = all.len();
    let mut items = Vec::new();
    let mut bytes = 0;
    for (index, text) in all
        .into_iter()
        .enumerate()
        .skip(q.section_offset() as usize)
        .take(q.section_limit() as usize)
    {
        let size = text.as_deref().map_or(0, fda_pma::escaped_bytes);
        if !items.is_empty() && bytes + size > 6144 {
            break;
        }
        bytes += size;
        items.push(DiagnosticRegulatoryFragment {
            submission: fda_pma::header(row)?,
            metadata: fda_pma::regulatory(row),
            field: DiagnosticRegulatoryField::ApprovalOrderStatement,
            offset: index as u32,
            total: total as u32,
            text: text.map(Into::into),
        });
    }
    page(out, q, items.len(), total as u64, fresh);
    out.body = (DiagnosticRegulatory {
        items: items.into(),
        count_unit: None,
        distinct_id_total: None,
    })
    .with_query(q.clone());
    Ok(())
}
