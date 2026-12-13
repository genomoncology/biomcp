//! Share the protocol fields that NCI supplies.
use crate::{
    mapped::Problems,
    raw::Field,
    registry::records::{RecordKind, record_url},
};
use biodata::{
    Identifier, Markdown, PartialDate, TrialDate, TrialIdentifier, TrialProtocol,
    TrialProtocolSummary,
};
use biomcp_types::{NciArmRecord, Source};

pub(super) fn protocol(
    row: &mut super::trial_raw::Trial,
    problems: &mut Problems,
    diseases: &[biodata::TrialDisease],
    arms: &[NciArmRecord],
    summary_text: Option<&str>,
) -> TrialProtocol {
    let summary = summary(row, problems);
    TrialProtocol {
        id: Identifier::new(biodata::text!("nci"), row.nci_id.clone()),
        summary,
        secondary_ids: Some(
            row.nct_id
                .into_iter()
                .map(|id| TrialIdentifier::new(id.into(), None))
                .collect(),
        ),
        study_type: native(
            problems,
            "study_protocol_type",
            row.study_protocol_type.take(),
        ),
        enrollment: None,
        conditions: diseases
            .iter()
            .filter_map(|disease| disease.name.as_ref().map(|name| name.as_str().into()))
            .collect(),
        interventions: arms
            .iter()
            .filter_map(|arm| match arm {
                NciArmRecord::Intervention { data, .. } => {
                    data.name.as_ref().map(|name| name.as_str().into())
                }
                NciArmRecord::Arm { .. } => None,
            })
            .collect(),
        completion: date(
            problems,
            ("completion_date", row.completion_date.take()),
            (
                "completion_date_type_code",
                row.completion_date_type_code.take(),
            ),
        ),
        updated_kind: None,
        updated_unlisted_kind: None,
        results_first_posted: None,
        brief_summary: problems.optional("brief_summary", summary_text.map(Markdown::new)),
    }
}

/// The row values NCI states. Its trial record names no sponsor (its lead organization is a
/// different role), no primary completion date and no last-update date, so those stay empty.
fn summary(row: &mut super::trial_raw::Trial, problems: &mut Problems) -> TrialProtocolSummary {
    // A phase outside NCI's published list is kept as sent, with no problem: it is NCI's own
    // vocabulary, not a value BioMCP calculates with.
    let phase = problems.field("phase", row.phase.take());
    TrialProtocolSummary {
        title: problems
            .source_field("brief_title", row.brief_title.take())
            .map(|text| text.as_str().into()),
        acronym: native(problems, "acronym", row.acronym.take()),
        official_title: native(problems, "official_title", row.official_title.take()),
        status: problems
            .field("current_trial_status", row.current_trial_status.take())
            .map(|text| text.as_str().into()),
        why_stopped: native(problems, "why_study_stopped", row.why_study_stopped.take()),
        phases: phase
            .into_iter()
            .map(|phase| phase.as_str().into())
            .collect(),
        primary_purpose: native(problems, "primary_purpose", row.primary_purpose.take()),
        sponsor: None,
        start: date(
            problems,
            ("start_date", row.start_date.take()),
            ("start_date_type_code", row.start_date_type_code.take()),
        ),
        primary_completion: None,
        updated: None,
        has_results: None,
        url: record_url(Source::Nci, RecordKind::Trial, row.nci_id.as_str()).map(Into::into),
    }
}

/// A native NCI text field as published. Search rows request only their own fields, so these are
/// filled on `get trial` and left out of search rows.
fn native(
    problems: &mut Problems,
    field: &str,
    value: Option<Field<crate::native_text::NativeText>>,
) -> Option<Box<str>> {
    problems
        .source_field(field, value)
        .map(|text| text.as_str().into())
}

/// An NCI date with its type code: ACTUAL is a listed qualifier, and any other code NCI writes,
/// such as ANTICIPATED, is kept as published. Like the protocol text, only `get trial` asks for it.
fn date(
    problems: &mut Problems,
    (field, value): (&str, Option<Field<PartialDate>>),
    (code_field, code): (&str, Option<Field<Box<str>>>),
) -> Option<TrialDate> {
    let date = problems.field(field, value);
    let code = problems.native_text(code_field, code);
    let (kind, unlisted_kind) = crate::mapped::listed(code);
    Some(TrialDate {
        date: date?,
        kind,
        unlisted_kind,
    })
}
