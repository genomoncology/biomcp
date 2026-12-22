//! A source health never asked is reported as not checked, never as failed.
use biomcp_adapters::{guidance, registry};
use biomcp_types::{Reason, Source, SourceNotice, SourceStatus};

/// Skip the source with no latency. When time ran out in its publisher's queue, name the settings
/// that give it a turn and why its publisher's requests wait.
pub(super) fn skip(
    source: Source,
    reason: Reason,
    notices: &mut Vec<SourceNotice>,
) -> (SourceStatus, Option<u64>) {
    if reason == Reason::DeadlineExceeded {
        notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: format!(
                "BioMCP did not check {}: time ran out before its turn. To wait longer, raise \
                 command_timeout_seconds and source_timeout_seconds.{source} in config.json.",
                registry::display_name(source)
            )
            .into(),
            retry_after_seconds: None,
        });
        notices.extend(guidance::notices(source, Some(Reason::LocalQuota), None));
    }
    (SourceStatus::Skipped(Some(reason)), None)
}
