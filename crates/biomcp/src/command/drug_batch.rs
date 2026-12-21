//! Bounded batch `get drug` execution preserving scalar lookup parity and `StepKind::Page` continuation.
use super::{Encoding, Outcome, ResponseMeta, sections};
use biomcp_types::{
    DrugApprovals, DrugBatch, DrugBatchBody, DrugBatchGet, DrugBatchItem, DrugCard, DrugCivic,
    DrugCrlCard, DrugEssentialMedicines, DrugGet, DrugIndications, DrugInteractions, DrugLabel,
    DrugLabelHistory, DrugMarkets, DrugMarketsGet, DrugPage, DrugRecallCard, DrugRegulatory,
    DrugSafetyCommunicationCard, DrugSearch, DrugTargets, DrugWhoCard, DrugWhoGet, DrugXrefs,
    Envelope, Incomplete, PageInfo, Reason, Reply, ReplyBody, Request, SourceNotice, SourceOutcome,
    SourceState, StepKind, UsageError,
};
use std::io;

enum StopReason {
    Budget(usize),
    Interrupted(Reason),
}

struct BatchAccum {
    items: Vec<DrugBatchItem>,
    statuses: Vec<biomcp_types::Status>,
    incomplete: Vec<Incomplete>,
    top_sources: Vec<SourceOutcome>,
    local: bool,
    bytes: usize,
}

impl BatchAccum {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            statuses: Vec::with_capacity(capacity),
            incomplete: Vec::new(),
            top_sources: Vec::new(),
            local: false,
            bytes: 0,
        }
    }

    fn push(&mut self, item: DrugBatchItem, item_incomplete: Vec<Incomplete>, item_local: bool) {
        self.local |= item_local;
        self.statuses.push(item.status);
        merge_sources(&mut self.top_sources, &item.sources, false);
        reroot_all(item_incomplete, self.items.len(), &mut self.incomplete);
        self.items.push(item);
    }
}

pub(super) fn run(
    fetch: &biomcp_fetch::Fetch,
    settings: &crate::config::Settings,
    query: &DrugBatchGet,
    fresh: bool,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
) -> io::Result<Outcome> {
    let byte_budget = crate::config::drug_batch_bytes(settings, encoding);
    let ctx = BatchCtx {
        fetch,
        settings,
        fresh,
        globals,
        encoding,
        allow_fresh,
    };
    let (acc, deferred, stop_reason) = match collect_items(&ctx, query, byte_budget)? {
        BatchRun::Ready(acc, deferred, stop_reason) => (acc, deferred, stop_reason),
        BatchRun::Usage(error) => return super::usage_envelope(error, encoding),
    };
    let truncated = !deferred.is_empty();
    let status = biomcp_query::batch_status_deferred(acc.statuses.iter().copied(), truncated);
    let returned = acc.items.len();
    let mut envelope = Envelope::new(
        status,
        query.clone(),
        Some(DrugBatch {
            items: acc.items.into(),
        }),
    );
    envelope.page = Some(PageInfo {
        offset: 0,
        returned: returned as u32,
        total: query.input().len() as u64,
        pool: None,
        truncated: truncated.then_some(true),
    });
    envelope.sources = acc.top_sources;
    envelope.absent = super::reply::absent(&envelope);
    if let Some(reason) = stop_reason {
        attach_continuation(
            &mut envelope,
            query,
            &deferred,
            returned,
            reason,
            fresh,
            globals,
        )?;
    }
    crate::incomplete::settle(&mut envelope, acc.incomplete);
    let exit = if acc.local {
        crate::exit::Status::Local
    } else {
        crate::exit::Status::from(envelope.status)
    };
    encode_batch(envelope, query, globals, encoding, exit)
}

enum BatchRun {
    Ready(BatchAccum, Vec<usize>, Option<StopReason>),
    Usage(UsageError),
}

fn collect_items(
    ctx: &BatchCtx<'_>,
    query: &DrugBatchGet,
    byte_budget: usize,
) -> io::Result<BatchRun> {
    let mut acc = BatchAccum::with_capacity(query.input().len());
    let mut deferred = Vec::new();
    let mut stop_reason = None;
    for (index, input) in query.input().iter().enumerate() {
        if !acc.items.is_empty() && acc.bytes >= byte_budget {
            deferred.extend(index..query.input().len());
            stop_reason.get_or_insert(StopReason::Budget(byte_budget));
            break;
        }
        let item_request = query.item_request(index).map_err(io::Error::other)?;
        let (item, item_incomplete, item_local) = match run_item(ctx, item_request, input.clone())?
        {
            ItemRun::Item(item, item_incomplete, item_local) => (item, item_incomplete, item_local),
            ItemRun::Usage(error) => return Ok(BatchRun::Usage(error)),
        };
        if let Some(reason) = interrupted_reason(&item) {
            if !acc.items.is_empty() {
                acc.local |= item_local;
                merge_sources(&mut acc.top_sources, &item.sources, true);
                deferred.extend(index..query.input().len());
                stop_reason = Some(StopReason::Interrupted(reason));
                break;
            }
            acc.push(item, item_incomplete, item_local);
            if index + 1 < query.input().len() {
                deferred.extend((index + 1)..query.input().len());
                stop_reason = Some(StopReason::Interrupted(reason));
            }
            break;
        }
        let item_bytes = serde_json::to_vec(&item)?.len() + 1;
        if !acc.items.is_empty() && acc.bytes + item_bytes > byte_budget {
            deferred.push(index);
            stop_reason.get_or_insert(StopReason::Budget(byte_budget));
            continue;
        }
        acc.bytes += item_bytes;
        acc.push(item, item_incomplete, item_local);
    }
    Ok(BatchRun::Ready(acc, deferred, stop_reason))
}

fn interrupted_reason(item: &DrugBatchItem) -> Option<Reason> {
    if item.status != biomcp_types::Status::Failed || item.result.is_some() {
        return None;
    }
    item.sources.iter().find_map(|source| {
        (source.state == SourceState::Failed
            && matches!(
                source.reason,
                Some(Reason::RateLimited | Reason::DeadlineExceeded | Reason::LocalQuota)
            ))
        .then_some(source.reason)
        .flatten()
    })
}

fn attach_continuation(
    envelope: &mut Envelope<DrugBatch>,
    query: &DrugBatchGet,
    deferred: &[usize],
    returned: usize,
    reason: StopReason,
    fresh: bool,
    globals: &crate::grammar::Globals,
) -> io::Result<()> {
    if deferred.is_empty() {
        return Ok(());
    }
    let remaining: Vec<biodata::Text> = deferred
        .iter()
        .filter_map(|&index| query.input().get(index).cloned())
        .collect();
    if remaining.is_empty() {
        return Ok(());
    }
    let next_request = match deferred {
        [only] => query.item_request(*only).map_err(io::Error::other)?,
        _ => Request::GetDrugBatch(
            query
                .with_input(remaining.clone())
                .map_err(io::Error::other)?,
        ),
    };
    let action = biomcp_query::Action::Run {
        request: next_request,
        fresh,
    };
    if let Some(step) = super::steps::spell_step(StepKind::Page, &action, globals)? {
        envelope.next.insert(0, step);
    }

    let ids = remaining
        .iter()
        .map(biodata::Text::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    let noun = if remaining.len() == 1 {
        "drug"
    } else {
        "drugs"
    };
    let message = match reason {
        StopReason::Budget(byte_budget) => format!(
            "Returned {returned} of {} requested drugs within the {byte_budget}-byte batch reply limit; \
             follow the page step for the remaining {} {noun} ({ids}).",
            query.input().len(),
            remaining.len(),
        ),
        StopReason::Interrupted(cause) => format!(
            "Stopped after {returned} of {} requested drugs ({cause}); \
             follow the page step for the remaining {} {noun} ({ids}).",
            query.input().len(),
            remaining.len(),
        ),
    };
    if let Some(source) = envelope.sources.first_mut() {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
    Ok(())
}

enum ItemRun {
    Item(DrugBatchItem, Vec<Incomplete>, bool),
    Usage(UsageError),
}

struct BatchCtx<'a> {
    fetch: &'a biomcp_fetch::Fetch,
    settings: &'a crate::config::Settings,
    fresh: bool,
    globals: &'a crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
}

fn run_item(ctx: &BatchCtx<'_>, request: Request, input: biodata::Text) -> io::Result<ItemRun> {
    if let Request::GetDrug(single) = &request
        && single.parts().is_ok_and(|parts| parts.len() > 1)
    {
        return match sections::collect(
            ctx.fetch,
            ctx.settings,
            single,
            ctx.fresh,
            ctx.globals,
            ctx.encoding,
            ctx.allow_fresh,
        )? {
            sections::Collected::Sections { envelope, local } => {
                let envelope = *envelope;
                let item = DrugBatchItem {
                    input,
                    status: envelope.status,
                    local_error: envelope.local_error,
                    page: envelope.page,
                    result: envelope
                        .result
                        .map(|body| DrugBatchBody::Sections(Box::new(body))),
                    sources: envelope.sources,
                    problems: envelope.problems,
                    next: envelope.next,
                };
                Ok(ItemRun::Item(item, envelope.incomplete, local))
            }
            sections::Collected::Single { request, result } => {
                finish_single(ctx, *request, *result, input)
            }
        };
    }
    let result = super::run_request(
        ctx.fetch,
        &request,
        ctx.fresh,
        ctx.settings,
        ctx.allow_fresh,
        &ctx.globals.fields,
        ctx.encoding,
    )?;
    finish_single(ctx, request, result, input)
}

fn finish_single(
    ctx: &BatchCtx<'_>,
    request: Request,
    result: biomcp_query::Outcome,
    input: biodata::Text,
) -> io::Result<ItemRun> {
    let local = result.local.is_some();
    let (meta, body) = super::finished(
        ctx.fetch,
        &request,
        result,
        ctx.fresh,
        ctx.globals,
        ctx.encoding,
        ctx.allow_fresh,
    )?;
    body.visit(ItemVisitor { meta, input, local })
        .ok_or_else(|| io::Error::other("unexpected reply body in drug batch"))
}

struct ItemVisitor {
    meta: ResponseMeta,
    input: biodata::Text,
    local: bool,
}

impl ItemVisitor {
    fn wrap<B: ReplyBody>(
        self,
        query: B::Query,
        body: Option<B>,
        map: impl FnOnce(B) -> DrugBatchBody,
    ) -> Option<ItemRun> {
        let envelope = self.meta.envelope(query, body);
        let item = DrugBatchItem {
            input: self.input,
            status: envelope.status,
            local_error: envelope.local_error,
            page: envelope.page,
            result: envelope.result.map(map),
            sources: envelope.sources,
            problems: envelope.problems,
            next: envelope.next,
        };
        Some(ItemRun::Item(item, envelope.incomplete, self.local))
    }
}

impl Reply for ItemVisitor {
    type Output = Option<ItemRun>;
    fn reply<B: ReplyBody>(self, _: B::Query, _: Option<B>) -> Self::Output {
        None
    }
    fn usage(self, error: UsageError) -> Self::Output {
        Some(ItemRun::Usage(error))
    }
    fn pool(self, _: bool) -> Self::Output {
        None
    }
    fn drug_card(self, query: DrugGet, body: Option<DrugCard>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Card(Box::new(b)))
    }
    fn drug_page(self, query: DrugSearch, body: Option<DrugPage>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Page(Box::new(b)))
    }
    fn drug_recall_card(self, query: DrugGet, body: Option<DrugRecallCard>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Recall(Box::new(b)))
    }
    fn drug_crl_card(self, query: DrugGet, body: Option<DrugCrlCard>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Crl(Box::new(b)))
    }
    fn drug_safety_communication(
        self,
        query: DrugGet,
        body: Option<DrugSafetyCommunicationCard>,
    ) -> Self::Output {
        self.wrap(query, body, |b| {
            DrugBatchBody::SafetyCommunication(Box::new(b))
        })
    }
    fn drug_who_card(self, query: DrugWhoGet, body: Option<DrugWhoCard>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Who(Box::new(b)))
    }
    fn drug_markets(self, query: DrugMarketsGet, body: Option<DrugMarkets>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Markets(Box::new(b)))
    }
    fn drug_xrefs(self, query: DrugGet, body: Option<DrugXrefs>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Xrefs(Box::new(b)))
    }
    fn drug_targets(self, query: DrugGet, body: Option<DrugTargets>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Targets(Box::new(b)))
    }
    fn drug_indications(self, query: DrugGet, body: Option<DrugIndications>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Indications(Box::new(b)))
    }
    fn drug_civic(self, query: DrugGet, body: Option<DrugCivic>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Civic(Box::new(b)))
    }
    fn drug_label(self, query: DrugGet, body: Option<DrugLabel>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Label(Box::new(b)))
    }
    fn drug_label_history(self, query: DrugGet, body: Option<DrugLabelHistory>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::LabelHistory(Box::new(b)))
    }
    fn drug_approvals(self, query: DrugGet, body: Option<DrugApprovals>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Approvals(Box::new(b)))
    }
    fn drug_regulatory(self, query: DrugGet, body: Option<DrugRegulatory>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Regulatory(Box::new(b)))
    }
    fn drug_interactions(self, query: DrugGet, body: Option<DrugInteractions>) -> Self::Output {
        self.wrap(query, body, |b| DrugBatchBody::Interactions(Box::new(b)))
    }
    fn drug_essential_medicines(
        self,
        query: DrugGet,
        body: Option<DrugEssentialMedicines>,
    ) -> Self::Output {
        self.wrap(query, body, |b| {
            DrugBatchBody::EssentialMedicines(Box::new(b))
        })
    }
}

/// Merge per-item source outcomes into a compact top-level summary without duplicating per-item
/// notices. A `not-found` miss on one item does not override a successful read on another item.
fn merge_sources(
    summary: &mut Vec<SourceOutcome>,
    item_sources: &[SourceOutcome],
    keep_notices: bool,
) {
    for source in item_sources {
        let mut clean = source.clone();
        if !keep_notices {
            clean.notices.clear();
        }
        clean.term = None;
        clean.count = None;
        clean.retrieved_count = None;
        if let Some(existing) = summary.iter_mut().find(|row| row.source == clean.source) {
            if severity(&clean) > severity(existing) {
                *existing = clean;
            }
        } else {
            summary.push(clean);
        }
    }
}

fn severity(source: &SourceOutcome) -> u8 {
    match source.state {
        SourceState::Failed if source.reason != Some(Reason::NotFound) => 5,
        SourceState::Stale => 4,
        SourceState::Syncing => 3,
        SourceState::Ok => 2,
        SourceState::Failed => 1, // NotFound: loses to Ok when another item succeeded
        SourceState::Skipped => 0,
    }
}

fn reroot_all(item_incomplete: Vec<Incomplete>, item_index: usize, out: &mut Vec<Incomplete>) {
    for mut entry in item_incomplete {
        if let Some(at) = reroot_incomplete(entry.at.as_str(), item_index)
            && let Ok(parsed) = at.parse()
        {
            entry.at = parsed;
            out.push(entry);
        }
    }
}

fn reroot_incomplete(at: &str, item_index: usize) -> Option<String> {
    if !at.starts_with('/') {
        return None;
    }
    if at == "/query" || at.starts_with("/query/") {
        return Some(at.to_owned());
    }
    if at == "/result" {
        return Some(format!("/result/items/{item_index}/result/data"));
    }
    if let Some(rest) = at.strip_prefix("/result/") {
        return Some(format!("/result/items/{item_index}/result/data/{rest}"));
    }
    Some(format!("/result/items/{item_index}{at}"))
}

fn encode_batch(
    mut envelope: Envelope<DrugBatch>,
    query: &DrugBatchGet,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    exit: crate::exit::Status,
) -> io::Result<Outcome> {
    let Some(fields) =
        crate::fields::Chosen::new(&Request::GetDrugBatch(query.clone()), &globals.fields)
    else {
        return encoding.encode(envelope, exit);
    };
    envelope.fields.clone_from(&fields.names);
    let mut value = serde_json::to_value(envelope)?;
    crate::fields::project(&mut value, &fields)?;
    encoding.encode(value, exit)
}
