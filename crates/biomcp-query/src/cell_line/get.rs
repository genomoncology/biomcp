use super::{
    CellLineGet, Ctx, Outcome, Request, Source, Status, StepKind, cellosaurus, empty, recovery,
    run, status,
};
use biomcp_types::ReplyBody;
use biomcp_types::ReplyData;
use biomcp_types::{CellLineCard, CellLineInput, CellLineSection, CellLineSections, SourceOutcome};
pub(super) fn get(cx: &Ctx<'_>, query: &CellLineGet) -> Outcome {
    if query.section() == Some(CellLineSection::Chembl)
        && let CellLineInput::Accession(accession) = query.id()
    {
        return super::chembl::get(cx, query, accession);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&cellosaurus::SPEC, deadline).fresh(cx.fresh);
    let mut card = vacant(query);
    let mut problems = Vec::new();
    let mut coverage = None;
    let reply = resolve(&leg, query, &mut card, &mut problems, &mut coverage);
    let error = reply.as_ref().err().copied();
    let mut out = empty((vacant(query)).with_query(query.clone()));
    out.problems = problems;
    out.sources
        .push(source_outcome(leg.finish(), error, coverage));
    out.local = error.and_then(status::local);
    if reply.is_ok() {
        let state = card.status;
        crate::status::restored(&mut out, state);
        if card
            .header
            .as_ref()
            .and_then(|h| h.identity.sex.as_ref())
            .is_some_and(biodata::CellLineSex::is_unknown)
        {
            out.problems.push(biomcp_types::Problem {
                source: Source::Cellosaurus,
                record: card
                    .header
                    .as_ref()
                    .and_then(|h| biodata::Text::new(h.identity.accession.as_str()).ok()),
                field: "sex".into(),
                code: biomcp_types::ProblemCode::ValueUnknown,
            });
        }
        if query.section() == Some(CellLineSection::Chembl)
            && let Some(header) = &card.header
        {
            let mut metadata =
                super::chembl::get_at(cx, query, &header.identity.accession, deadline);
            metadata.sources.splice(0..0, out.sources);
            if metadata.status() != Status::Failed
                && metadata
                    .sources
                    .iter()
                    .any(|source| source.state == biomcp_types::SourceState::Stale)
            {
                crate::status::item(&mut metadata, true, false, true);
            }
            command.finish(deadline.remaining());
            return metadata;
        }
        attach_card(cx, deadline, query, card, &mut out);
    }
    if query.section() == Some(CellLineSection::All) && out.status() != Status::Failed {
        super::all::attach(cx, deadline, &mut out);
    }
    recovery(&mut out, Request::GetCellLine(query.clone()));
    command.finish(deadline.remaining());
    out
}
fn attach_card(
    cx: &Ctx<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    query: &CellLineGet,
    card: CellLineCard,
    out: &mut Outcome,
) {
    if query.section().is_some()
        && query.section() != Some(CellLineSection::All)
        && card.candidates.is_empty()
    {
        super::sections::actions(query, &card, out);
    } else {
        actions(out, &card);
    }
    let state = card.status;
    if state == Status::Partial && card.header.is_none() {
        status::missing(
            out,
            biodata::text!("/result/input"),
            Source::Cellosaurus,
            None,
        );
    }
    out.body = card.with_query(query.clone());
    if state != Status::Failed {
        super::provenance::attach(cx, deadline, out);
    }
    if let ReplyData::CellLineCard {
        body: Some(card), ..
    } = &mut out.body
    {
        super::sections::provenance(card);
    }
}
fn source_outcome(
    report: biomcp_fetch::LegReport,
    error: Option<biomcp_fetch::RequestError>,
    coverage: Option<(u64, u32)>,
) -> SourceOutcome {
    let mut source = status::source(Source::Cellosaurus, report, error);
    if let Some((total, read)) = coverage {
        source.count = Some(total);
        source.retrieved_count = Some(read);
        if u64::from(read) < total {
            source.guide(format!(
                "Checked {read} of {total} Cellosaurus accession matches for the exact database and accession."
            ));
        }
    }
    source
}
fn resolve(
    leg: &biomcp_fetch::Leg<'_>,
    query: &CellLineGet,
    card: &mut CellLineCard,
    problems: &mut Vec<biomcp_types::Problem>,
    coverage: &mut Option<(u64, u32)>,
) -> Result<(), biomcp_fetch::RequestError> {
    let mut dropped = false;
    let (accession, source) = match query.id() {
        CellLineInput::Accession(id) => (id.clone(), None),
        CellLineInput::Source(id) => {
            if cellosaurus::native_database(id).is_none() {
                return Err(biomcp_fetch::InputError::Path.into());
            }
            let reply = cellosaurus::reverse(leg, id)?;
            let window = reply.window;
            *coverage = window.total().map(|total| (total, window.received()));
            dropped |= window.refusals() == biomcp_adapters::Refusal::Refused;
            let incomplete = dropped || window.has_more() || window.is_short();
            problems.extend(reply.problems);
            card.fetched = reply
                .metadata
                .fetched
                .and_then(|value| u64::try_from(value).ok());
            if window.rows.len() != 1 || incomplete {
                let found = !window.rows.is_empty();
                if !found && dropped && !window.has_more() && !window.is_short() {
                    return Err(biomcp_fetch::bad_reply(Source::Cellosaurus, None));
                }
                card.status = status::item_status(found, !found && incomplete, found);
                card.candidates = window.rows.into();
                return Ok(());
            }
            let selected = window
                .rows
                .first()
                .ok_or(biomcp_fetch::InputError::Serialization)?;
            (selected.identity.accession.clone(), Some(id))
        }
    };
    let reply = if query.section().is_some() {
        cellosaurus::complete(leg, &accession, source)?
    } else {
        cellosaurus::get(leg, &accession, source)?
    };
    dropped |= reply.refusals == biomcp_adapters::Refusal::Refused;
    problems.extend(reply.problems);
    if let Some(mut selected) = reply.card {
        selected.input = query.id().clone();
        selected.status = status::item_status(true, false, dropped || selected.header.is_none());
        selected.fetched = reply
            .metadata
            .fetched
            .and_then(|value| u64::try_from(value).ok());
        let overflow = selected
            .header
            .as_ref()
            .is_some_and(|h| h.identity.species.len() > 3 || h.identity.diseases.len() > 3)
            || selected.warnings.as_ref().is_some_and(|w| w.total > 3);
        if !overflow {
            selected.more = selected
                .more
                .into_vec()
                .into_iter()
                .filter(|s| *s != CellLineSection::Identity)
                .collect();
        }
        super::sections::select(query, &mut selected);
        *card = selected;
    } else {
        card.status = crate::status::item_status(false, false, false);
        card.fetched = reply
            .metadata
            .fetched
            .and_then(|value| u64::try_from(value).ok());
    }
    Ok(())
}
fn actions(out: &mut Outcome, card: &CellLineCard) {
    for candidate in &card.candidates {
        out.next.push(crate::next::Step::new(
            StepKind::Disambiguate,
            &[biomcp_types::Source::Cellosaurus],
            run(Request::GetCellLine(CellLineGet::accession(
                candidate.identity.accession.clone(),
            ))),
        ));
    }
    if let Some(header) = &card.header {
        for section in card.more.iter().take(5) {
            out.next.push(crate::next::Step::new(
                StepKind::Section,
                &[super::sections::section_source(Some(*section))],
                run(Request::GetCellLine(
                    CellLineGet::accession(header.identity.accession.clone())
                        .with_section(*section),
                )),
            ));
        }
    }
}
fn vacant(query: &CellLineGet) -> CellLineCard {
    CellLineCard {
        input: query.id().clone(),
        status: crate::status::item_status(false, true, false),
        header: None,
        candidates: Box::default(),
        dates: None,
        warnings: None,
        url: None,
        sections: CellLineSections {
            names: None,
            identity: None,
            xrefs: None,
            variants: None,
            chembl: None,
        },
        more: Box::default(),
        release: None,
        fetched: None,
    }
}
