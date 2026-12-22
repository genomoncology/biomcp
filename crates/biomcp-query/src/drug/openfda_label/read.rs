//! Share one source read across requested headings for a label, reading DailyMed SPL XML
//! when openFDA confirms it does not carry the set.
use super::{
    SOURCE, boxed_warning, currency,
    section::{fail_source, select},
};
use crate::status;
use crate::{Ctx, Outcome};
use biodata::DrugId;
use biomcp_adapters::{dailymed, openfda_label as source};
use biomcp_fetch::Deadline;
use biomcp_types::{DrugGet, DrugSection, DrugSource, ReplyBody, Section, Source};

/// Approximate per-part JSON envelope overhead in multi-part `--find` replies so total reply
/// bytes stay comfortably below ~18 KiB at the default 16 KiB label budget.
const FIND_PART_OVERHEAD: usize = 700;

/// Read each SPL set once, with one source budget across the request.
pub(in crate::drug) fn get(cx: &Ctx<'_>, queries: &[DrugGet], check: bool) -> Vec<Outcome> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let multi = queries.len() > 1;
    let mut left = cx.label_bytes;
    let outcomes = queries
        .chunk_by(|a, b| a.input() == b.input())
        .flat_map(|group| read(cx, group, deadline, check, multi, &mut left))
        .collect();
    command.finish(deadline.remaining());
    outcomes
}

/// Read one SPL record once and answer each query that names it, such as one per label heading.
fn read(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    deadline: Deadline<'_>,
    check: bool,
    multi: bool,
    left: &mut usize,
) -> Vec<Outcome> {
    let Some(first) = queries.first() else {
        return Vec::new();
    };
    let mut out = empty(first);
    if !first.supports_sections() {
        return queries
            .iter()
            .map(|query| super::super::unsupported(DrugSource::OpenfdaLabel, empty(query)))
            .collect();
    }
    let id = match first.native_input() {
        Ok(id) => id,
        Err(_) => {
            return queries
                .iter()
                .map(|query| super::super::rejected_input(query.source(), "input", empty(query)))
                .collect();
        }
    };
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let (page, error) = match source::get(&leg, &id) {
        Ok(page) => (Some(page), None),
        Err(error) => (None, Some(error)),
    };
    out.local = error.and_then(status::local);
    out.sources
        .push(status::source(SOURCE, leg.finish(), error));
    let Some(page) = page else {
        return queries.iter().map(|query| fork(&out, query)).collect();
    };
    out.problems.extend(page.problems);
    out.include_refusals(page.window.refusals());
    if let Some(source) = out.sources.first_mut() {
        source.count = Some(page.window.total().unwrap_or(0));
        source.retrieved_count = Some(page.window.rows.len() as u32);
    }
    if let Some(record) = page.window.rows.first() {
        crate::status::item(&mut out, true, false, false);
        let mut outcomes = answer_queries(
            cx,
            queries,
            record,
            page.metadata.fetched,
            &out,
            multi,
            left,
        );
        // A bare set-ID get returns an identity card without prescribing information.
        if check && first.sections() == [DrugSection::Label] {
            currency::check(cx, deadline, &id, &mut outcomes);
        }
        return outcomes;
    }
    if out.dropped {
        return queries
            .iter()
            .map(|query| {
                let mut part = fork(&out, query);
                crate::status::item(&mut part, false, false, false);
                part
            })
            .collect();
    }
    read_dailymed(cx, queries, &id, deadline, &mut out, multi, left)
}

/// Read the SPL XML directly from DailyMed when openFDA confirmed it has no copy of the set.
fn read_dailymed(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    id: &DrugId,
    deadline: Deadline<'_>,
    out: &mut Outcome,
    multi: bool,
    left: &mut usize,
) -> Vec<Outcome> {
    let dm_leg = cx
        .fetch
        .leg(&dailymed::LABEL_SPEC, deadline)
        .fresh(cx.fresh);
    let read = dailymed::spl(&dm_leg, id);
    let dm_err = read.as_ref().err().copied();
    let mut dm_source = status::source(Source::Dailymed, dm_leg.finish(), dm_err);
    match read {
        Ok(Some(spl)) => {
            if let Some(openfda) = out.sources.first_mut() {
                openfda.guide("openFDA does not carry this label; read from DailyMed.");
            }
            dm_source.count = Some(1);
            dm_source.retrieved_count = Some(1);
            out.sources.push(dm_source);
            out.problems.extend(spl.record.problems().iter().cloned());
            crate::status::item(out, true, false, false);
            answer_queries(
                cx,
                queries,
                &spl.record,
                spl.metadata.fetched,
                out,
                multi,
                left,
            )
        }
        Ok(None) => {
            dm_source.count = Some(0);
            dm_source.retrieved_count = Some(0);
            out.sources.push(dm_source);
            queries
                .iter()
                .map(|query| {
                    let mut part = fork(out, query);
                    crate::status::item(&mut part, false, false, false);
                    part
                })
                .collect()
        }
        Err(error) => {
            out.local = out.local.or_else(|| status::local(error));
            if let Some(openfda) = out.sources.first_mut() {
                openfda.guide(format!(
                    "openFDA does not carry this label, and DailyMed could not be read. View the label on DailyMed: https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={id}"
                ));
            }
            out.sources.push(dm_source);
            queries
                .iter()
                .map(|query| {
                    let mut part = fork(out, query);
                    crate::status::item(&mut part, false, true, false);
                    part
                })
                .collect()
        }
    }
}

/// Answer each requested query against one parsed SPL record, sharing the reply label budget.
fn answer_queries(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    record: &source::Record,
    fetched: Option<i64>,
    base: &Outcome,
    multi: bool,
    left: &mut usize,
) -> Vec<Outcome> {
    queries
        .iter()
        .enumerate()
        .map(|(at, query)| {
            let mut part = fork(base, query);
            let budget = if multi && !query.label_find().is_empty() {
                left.saturating_sub(FIND_PART_OVERHEAD)
            } else {
                *left
            };
            let cx = &sharing(cx, budget);
            let selected = select(cx, query, record, fetched, &mut part)
                .and_then(|()| boxed_warning::state(query, record, &mut part));
            // Recent major changes describe the label, not a heading: once per reply.
            if at > 0
                && let biomcp_types::ReplyData::DrugLabel {
                    body: Some(body), ..
                } = &mut part.body
            {
                body.outline.recent_major_changes = Box::default();
            }
            *left = left.saturating_sub(used_bytes(&part, query));
            if let Err(error) = selected {
                fail_source(&mut part, record.source(), error);
                crate::status::item(&mut part, false, true, false);
                part.local = status::local(error);
            }
            part
        })
        .collect()
}

/// The same context with the label budget still left in this reply.
fn sharing<'a>(cx: &Ctx<'a>, label_bytes: usize) -> Ctx<'a> {
    Ctx {
        fetch: cx.fetch,
        // As in resolve::within: drug source credentials remain in the borrowed Fetch, no drug
        // source contacts NCBI, and the contact (a Secret) cannot be copied.
        ncbi_email: None,
        budget: cx.budget,
        fresh: cx.fresh,
        drug_name_limit: cx.drug_name_limit,
        drug_name_lookup: cx.drug_name_lookup,
        label_bytes,
        trial_batch_bytes: cx.trial_batch_bytes,
        fit_deadline: cx.fit_deadline,
    }
}

/// Budget bytes consumed by one part: serialized label body for `--find`, escaped text otherwise.
fn used_bytes(part: &Outcome, query: &DrugGet) -> usize {
    if !query.label_find().is_empty() {
        return match &part.body {
            biomcp_types::ReplyData::DrugLabel {
                body: Some(body), ..
            } => serde_json::to_vec(body).map_or(0, |bytes| bytes.len()),
            _ => 0,
        };
    }
    text_bytes(part)
}

/// Escaped bytes of label text a part returned, as the adapter counts them.
fn text_bytes(part: &Outcome) -> usize {
    match &part.body {
        biomcp_types::ReplyData::DrugLabel {
            body: Some(body), ..
        } => match &body.label {
            Section::Data { data, .. } => {
                serde_json::to_string(&data.text).map_or(0, |text| text.len().saturating_sub(2))
            }
            _ => 0,
        },
        _ => 0,
    }
}

fn empty(query: &DrugGet) -> Outcome {
    super::super::empty(if matches!(query.sections(), [DrugSection::Label]) {
        biomcp_types::DrugLabel::into_reply(query.clone(), None)
    } else {
        biomcp_types::DrugCard::into_reply(query.clone(), None)
    })
}

/// One query's outcome carrying the shared record read.
fn fork(read: &Outcome, query: &DrugGet) -> Outcome {
    super::super::fork(read, empty(query).body)
}
