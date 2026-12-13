//! A search row's status, stop reason and dates, as the record view shows them.
use super::Status;
use crate::{ctgov::detail::RawDate, mapped::Problems, raw::Field};
use biodata::{PublisherDate, TrialDate};

/// A row's status and dates; a missing status module still reports its two required fields.
pub(super) struct Dates {
    pub(super) status: Option<Box<str>>,
    pub(super) why_stopped: Option<Box<str>>,
    pub(super) updated: Option<PublisherDate>,
    pub(super) start: Option<TrialDate>,
    pub(super) primary_completion: Option<TrialDate>,
}
impl Dates {
    pub(super) fn read(module: Option<Field<Status>>, problems: &mut Problems) -> Self {
        let Some(status) = problems.field("statusModule", module) else {
            return Self {
                status: problems.required("overallStatus", None),
                why_stopped: None,
                updated: problems.required("lastUpdatePostDateStruct.date", None),
                start: None,
                primary_completion: None,
            };
        };
        let overall = problems.required_native_text("overallStatus", status.overall_status);
        let updated = problems
            .field(
                "lastUpdatePostDateStruct",
                status.last_update_post_date_struct,
            )
            .and_then(|d| problems.field("lastUpdatePostDateStruct.date", d.date));
        Self {
            status: overall,
            why_stopped: crate::ctgov::detail::why_stopped(status.why_stopped, problems),
            updated: problems.required("lastUpdatePostDateStruct.date", updated).map(Into::into),
            start: RawDate::field("startDateStruct", status.start_date_struct, problems),
            primary_completion: RawDate::field(
                "primaryCompletionDateStruct",
                status.primary_completion_date_struct,
                problems,
            ),
        }
    }
}
