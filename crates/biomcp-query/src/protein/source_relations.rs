//! Complete checked source collections page without admitting inferred memberships.
use crate::{Ctx, Outcome, source_snapshot, status};
use biodata::{Text, UniProtIsoform};
use biomcp_adapters::{complex_portal, interpro};
use biomcp_fetch::{Deadline, RequestError, SourceError};
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    PageInfo, ProteinComplexMembersQuery, ProteinDomainsQuery, ProteinRelationQuery, Reason,
    ReplyData, Request, Source, SourceStatus, StepKind,
};
mod saved;
use saved::Saved;
/// Whether any domain row carries a span, so its reply needs the coordinate note.
pub(super) fn spans(items: &[biodata::ProteinDomainMatch]) -> bool {
    items
        .iter()
        .flat_map(|item| item.locations.iter())
        .any(|location| !location.fragments.is_empty())
}
#[derive(Clone)]
pub(super) enum Selection {
    Domains(ProteinDomainsQuery),
    Complexes(ProteinRelationQuery),
    Members(ProteinComplexMembersQuery),
}
impl Selection {
    fn accession(&self) -> &UniProtIsoform {
        match self {
            Self::Domains(q) => q.accession(),
            Self::Complexes(q) => q.accession(),
            Self::Members(q) => q.accession(),
        }
    }
    fn window(&self) -> (u32, u32, Option<&Text>) {
        match self {
            Self::Domains(q) => (q.limit(), q.offset(), q.pool()),
            Self::Complexes(q) => (q.limit(), q.offset(), q.pool()),
            Self::Members(q) => (q.limit(), q.offset(), q.pool()),
        }
    }
    fn source(&self) -> Source {
        match self {
            Self::Domains(_) => Source::InterPro,
            _ => Source::ComplexPortal,
        }
    }
    pub(super) fn spec(&self) -> &'static biomcp_fetch::SourceSpec {
        match self {
            Self::Domains(_) => &interpro::DOMAINS,
            _ => &complex_portal::SPEC,
        }
    }
    fn request(&self, page: Option<(Text, u32)>) -> Request {
        match self {
            Self::Domains(q) => {
                Request::ProteinDomains(page.map_or_else(|| q.restart(), |(p, o)| q.at_page(p, o)))
            }
            Self::Complexes(q) => Request::ProteinComplexes(
                page.map_or_else(|| q.restart(), |(p, o)| q.at_page(p, o)),
            ),
            Self::Members(q) => Request::ProteinComplexMembers(
                page.map_or_else(|| q.restart(), |(p, o)| q.at_page(p, o)),
            ),
        }
    }
    fn key(&self) -> Result<Vec<u8>, RequestError> {
        // Old domain pools predate the check for unreviewed InterPro entries.
        let namespace = if matches!(self, Self::Domains(_)) {
            "protein-reviewed-domains"
        } else {
            "protein-source-relations"
        };
        source_snapshot::key(namespace, &self.request(None))
    }
    pub(super) fn empty(&self) -> ReplyData {
        match self {
            Self::Domains(q) => biomcp_types::ProteinDomains::into_reply(q.clone(), None),
            Self::Complexes(q) => biomcp_types::ProteinComplexes::into_reply(q.clone(), None),
            Self::Members(q) => biomcp_types::ProteinComplexMembers::into_reply(q.clone(), None),
        }
    }
}
pub(super) fn run(cx: &Ctx<'_>, q: Selection) -> Outcome {
    let command = cx.fetch.source_command_deadline(q.spec(), cx.budget);
    let deadline = command.deadline();
    let mut out = super::empty(q.empty());
    if let Err(e) = read(cx, &q, q.spec(), deadline, &mut out) {
        out.local = status::local(e);
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[q.source()],
            q.request(None),
            true,
        ));
    }
    command.finish(deadline.remaining());
    out
}
fn restart(q: &Selection, out: &mut Outcome, mismatch: bool) {
    out.body = ReplyData::PoolError { mismatch };
    out.next.push(crate::next::Step::run(
        StepKind::Restart,
        &[q.source()],
        q.request(None),
        false,
    ));
}
pub(super) fn read(
    cx: &Ctx<'_>,
    q: &Selection,
    spec: &'static biomcp_fetch::SourceSpec,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    if cx.fetch.disabled(q.source()) {
        let e = SourceError::disabled(q.source()).into();
        out.sources
            .push(status::source(q.source(), leg.finish(), Some(e)));
        return Err(e);
    }
    let (limit, offset, selected) = q.window();
    // An offset without a pool reads the current copy, or starts one, as a first page does (1061).
    if selected.is_some() && cx.fresh {
        restart(q, out, false);
        return Ok(());
    }
    let Some((saved, pool)) = load(cx, q, leg, deadline, out)? else {
        return Ok(());
    };
    if let (Selection::Members(query), Saved::Members(None)) = (q, &saved) {
        out.problems.push(biomcp_types::Problem {
            source: q.source(),
            record: Text::new(query.complex().as_str()).ok(),
            field: format!("participants.anchor.{}", query.accession()).into(),
            code: biomcp_types::ProblemCode::ValueUnknown,
        });
        return Ok(());
    }
    let total = saved.total();
    if total == 0
        && matches!(q, Selection::Complexes(_))
        && let Some(source) = out
            .sources
            .iter_mut()
            .find(|source| source.source == q.source())
    {
        source.guide(crate::route_scope::COMPLEX_PORTAL);
    }
    let returned = limit.min(total.saturating_sub(offset.into()) as u32);
    saved.member_steps(q, offset, limit, cx, deadline, out)?;
    saved.render(q, offset, limit, out)?;
    {
        let unavailable = out
            .sources
            .iter()
            .any(|s| s.state != biomcp_types::SourceState::Ok);
        crate::status::item(out, true, false, unavailable);
    };
    out.page = Some(PageInfo {
        offset,
        returned,
        total,
        pool: pool.clone(),
        truncated: None,
    });
    if let Some(pool) = pool.filter(|_| u64::from(offset + returned) < total) {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[q.source()],
            q.request(Some((pool.id, offset + returned))),
            false,
        ));
    }
    Ok(())
}

fn load(
    cx: &Ctx<'_>,
    q: &Selection,
    leg: biomcp_fetch::Leg<'_>,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<Option<(Saved, Option<biomcp_types::PoolInfo>)>, RequestError> {
    let (_, _, selected) = q.window();
    let key = q.key()?;
    let (saved, mismatch) = if cx.fresh {
        (None, false)
    } else {
        source_snapshot::find::<Saved>(cx, &key, selected, deadline)?
    };
    let loaded = if let Some((saved, pool)) = saved {
        out.sources = pool.sources;
        (saved, Some(pool.info))
    } else {
        if selected.is_some() {
            restart(q, out, mismatch);
            return Ok(None);
        }
        let result = Saved::fetch(q, &leg);
        let error = result.as_ref().err().copied();
        let mut report = leg.take_report();
        let omitted = match (q, &result) {
            // A stored answer is whole without the count, so nobody waits for it.
            (Selection::Domains(_), Ok(_)) if report.stale => Some(unintegrated(None)),
            (Selection::Domains(_), Ok(_)) => unintegrated_notice(&leg, q.accession()),
            _ => None,
        };
        // A collection that could not be completed gave the caller no stored copy.
        if error.is_some() && report.saved_after.take().is_some() {
            report.stale = false;
        }
        let reused = matches!(q, Selection::Domains(_))
            && report
                .replies
                .iter()
                .any(|reply| reply.origin == biomcp_types::CopyOrigin::Cache);
        let mut source = status::source(q.source(), report, error);
        source.notices.extend(omitted);
        let absent = mark_absence(q, &mut source, error.and_then(status::reason));
        out.sources.push(source);
        if absent {
            status::item(out, false, false, false);
            return Ok(None);
        }
        let saved = match result {
            Ok(saved) => saved,
            Err(error) => {
                super::reply_problem(out, q.source(), q.accession(), error);
                return Err(error);
            }
        };
        let size = saved.total() as u32;
        let pool = crate::publish::keep(
            source_snapshot::publish(
                cx,
                &key,
                &saved::Kept::new(&saved, reused),
                size,
                &out.sources,
                None,
                deadline,
            ),
            out,
        )?;
        (saved, pool.map(|p| p.info))
    };
    Ok(Some(loaded))
}

fn mark_absence(
    q: &Selection,
    source: &mut biomcp_types::SourceOutcome,
    reason: Option<Reason>,
) -> bool {
    match (q, reason) {
        (_, Some(Reason::OutOfScope)) => {
            source.set_status(SourceStatus::Skipped(reason));
            source.guide(match q {
                Selection::Domains(_) => {
                    "BioMCP covers InterPro matches for reviewed human proteins only."
                }
                _ => crate::route_scope::COMPLEX_PORTAL,
            });
            true
        }
        (Selection::Members(_), Some(Reason::NotFound)) => {
            source.set_status(SourceStatus::Ok);
            true
        }
        _ => false,
    }
}

fn unintegrated_notice(
    leg: &biomcp_fetch::Leg<'_>,
    id: &UniProtIsoform,
) -> Option<biomcp_types::SourceNotice> {
    let count_leg = leg.sibling(leg.spec());
    let count = count_leg.within(interpro::COUNT_WAIT, |leg| {
        interpro::unintegrated_count(leg, id)
    });
    match (count, count_leg.finish().stale) {
        // Existing recordings predate this optional lookup.
        (Err(RequestError::Recording(biomcp_fetch::RecordError::Missing)), _) | (Ok(0), false) => {
            None
        }
        (Ok(count), false) => Some(unintegrated(Some(count))),
        _ => Some(unintegrated(None)),
    }
}

fn unintegrated(count: Option<u64>) -> biomcp_types::SourceNotice {
    let message = count.map_or_else(
        || "The count of unintegrated member-database signatures is unavailable.".into(),
        |count| format!("Omitted {count} unintegrated member-database signatures."),
    );
    biomcp_types::SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    }
}
