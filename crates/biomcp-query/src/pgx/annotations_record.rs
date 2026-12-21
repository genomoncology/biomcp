//! Retained complete ClinPGx collections reuse the shared immutable source store.
use crate::{Ctx, Outcome, source_snapshot, status};
use biomcp_adapters::clinpgx;
use biomcp_fetch::{Deadline, RequestError, SourceError};
use biomcp_types::Paged;
use biomcp_types::{
    PgxAnnotationKind, PgxAnnotations, PgxGet, ReplyData, Request, Source, SourceOutcome, StepKind,
};
type Saved = (
    PgxAnnotations,
    Vec<SourceOutcome>,
    Vec<biomcp_types::Problem>,
    bool,
);
fn key(q: &PgxGet) -> Result<Vec<u8>, RequestError> {
    if q.drug().is_some() || q.level().is_some() {
        source_snapshot::key("pgx", &(q.gene(), q.kind(), q.drug(), q.level()))
    } else {
        source_snapshot::key("pgx", &(q.gene(), q.kind()))
    }
}
pub(super) fn load(
    cx: &Ctx<'_>,
    q: &PgxGet,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<Option<(PgxAnnotations, Option<biodata::Text>)>, RequestError> {
    if cx.fetch.disabled(Source::ClinPgx) {
        let leg = cx.fetch.leg(&clinpgx::SPEC, deadline).fresh(cx.fresh);
        let error = RequestError::Source(SourceError::disabled(Source::ClinPgx));
        out.sources
            .push(status::source(Source::ClinPgx, leg.finish(), Some(error)));
        return Err(error);
    }
    let (saved, snapshot) = if let Some(snapshot) = q.snapshot() {
        let saved: Option<Saved> =
            source_snapshot::read(cx, &key(q)?, snapshot.as_str(), deadline)?;
        let Some(saved) = saved else {
            out.body = ReplyData::PoolError { mismatch: false };
            out.next.push(crate::next::Step::run(
                StepKind::Restart,
                &[q.source().source()],
                Request::GetPgx(q.restart()),
                false,
            ));
            return Ok(None);
        };
        (saved, Some(snapshot.clone()))
    } else {
        // The gene was looked up in HGNC before this read (1427).
        let symbol = q.gene().clone();
        let leg = cx.fetch.leg(&clinpgx::SPEC, deadline).fresh(cx.fresh);
        let reply = read_collection(&leg, q, &symbol, out);
        let error = reply.as_ref().err().copied();
        out.sources
            .push(status::source(Source::ClinPgx, leg.finish(), error));
        out.problems
            .extend(out.sources.last().and_then(super::record_problem));
        let saved = (
            reply?,
            out.sources.clone(),
            out.problems.clone(),
            out.dropped,
        );
        let snapshot = crate::publish::keep(
            source_snapshot::write(cx, &key(q)?, &saved, &out.sources, deadline),
            out,
        )?;
        (saved, snapshot)
    };
    out.sources = saved.1;
    out.problems = saved.2;
    out.dropped = saved.3;
    let page = match &saved.0 {
        PgxAnnotations::Clinical { page, .. }
        | PgxAnnotations::Guideline { page, .. }
        | PgxAnnotations::Label { page, .. } => page,
    };
    super::clinpgx_identity::collection_status(out, page.total);
    Ok(Some((saved.0, snapshot)))
}

fn read_collection(
    leg: &biomcp_fetch::Leg<'_>,
    q: &PgxGet,
    symbol: &biodata::GeneSymbol,
    out: &mut Outcome,
) -> Result<PgxAnnotations, RequestError> {
    match q.kind() {
        Some(PgxAnnotationKind::Clinical) => clinpgx::clinical(leg, q, symbol).map(|rows| {
            out.include_refusals(rows.refusals);
            out.problems.extend(rows.problems);
            super::annotations::body(q, symbol, rows.value, vec![])
        }),
        kind => clinpgx::references(leg, kind, symbol).map(|rows| {
            out.include_refusals(rows.refusals);
            out.problems.extend(rows.problems);
            super::annotations::body(q, symbol, vec![], rows.value)
        }),
    }
}
