use biomcp_fetch::{LegReport, RequestError};
use biomcp_types::{
    PageInfo, Problem, Reason, ReplyData, Request, Source, SourceOutcome, SourceState,
    SourceStatus, Status,
};
/// Query result before the interface adds its typed envelope and next spelling.
#[derive(Debug)]
pub struct Outcome {
    /// Overall outcome.
    status: Status,
    /// A product line can include a synonym of a single drug (Robitussin).
    pub(crate) drug_line: bool,
    pub(crate) drug_names: Vec<crate::drug::Name>,
    pub(crate) publish_error: Option<biomcp_fetch::CacheError>,
    /// At least one requested native member was refused or left unread.
    pub(crate) dropped: bool,
    /// Typed response body.
    pub body: ReplyData,
    /// Search counts.
    pub page: Option<PageInfo>,
    /// Sources actually asked.
    pub sources: Vec<SourceOutcome>,
    /// Rejected fields.
    pub problems: Vec<Problem>,
    /// Typed next actions.
    pub next: Vec<crate::next::Step>,
    /// Local errors remain distinct even alongside useful answers.
    pub local: Option<RequestError>,
    /// Missing data the reply marks nowhere else; the interface adds source rows and markers.
    pub incomplete: Vec<biomcp_types::Incomplete>,
}

/// Entity-owned response parts without authority to assign an outcome status.
pub(crate) struct Parts {
    pub body: ReplyData,
    pub page: Option<PageInfo>,
    pub sources: Vec<SourceOutcome>,
    pub problems: Vec<Problem>,
    pub next: Vec<crate::next::Step>,
    pub local: Option<RequestError>,
    pub dropped: bool,
}

/// Finish preclassified get items through the shared outcome owner.
pub(crate) fn finish(items: impl IntoIterator<Item = Status>, parts: Parts) -> Outcome {
    let mut out = Outcome {
        status: status(items.into_iter()),
        publish_error: None,
        drug_line: false,
        drug_names: Vec::new(),
        body: parts.body,
        page: parts.page,
        sources: parts.sources,
        problems: parts.problems,
        next: parts.next,
        local: parts.local,
        dropped: parts.dropped,
        incomplete: Vec::new(),
    };
    if out.status == Status::Complete {
        item(&mut out, true, false, false);
    }
    out
}

impl Outcome {
    /// Complete section bounding and navigation before the interface spells steps.
    pub fn finish(
        &mut self,
        fetch: &biomcp_fetch::Fetch,
        request: &biomcp_types::Request,
        fresh: bool,
    ) -> Result<(), RequestError> {
        crate::drug::label_bound::bound(fetch, request, self, fresh)?;
        crate::next::finish(fetch, self);
        fetch.refresh_data_dates(&mut self.sources);
        range_after_dataset_date(request, &mut self.sources);
        Ok(())
    }

    /// The shared owner exposes status for readers only.
    pub fn status(&self) -> Status {
        self.status
    }

    /// Preserve actual adapter refusals independently of optional field diagnostics.
    pub(crate) fn include_refusals(&mut self, refusals: biomcp_adapters::Refusal) {
        self.dropped |= refusals == biomcp_adapters::Refusal::Refused;
        if self.status == Status::Complete {
            item(self, true, false, false);
        }
    }

    /// The query layer owns whether a failed typed response remains visible.
    pub fn body_visible(&self) -> bool {
        self.status != Status::Failed
            || match &self.body {
                // A truncated trial batch reports `page.returned` and per-item failure details
                // alongside the `page` continuation for deferred IDs, matching drug batches.
                ReplyData::TrialCards { body: Some(_), .. } => self
                    .page
                    .as_ref()
                    .is_some_and(|page| page.truncated == Some(true)),
                ReplyData::TrialPage {
                    body: Some(body), ..
                } => body.condition_resolution.is_some(),
                ReplyData::NciTrialPage {
                    body: Some(body), ..
                } => body.condition_resolution.is_some(),
                // The file section's reason is the only cause when the source answered.
                ReplyData::ArticlePdfResult {
                    body: Some(body), ..
                } => matches!(
                    body.file,
                    biomcp_types::Section::Unavailable { .. }
                        | biomcp_types::Section::Skipped { .. }
                ),
                // A provider's own rejection messages say why normalization failed.
                ReplyData::VariantNormalization {
                    body: Some(body), ..
                } => body
                    .results
                    .iter()
                    .any(|result| !result.messages.is_empty()),
                ReplyData::VariantPopulationResult {
                    body: Some(body), ..
                } => {
                    matches!(body.population, biomcp_types::Section::Unavailable { .. })
                        && !self
                            .sources
                            .iter()
                            .any(|s| s.source == Source::Gnomad && s.state == SourceState::Failed)
                }
                ReplyData::VariantCard {
                    body: Some(body), ..
                } => body.candidates.iter().any(|row| {
                    row.sections
                        .as_ref()
                        .is_some_and(|s| s.population.is_some())
                }),
                _ => false,
            }
    }
}

/// Decide an item from identity, requested-section and source observations.
pub(crate) fn item(out: &mut Outcome, found: bool, identity_failed: bool, unavailable: bool) {
    out.status = item_status(
        found,
        identity_failed,
        unavailable
            || out.dropped
            || out.sources.iter().any(|source| {
                matches!(
                    source.state,
                    SourceState::Failed | SourceState::Stale | SourceState::Syncing
                )
            }),
    );
}

/// Decide an item read from one PDF: partial when its text is unavailable or may miss some,
/// with the reader's notice on the source that served it.
pub(crate) fn pdf_item(out: &mut Outcome, source: Source, text: &biomcp_types::PdfText) {
    let partial = text.state == biomcp_types::PdfTextState::Partial;
    item(out, true, false, !text.state.readable() || partial);
    if let Some(notice) = biomcp_adapters::pdf::missing_notice(text)
        && let Some(outcome) = out.sources.iter_mut().find(|s| s.source == source)
    {
        outcome.notices.push(notice);
    }
}

/// Combine the independently classified items in one get.
pub(crate) fn get(out: &mut Outcome, items: impl Iterator<Item = Status>) {
    let deferred = out
        .page
        .as_ref()
        .is_some_and(|page| page.truncated == Some(true));
    out.status = batch_status_deferred(items, deferred);
    if out.status == Status::Complete {
        item(out, true, false, false);
    }
}

/// A lookup in one of these states cannot establish a current miss.
pub(crate) fn lookup_unread(source: &SourceOutcome) -> bool {
    match source.status() {
        SourceStatus::Stale(_) | SourceStatus::Syncing => true,
        SourceStatus::Failed(reason) => !matches!(
            reason,
            Some(Reason::NotFound | Reason::Disabled | Reason::NoKey | Reason::OutOfScope)
        ),
        SourceStatus::Ok | SourceStatus::Skipped(_) => false,
    }
}

/// Settle a record read after its fallback reads have had a chance to recover the record.
/// A search keeps its own rule, where providers that return nothing still answered.
pub(crate) fn settle_get(out: &mut Outcome, request: &Request) {
    if request.path().0 == "search" {
        return;
    }
    let deferred = out
        .page
        .as_ref()
        .is_some_and(|page| page.truncated == Some(true));
    if out.status == Status::Absent && out.sources.iter().any(lookup_unread) {
        out.status = Status::Failed;
    } else if !deferred
        && out.status == Status::Failed
        && out.local.is_none()
        && !out.dropped
        && !out.sources.is_empty()
        && out
            .sources
            .iter()
            .all(|source| source.status() == SourceStatus::Failed(Some(Reason::NotFound)))
    {
        out.status = Status::Absent;
    }
}

/// Restore a previously classified stored item without assigning outside this owner.
pub(crate) fn restored(out: &mut Outcome, status: Status) {
    out.status = status;
}

/// Decide a search from its asked providers and adapter refusal flag.
pub(crate) fn search(out: &mut Outcome) {
    out.status = search_status(&out.sources, out.dropped);
}

/// Classify only the asked search providers, keeping resolver reads as provenance.
pub(crate) fn search_for(out: &mut Outcome, providers: &[Source]) {
    let sources: Vec<_> = out
        .sources
        .iter()
        .filter(|s| providers.contains(&s.source))
        .cloned()
        .collect();
    out.status = search_status(&sources, out.dropped);
}

/// Start an unanswered query with one body and no source observations.
pub(crate) fn empty(body: ReplyData) -> Outcome {
    Outcome {
        publish_error: None,
        drug_line: false,
        drug_names: Vec::new(),
        dropped: false,
        status: Status::Failed,
        body,
        page: None,
        sources: Vec::new(),
        problems: Vec::new(),
        next: Vec::new(),
        local: None,
        incomplete: Vec::new(),
    }
}

/// Preserve an unread part of the requested scope through status and storage.
pub(crate) fn unread(out: &mut Outcome, at: biodata::Text, source: Source) {
    out.dropped = true;
    missing(out, at, source, None);
    if out.status == Status::Complete {
        item(out, true, false, true);
    }
}

/// Name missing data that no source row or `unavailable` marker states, and make the item partial.
pub(crate) fn missing(
    out: &mut Outcome,
    at: biodata::Text,
    source: Source,
    reason: Option<biomcp_types::Reason>,
) {
    out.incomplete.push(biomcp_types::Incomplete {
        at,
        source,
        reason,
        code: None,
    });
}

/// Apply a short native window before deciding whether a page is complete.
pub(crate) fn native_page(
    out: &mut Outcome,
    source: Source,
    offset: u32,
    limit: u32,
    total: Option<u64>,
    received: u32,
) {
    if biomcp_adapters::native_page_short(offset, limit, total, received) {
        unread(out, biodata::text!("/page"), source);
    }
}

/// Start a body whose successful local construction is already an answer.
pub(crate) fn ready(body: ReplyData) -> Outcome {
    let mut out = empty(body);
    item(&mut out, true, false, false);
    out
}

/// Construct an ordinary native page without snapshot or truncation metadata.
pub(crate) fn page_info(offset: u32, returned: u32, total: u64) -> PageInfo {
    PageInfo {
        offset,
        returned,
        total,
        pool: None,
        truncated: None,
    }
}

/// Classify an identity independently of optional metadata omissions.
pub(crate) fn item_status(found: bool, identity_failed: bool, unavailable: bool) -> Status {
    if identity_failed {
        Status::Failed
    } else if !found {
        Status::Absent
    } else if unavailable {
        Status::Partial
    } else {
        Status::Complete
    }
}

/// A search remains an answer when its providers return no records.
pub(crate) fn search_status(sources: &[SourceOutcome], dropped: bool) -> Status {
    let mut answered = false;
    let mut incomplete = dropped;
    for source in sources {
        match source.state {
            SourceState::Ok => answered = true,
            SourceState::Stale => {
                answered = true;
                incomplete = true;
            }
            SourceState::Failed | SourceState::Syncing => incomplete = true,
            SourceState::Skipped => (),
        }
    }
    if !answered {
        Status::Failed
    } else if incomplete {
        Status::Partial
    } else {
        Status::Complete
    }
}

/// Classify synchronization from source outcomes and actual native row refusals.
pub fn sync_status(sources: &[SourceOutcome], refusals: biomcp_adapters::Refusal) -> Status {
    search_status(sources, refusals == biomcp_adapters::Refusal::Refused)
}

/// Combine input outcomes when a batch still has deferred items on a later page.
/// Deferred items are not missing, so a page whose returned items all missed settles to
/// `partial` instead of `absent` (exit 1 means every requested ID is missing).
pub fn batch_status_deferred(items: impl Iterator<Item = Status>, deferred: bool) -> Status {
    match status(items) {
        Status::Absent if deferred => Status::Partial,
        other => other,
    }
}

/// Combine input outcomes. A confirmed absence answers its input; a failed or
/// unfinished read still leaves a gap in a mixed batch.
pub fn status(items: impl Iterator<Item = Status>) -> Status {
    let values: Vec<_> = items.collect();
    if values.iter().all(|v| *v == Status::Absent) {
        Status::Absent
    } else if values.iter().all(|v| *v == Status::Failed) {
        Status::Failed
    } else if values
        .iter()
        .any(|v| matches!(v, Status::Failed | Status::Partial))
    {
        Status::Partial
    } else {
        Status::Complete
    }
}
/// Name the source's own time limit and the setting that changes it (1516).
fn source_limit_notice(source: Source, limit: std::time::Duration) -> String {
    let seconds = limit.as_secs() + u64::from(limit.subsec_nanos() != 0);
    format!(
        "BioMCP stopped waiting for {} at its {seconds} s limit for this source. To wait longer, \
         set source_timeout_seconds.{source} (or source_timeout_seconds.all) in config.json.",
        biomcp_adapters::registry::display_name(source)
    )
}
/// Say why a stored older reply answered, and its date (1683).
fn saved_copy_notice(
    source: Source,
    wait: std::time::Duration,
    asked: bool,
    day: Option<String>,
) -> String {
    let day = day.map(|day| format!(" from {day}")).unwrap_or_default();
    if !asked {
        return format!("This is BioMCP's stored copy{day}.");
    }
    let within = match wait.as_secs() {
        0 => String::new(),
        seconds => format!(" within {seconds} s"),
    };
    format!(
        "{} gave no new reply{within}, so this is BioMCP's stored copy{day}.",
        biomcp_adapters::registry::display_name(source),
    )
}
pub(crate) fn source(
    source: Source,
    report: LegReport,
    error: Option<RequestError>,
) -> SourceOutcome {
    let reason = error
        .and_then(reason)
        .or_else(|| report.failures.first().map(|failure| failure.reason));
    let stale_day = report.stale_day();
    let mut outcome = biomcp_adapters::registry::outcome(
        source,
        if matches!(
            reason,
            Some(biomcp_types::Reason::Disabled | biomcp_types::Reason::NoKey)
        ) {
            biomcp_types::SourceStatus::Skipped(reason)
        } else if report.stale {
            biomcp_types::SourceStatus::Stale(reason)
        } else if reason == Some(biomcp_types::Reason::Syncing) {
            biomcp_types::SourceStatus::Syncing
        } else if error.is_some() {
            biomcp_types::SourceStatus::Failed(reason)
        } else {
            biomcp_types::SourceStatus::Ok
        },
    );
    outcome.notices.extend(error.and_then(|error| match error {
        RequestError::Source(error) => error.tls_notice(),
        _ => None,
    }));
    outcome
        .notices
        .extend(report.failures.iter().find_map(|error| error.tls_notice()));
    outcome.notices.extend(biomcp_adapters::guidance::notices(
        source,
        // The stored copy's own notice replaces the advice for a spent deadline.
        reason.filter(|reason| {
            report.saved_after.is_none() || *reason != biomcp_types::Reason::DeadlineExceeded
        }),
        match error {
            Some(RequestError::Source(e)) => e.retry_after,
            Some(_) => None,
            // A stored copy served after a refusal still passes on the wait the source asked for.
            None => report
                .saved_after
                .and_then(|_| report.failures.first()?.retry_after),
        },
    ));
    outcome.notices.extend(
        report
            .rejected_key
            .and_then(biomcp_adapters::guidance::rejected_key),
    );
    if report.license_unchecked {
        outcome
            .notices
            .push(biomcp_adapters::article_rights::unchecked_notice());
    }
    if let Some(wait) = report.saved_after {
        outcome.guide(saved_copy_notice(source, wait, reason.is_some(), stale_day));
    } else if reason == Some(biomcp_types::Reason::DeadlineExceeded)
        && let Some(limit) = report.source_limit
    {
        outcome.guide(source_limit_notice(source, limit));
    }
    outcome
        .notices
        .extend(report.cache_problems.into_iter().map(|error| {
            biomcp_types::SourceNotice::CacheProblem {
                reason: error.into(),
            }
        }));
    outcome.notices.extend(report.data_notices);
    outcome.copies = report.copies;
    outcome.registry_version = report.registry_version;
    outcome
}
pub(crate) fn local(error: RequestError) -> Option<RequestError> {
    (!matches!(error, RequestError::Source(_))).then_some(error)
}
pub(crate) fn append(
    target: &mut Vec<biomcp_types::Problem>,
    values: impl IntoIterator<Item = biomcp_types::Problem>,
) {
    for value in values {
        if !target.contains(&value) {
            target.push(value);
        }
    }
}

/// Preserve a failed or stale source leg when later metadata from it succeeds.
pub(crate) fn retain_source_state(target: &mut SourceOutcome, incoming: &SourceOutcome) {
    if let Some(version) = &incoming.registry_version {
        target.registry_version = Some(version.clone());
    }
    for notice in &incoming.notices {
        if !target.notices.contains(notice) {
            target.notices.push(notice.clone());
        }
    }
    if target.state != SourceState::Failed
        && (target.state != SourceState::Stale || incoming.state == SourceState::Failed)
    {
        target.set_status(incoming.status());
    }
}

/// Preserve provider reasons and distinguish absent replay exchanges from local failures.
pub(crate) fn reason(error: RequestError) -> Option<biomcp_types::Reason> {
    match error {
        RequestError::Source(error) => Some(error.reason),
        RequestError::Recording(
            biomcp_fetch::RecordError::Missing | biomcp_fetch::RecordError::Exhausted,
        ) => Some(biomcp_types::Reason::ReplayMiss),
        _ => None,
    }
}

fn range_starts_after(dataset_date: &str, start: biodata::PartialDate) -> Option<(&str, String)> {
    let dataset_day = biomcp_fetch::dataset_day(dataset_date)?;
    let start_day = format!(
        "{:04}-{:02}-{:02}",
        start.year(),
        start.month().unwrap_or(1),
        start.day().unwrap_or(1)
    );
    (start_day.as_str() > dataset_day).then_some((dataset_day, start_day))
}

fn asked_range_start(request: &Request) -> Option<(Source, biodata::PartialDate)> {
    match request {
        Request::SearchDiagnostic(q) => {
            let start = q.decision_from().or_else(|| q.initiated_from())?;
            Some((q.source().source(), start))
        }
        Request::SearchAdverseEvent(q) => {
            let start = q.received_from()?;
            Some((q.source().source(), start))
        }
        Request::SearchDrug(q) => {
            let start = q.approved_from().or_else(|| q.initiated_from())?;
            Some((q.source().source(), start))
        }
        Request::SearchTrial(q) => {
            let start = q.updated_since()?;
            Some((q.source().source(), *start))
        }
        _ => None,
    }
}

/// When the asked date range starts strictly after the answering source's publisher dataset date,
/// say so plainly in a notice (1581).
fn range_after_dataset_date(request: &Request, sources: &mut [SourceOutcome]) {
    let Some((target, start)) = asked_range_start(request) else {
        return;
    };
    for source in sources {
        if source.source != target || !matches!(source.state, SourceState::Ok | SourceState::Stale)
        {
            continue;
        }
        let Some((dataset_day, start_day)) =
            source.notices.iter().find_map(|notice| match notice {
                biomcp_types::SourceNotice::RequestGuidance {
                    data_date: Some(date),
                    ..
                }
                | biomcp_types::SourceNotice::RegistryRelease {
                    data_date: Some(date),
                    ..
                } => range_starts_after(date.as_str(), start)
                    .map(|(dataset_day, start_day)| (dataset_day.to_owned(), start_day)),
                _ => None,
            })
        else {
            continue;
        };
        let notice = biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: format!(
                "The requested date range starts on {start_day}, after the publisher dataset date {dataset_day}."
            )
            .into(),
            retry_after_seconds: None,
        };
        if !source.notices.contains(&notice) {
            source.notices.push(notice);
        }
    }
}
