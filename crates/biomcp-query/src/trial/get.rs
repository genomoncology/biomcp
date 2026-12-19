//! Exact trial cards and immutable source section continuations.
use biomcp_types::ReplyBody;
mod arms;
pub(in crate::trial) mod page;
use crate::{Ctx, Outcome, TrialArmProjection, source_snapshot, status};
use biodata::NctId;
use biomcp_adapters::ctgov;
use biomcp_fetch::{CacheError, RequestError};
use biomcp_types::{
    ReplyData, Request, Source, SourceState, Status, StepKind, TrialCardItem, TrialCards, TrialGet,
};
// Older projections hold enrollment, the stop reason and the results date beside the protocol
// card, or no posted results at all; restart before decoding them.
const SNAPSHOT_NAMESPACE: &str = "trial-results/3";

/// Retrieve independent input states under one shared command deadline.
pub(crate) fn get(
    cx: &Ctx<'_>,
    query: &TrialGet,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Outcome {
    if query.source() == biomcp_types::TrialSource::Nci {
        return super::nci::get(cx, query);
    }

    let mut out = empty(query);
    // Each trial is its own request, spaced by BioMCP's pacing; give a batch that time (1003).
    let budget = cx
        .fetch
        .paced_budget(&ctgov::SPEC, cx.budget, query.input().len());
    let command = cx.fetch.command_deadline(budget);
    let deadline = command.deadline();
    let result = if query.pool().is_some() {
        restore(cx, query, deadline, &mut out, arm_projection)
    } else {
        fetch(cx, query, deadline, &mut out, arm_projection)
    };
    if let Err(error) = result {
        crate::status::item(&mut out, false, true, false);
        out.local = status::local(error);
    }
    command.finish(deadline.remaining());
    out
}
type FetchRow = Result<(ctgov::detail::Detail, biomcp_fetch::ReplyMetadata), RequestError>;

struct FetchedBatch {
    rows: Vec<(NctId, FetchRow)>,
    deferred: Vec<NctId>,
}

fn fetch_rows(
    cx: &Ctx<'_>,
    query: &TrialGet,
    leg: &biomcp_fetch::Leg<'_>,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<FetchedBatch, RequestError> {
    let batch = query.input().len() > 1;
    let mut rows = Vec::with_capacity(query.input().len());
    let mut deferred = Vec::new();
    let mut batch_bytes = 0usize;
    for (index, &id) in query.input().iter().enumerate() {
        if batch && !rows.is_empty() && batch_bytes >= cx.trial_batch_bytes {
            if let Some(rest) = query.input().get(index..) {
                deferred.extend_from_slice(rest);
            }
            break;
        }
        let row = ctgov::detail::get_with_alias(leg, id);
        if batch {
            let size = preview_item_bytes(query, id, &row, cx.trial_batch_bytes, arm_projection)?;
            if !rows.is_empty() && batch_bytes + size > cx.trial_batch_bytes {
                deferred.push(id);
                continue;
            }
            batch_bytes += size;
        }
        rows.push((id, row));
    }
    Ok(FetchedBatch { rows, deferred })
}

fn fetch(
    cx: &Ctx<'_>,
    query: &TrialGet,
    deadline: biomcp_fetch::Deadline<'_>,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<(), RequestError> {
    let leg = cx
        .fetch
        .paced_leg(&ctgov::SPEC, deadline, query.input().len())
        .fresh(cx.fresh);
    let FetchedBatch {
        rows: fetched,
        deferred,
    } = fetch_rows(cx, query, &leg, arm_projection)?;
    let version = fetched
        .iter()
        .any(|(_, row)| row.is_ok())
        .then(|| ctgov::version(&leg));
    let error = batch_error(&fetched, version.as_ref());
    let source = status::source(Source::ClinicalTrialsGov, leg.finish(), error);
    let publisher_wait = source.publisher_wait();
    out.local = error.and_then(status::local);
    out.sources.push(source.clone());
    let version = version.and_then(Result::ok);
    let processing_problems = version
        .as_ref()
        .map_or_else(Vec::new, |version| version.problems.clone());
    let source_updated = version.and_then(|version| version.value);
    let mut items = Vec::new();
    let mut unread = Vec::new();
    for (id, row) in fetched {
        match row {
            Ok((detail, metadata)) => {
                let canonical = detail.nct_id;
                if id != canonical
                    && let Some(source) = out.sources.last_mut()
                {
                    source.notices.push(ctgov::alias_notice(id, canonical));
                }
                let mut own_source = source.clone();
                if own_source.state == SourceState::Failed && source_updated.is_some() {
                    own_source.set_status(biomcp_types::SourceStatus::Ok);
                }
                let snapshot = Snapshot {
                    detail,
                    fetched: metadata.fetched.and_then(|value| u64::try_from(value).ok()),
                    version: source_updated.clone(),
                    processing_problems: processing_problems.clone(),
                    sources: vec![own_source],
                };
                // A character offset is a text position, not a row, so past the text it is refused.
                if let Some(length) = page::past_text(query, &snapshot) {
                    out.body = ReplyData::Usage(biomcp_types::UsageError::offset_past_text(length));
                    return Ok(());
                }
                let pool = keep_section_snapshot(cx, query, &snapshot, out, deadline)?;
                items.push(page::render(
                    query,
                    id,
                    snapshot,
                    pool,
                    out,
                    arm_projection,
                    cx.trial_batch_bytes,
                )?);
            }
            Err(e) if not_found(e) => items.push(unresolved(
                id,
                crate::status::item_status(false, false, false),
            )),
            Err(e) => {
                let reason = status::reason(e);
                let retry = can_retry(reason, publisher_wait);
                unread.push((id, reason, retry));
                let mut item = unresolved(id, crate::status::item_status(false, true, false));
                item.failure = Some(failure(reason, retry));
                items.push(item);
            }
        }
    }
    say_unread(query, &unread, out);
    if !deferred.is_empty() {
        say_deferred(cx, query, items.len(), &deferred, out);
    }
    finish(query, items, source_updated, out);
    Ok(())
}
/// Measure one batch item's serialized byte footprint before deciding whether it fits this page.
fn preview_item_bytes(
    query: &TrialGet,
    id: NctId,
    row: &FetchRow,
    batch_bytes: usize,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<usize, RequestError> {
    let item = match row {
        Ok((detail, metadata)) => {
            let snapshot = Snapshot {
                detail: detail.clone(),
                fetched: metadata.fetched.map(|_| 1_700_000_000),
                version: None,
                processing_problems: Vec::new(),
                sources: Vec::new(),
            };
            let mut scratch = empty(query);
            page::render(
                query,
                id,
                snapshot,
                None,
                &mut scratch,
                arm_projection,
                batch_bytes,
            )?
        }
        Err(e) if not_found(*e) => unresolved(id, crate::status::item_status(false, false, false)),
        Err(e) => {
            let reason = status::reason(*e);
            let mut item = unresolved(id, crate::status::item_status(false, true, false));
            item.failure = Some(failure(reason, can_retry(reason, false)));
            item
        }
    };
    Ok(serde_json::to_vec(&item)
        .map_err(|_| CacheError::Encoding)?
        .len()
        + 1)
}
/// Record batch pagination metadata, guidance and a next-page continuation for remaining trial IDs.
fn say_deferred(
    cx: &Ctx<'_>,
    query: &TrialGet,
    returned: usize,
    remaining: &[NctId],
    out: &mut Outcome,
) {
    if remaining.is_empty() {
        return;
    }
    let mut page = crate::status::page_info(0, returned as u32, query.input().len() as u64);
    page.truncated = Some(true);
    out.page = Some(page);
    let ids = remaining
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let noun = if remaining.len() == 1 {
        "trial"
    } else {
        "trials"
    };
    let message = format!(
        "Returned {returned} of {} requested trials within the {}-byte batch reply limit; \
         follow the page step for the remaining {} {noun} ({ids}).",
        query.input().len(),
        cx.trial_batch_bytes,
        remaining.len()
    );
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == Source::ClinicalTrialsGov)
    {
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: message.into(),
                retry_after_seconds: None,
            });
    }
    // Keep the batch continuation clear and compact by omitting unrequested per-trial section links.
    out.next.retain(|step| step.0 != StepKind::Section);
    out.next.insert(
        0,
        crate::next::Step::run(
            StepKind::Page,
            &[Source::ClinicalTrialsGov],
            Request::GetTrial(query.identity().with_input(remaining.to_vec())),
            cx.fresh,
        ),
    );
}
fn keep_section_snapshot(
    cx: &Ctx<'_>,
    query: &TrialGet,
    snapshot: &Snapshot,
    out: &mut Outcome,
    deadline: biomcp_fetch::Deadline<'_>,
) -> Result<Option<biodata::Text>, RequestError> {
    if query.sections().is_empty() {
        return Ok(None);
    }
    crate::publish::keep(
        source_snapshot::write(
            cx,
            &source_snapshot::key(SNAPSHOT_NAMESPACE, &snapshot.detail.nct_id)?,
            snapshot,
            &snapshot.sources,
            deadline,
        ),
        out,
    )
}
/// Name a publisher wait first, since it applies to the whole batch. Otherwise name the
/// interruption the batch can recover from when it offers a retry.
fn batch_error<T, V>(
    rows: &[(NctId, Result<T, RequestError>)],
    version: Option<&Result<V, RequestError>>,
) -> Option<RequestError> {
    let mut errors = rows.iter().filter_map(|(_, row)| {
        row.as_ref()
            .err()
            .copied()
            .filter(|error| !not_found(*error))
    });
    let version_error = version.and_then(|v| v.as_ref().err().copied());
    errors
        .clone()
        .chain(version_error)
        .find(|error| waits_for_publisher(*error))
        .or_else(|| {
            errors
                .clone()
                .find(|error| can_retry(status::reason(*error), false))
        })
        .or_else(|| errors.next())
        .or(version_error)
}

fn waits_for_publisher(error: RequestError) -> bool {
    matches!(error, RequestError::Source(error)
        if error.reason == biomcp_types::Reason::RateLimited
            && error.retry_after.is_some_and(|delay| !delay.is_zero()))
}

/// A busy cache and other local errors can recover when the publisher admits requests.
fn can_retry(reason: Option<biomcp_types::Reason>, publisher_wait: bool) -> bool {
    reason.map_or(!publisher_wait, |reason| {
        reason.allows_retry(publisher_wait)
    })
}
/// Say on the item itself why it was not read, and whether the cause is BioMCP's own limit.
fn failure(reason: Option<biomcp_types::Reason>, retry: bool) -> biomcp_types::TrialItemFailure {
    use biomcp_types::Reason;
    const AGAIN: &str = "Read it again on its own or in smaller batches.";
    let cause = match reason {
        Some(Reason::DeadlineExceeded) => {
            "BioMCP's own time limit for this command ran out before this trial was read."
        }
        Some(Reason::LocalQuota) => {
            "BioMCP's own request pacing for ClinicalTrials.gov left no time to read this trial."
        }
        Some(Reason::TooLarge) => {
            "ClinicalTrials.gov's reply for this trial was larger than BioMCP's reply cap."
        }
        Some(Reason::Disabled | Reason::Offline | Reason::NoKey | Reason::Tls | Reason::Proxy) => {
            "A local BioMCP setting stopped the request for this trial; reading it again will not help until the setting changes."
        }
        Some(Reason::BadReply) => {
            "ClinicalTrials.gov answered for this trial, but BioMCP could not use the reply."
        }
        Some(Reason::RateLimited) => {
            "ClinicalTrials.gov limited the request rate before this trial was read; wait a moment first."
        }
        Some(Reason::ReplayMiss) => "No recorded reply matched this trial's request.",
        Some(_) => "ClinicalTrials.gov did not return this trial.",
        None => "A local error in BioMCP stopped this trial from being read.",
    };
    let problem = if retry {
        format!("{cause} {AGAIN}")
    } else {
        cause.to_owned()
    };
    biomcp_types::TrialItemFailure {
        source: Source::ClinicalTrialsGov,
        reason,
        problem: problem.into(),
    }
}
/// A batch item that failed carries only its input and status; name each one, its reason
/// and retry only the items whose source reason can change on another read.
fn say_unread(
    query: &TrialGet,
    unread: &[(NctId, Option<biomcp_types::Reason>, bool)],
    out: &mut Outcome,
) {
    // A single get's source reason already names the cause.
    if unread.is_empty() || query.input().len() < 2 {
        return;
    }
    let named: Vec<String> = unread
        .iter()
        .map(|(id, reason, _)| match reason {
            Some(reason) => format!("{id} ({reason})"),
            None => format!("{id} (local error)"),
        })
        .collect();
    let ids: Vec<NctId> = unread
        .iter()
        .filter(|(_, _, retry)| *retry)
        .map(|(id, _, _)| *id)
        .collect();
    let guidance = if ids.len() == unread.len() {
        "; read them again with the fresh step, or in smaller batches."
    } else if !ids.is_empty() {
        ". The fresh step retries only the trials with a recoverable source reason."
    } else {
        "."
    };
    let message = format!(
        "Not read in this batch: {}. These trials carry no card or sections in this reply{guidance}",
        named.join(", ")
    );
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == Source::ClinicalTrialsGov)
    {
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: message.into(),
                retry_after_seconds: None,
            });
    }
    if ids.is_empty() {
        return;
    }
    out.next.insert(
        0,
        crate::next::Step::run(
            StepKind::Fresh,
            &[Source::ClinicalTrialsGov],
            Request::GetTrial(query.identity().with_input(ids)),
            true,
        ),
    );
}
fn restore(
    cx: &Ctx<'_>,
    query: &TrialGet,
    deadline: biomcp_fetch::Deadline<'_>,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<(), RequestError> {
    let id = query.input().first().copied().ok_or(CacheError::Internal)?;
    if cx.fetch.disabled(Source::ClinicalTrialsGov) {
        let leg = cx.fetch.leg(&ctgov::SPEC, deadline);
        let result = ctgov::detail::get(&leg, id);
        let error = result.err();
        out.sources.push(status::source(
            Source::ClinicalTrialsGov,
            leg.finish(),
            error,
        ));
        finish(
            query,
            vec![unresolved(
                id,
                crate::status::item_status(false, true, false),
            )],
            None,
            out,
        );
        return Ok(());
    }
    let snapshot: Option<Snapshot> = source_snapshot::read(
        cx,
        &source_snapshot::key(SNAPSHOT_NAMESPACE, &id)?,
        query.pool().map_or("", |p| p.as_str()),
        deadline,
    )?;
    let Some(snapshot) = snapshot else {
        out.body = ReplyData::PoolError { mismatch: false };
        out.next.push(crate::next::Step::run(
            StepKind::Restart,
            &[query.source().source()],
            Request::GetTrial(query.identity()),
            false,
        ));
        return Ok(());
    };
    if snapshot.detail.nct_id != id {
        return Err(CacheError::Internal.into());
    }
    if let Some(length) = page::past_text(query, &snapshot) {
        out.body = ReplyData::Usage(biomcp_types::UsageError::offset_past_text(length));
        return Ok(());
    }
    let version = snapshot.version.clone();
    out.sources = snapshot.sources.clone();
    if let Some(version) = &version
        && let Some(source) = out
            .sources
            .iter_mut()
            .find(|source| source.source == Source::ClinicalTrialsGov)
    {
        cx.fetch
            .retain_registry_date(source, version.value.as_str());
    }
    let item = page::render(
        query,
        id,
        snapshot,
        query.pool().cloned(),
        out,
        arm_projection,
        cx.trial_batch_bytes,
    )?;
    finish(query, vec![item], version, out);
    Ok(())
}
fn not_found(error: RequestError) -> bool {
    matches!(error,RequestError::Source(e) if e.reason==biomcp_types::Reason::NotFound)
}
fn unresolved(input: NctId, status: Status) -> TrialCardItem {
    TrialCardItem {
        input,
        status,
        card: None,
        fetched: None,
        sections: None,
        more: Box::default(),
        failure: None,
    }
}
fn finish(
    query: &TrialGet,
    items: Vec<TrialCardItem>,
    source_updated: Option<biomcp_types::SourceTimestamp>,
    out: &mut Outcome,
) {
    let returned = items.len();
    status::get(out, items.iter().map(|i| i.status));
    out.body = (TrialCards {
        items: items.into(),
        source_updated: source_updated.map(Into::into),
        attribution: "ClinicalTrials.gov; registry protocol text, no eligibility assessment".into(),
    })
    .with_query(query.clone());
    if query.input().len() > 1 && out.page.is_none() && out.body_visible() {
        out.page = Some(status::page_info(
            0,
            returned as u32,
            query.input().len() as u64,
        ));
    }
}
fn empty(query: &TrialGet) -> Outcome {
    crate::status::empty(
        (TrialCards {
            items: Box::default(),
            source_updated: None,
            attribution: "ClinicalTrials.gov".into(),
        })
        .with_query(query.clone()),
    )
}
fn partial(snapshot: &Snapshot) -> bool {
    snapshot.detail.refusals == biomcp_adapters::Refusal::Refused
        || snapshot.sources.iter().any(|s| {
            matches!(
                s.state,
                SourceState::Failed | SourceState::Stale | SourceState::Syncing
            )
        })
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Snapshot {
    pub(super) detail: biomcp_adapters::ctgov::detail::Detail,
    pub(super) fetched: Option<u64>,
    pub(super) version: Option<biomcp_types::SourceTimestamp>,
    pub(super) processing_problems: Vec<biomcp_types::Problem>,
    pub(super) sources: Vec<biomcp_types::SourceOutcome>,
}
