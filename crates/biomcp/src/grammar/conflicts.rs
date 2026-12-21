//! Recover source-specific sub-questions from conflicting selectors.
use biomcp_types::{
    DrugSource, ErrorMessage, LabelHistorySection, QueryInvalid, Rewrite, Step, UsageError,
    VariantSearchSource,
};
use serde_json::{Map, Value, json};

pub(super) fn invalid(
    via: Rewrite,
    path: (&str, &str),
    value: &Value,
    cause: &QueryInvalid,
    projection: &[String],
) -> Option<super::ParseInvalid> {
    let (message, next) = next(via, path, value, cause, projection)?;
    let mut arguments = super::validation::checked(path.0, path.1, value, cause)?;
    arguments.message = Some(message);
    // A refusal with no runnable correction keeps help; it never offers an example value.
    if !next.is_empty() {
        arguments.next = next;
    }
    Some(super::ParseInvalid {
        usage: Some(UsageError::Arguments(arguments)),
        ..super::ParseInvalid::default()
    })
}

fn next(
    via: Rewrite,
    path: (&str, &str),
    value: &Value,
    cause: &QueryInvalid,
    projection: &[String],
) -> Option<(ErrorMessage, Vec<Step>)> {
    let mut fields = value.as_object()?.clone();
    let step = |fields| {
        let request = super::rewrite::request(via, path.0, path.1, Value::Object(fields)).ok()?;
        biomcp_query::Action::Run {
            request: request.clone(),
            fresh: false,
        }
        .prepare()
        .ok()?;
        let mut step = super::recovery::run(&request)?;
        crate::fields::carry_to_correction(&request, projection, &mut step);
        Some(step)
    };
    if path == ("search", "variant")
        && exact(cause, &["build"])
        && present(&fields, "region")
        && !present(&fields, "build")
    {
        let steps: Vec<Step> = [biodata::Build::GRCh38, biodata::Build::GRCh37]
            .into_iter()
            .filter_map(|build| {
                let mut candidate = fields.clone();
                candidate.insert("build".into(), json!(build));
                step(candidate)
            })
            .collect();
        return (!steps.is_empty()).then_some((ErrorMessage::ArgumentMissing, steps));
    }
    let message = match path {
        ("get", "drug") => drug(&mut fields, cause)?,
        ("get", "diagnostic") if exact(cause, &["supplement", "section"]) => {
            fields.remove("supplement");
            fields.remove("bundle_revision");
            ErrorMessage::PmaSupplementRead
        }
        ("search", "variant")
            if exact(cause, &["source"])
                && cause.message() == Some(ErrorMessage::VariantReviewStatusSource) =>
        {
            fields.insert("source".into(), json!(VariantSearchSource::Clinvar));
            ErrorMessage::VariantReviewStatusSource
        }
        _ => return None,
    };
    Some((message, vec![step(fields)?]))
}

fn drug(fields: &mut Map<String, Value>, cause: &QueryInvalid) -> Option<ErrorMessage> {
    if let Some(message @ ErrorMessage::DrugSectionLimitFifty) = cause.message() {
        let asked = fields.get("section_limit")?.as_u64()?;
        if asked > 50 {
            fields.insert("section_limit".into(), json!(50));
            return Some(message);
        }
        return None;
    }
    if let Some(message @ ErrorMessage::DrugFindLimit) = cause.message() {
        fields
            .get_mut("find")?
            .as_array_mut()?
            .truncate(biomcp_types::DrugGet::MAX_FIND);
        return Some(message);
    }
    if cause.message() == Some(ErrorMessage::DrugApprovalDocumentList) {
        let id = fields
            .get("document_id")?
            .as_str()?
            .split(',')
            .map(str::trim)
            .find(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))?;
        fields.insert("document_id".into(), json!(id));
        return cause.message();
    }
    if let Some(message @ ErrorMessage::DrugHistoryDatesNeedText) = cause.message() {
        return Some(history_approvals(fields, message));
    }
    // The validator also selects label implicitly when only label_section is given.
    if let Some(message @ ErrorMessage::DrugLabelFindPaging) = cause.message() {
        remove(fields, &["section_limit", "section_offset"]);
        return Some(message);
    }
    let sections = fields.get("section")?.as_array()?;
    if sections.iter().any(|section| section == "label-history") {
        return history(fields, cause);
    }
    match sections.as_slice() {
        [section] if section == "label" => current_label(fields, cause),
        [section]
            if section == "approvals"
                && present(fields, "document_id")
                && present(fields, "find")
                && exact(cause, &["section", "find", "label_section"]) =>
        {
            remove(fields, &["find", "label_section"]);
            Some(ErrorMessage::DrugApprovalDocumentFind)
        }
        [section]
            if section == "regulatory"
                && fields.get("source").and_then(Value::as_str) == Some("drugsfda")
                && !present(fields, "document_id")
                && (exact(
                    cause,
                    &["decision_from", "source", "section", "document_id"],
                ) || exact(cause, &["decision_to", "source", "section", "document_id"])) =>
        {
            Some(history_approvals(
                fields,
                ErrorMessage::DrugFdaRegulatorySection,
            ))
        }
        _ => None,
    }
}

fn history(fields: &mut Map<String, Value>, cause: &QueryInvalid) -> Option<ErrorMessage> {
    // Text or a section is missing: the correction stays a label-history call (1388, 1434, 1533).
    if let Some(
        message @ (ErrorMessage::DrugHistoryLimitNeedsText
        | ErrorMessage::DrugHistoryNeedsTextAndLimit
        | ErrorMessage::DrugHistoryNeedsSection
        | ErrorMessage::DrugHistoryNeedsSectionAndLimit),
    ) = cause.message()
    {
        return Some(history_search(fields, message));
    }
    if exact(cause, &["document_id", "source", "section"]) {
        return Some(history_approvals(
            fields,
            ErrorMessage::DrugHistoryApprovals,
        ));
    }
    if !matches!(
        cause.message(),
        Some(ErrorMessage::LabelHistorySectionUnknown | ErrorMessage::LabelHistoryOffsetSection)
    ) && !exact(cause, &["section", "find", "label_section"])
    {
        return None;
    }
    let heading = heading(fields);
    if let Some(heading) = heading
        && heading.parse::<LabelHistorySection>().is_ok()
    {
        fields.insert("label_section".into(), json!(heading));
        if present(fields, "section_offset") && present(fields, "find") {
            fields.insert("every_version".into(), json!(true));
        }
        return cause.message();
    }
    remove(
        fields,
        &[
            "every_version",
            "section_offset",
            "section_limit",
            "decision_from",
            "decision_to",
        ],
    );
    fields.insert("section".into(), json!(["label"]));
    fields.insert("source".into(), json!(DrugSource::OpenfdaLabel));
    match heading {
        Some(heading) => {
            fields.insert("label_section".into(), json!(heading));
        }
        None if !present(fields, "label_section") && present(fields, "find") => {}
        None => return None,
    }
    // Preserve the established message for a heading known only to current labels.
    Some(
        cause
            .message()
            .unwrap_or(ErrorMessage::DrugHistoryCurrentLabel),
    )
}

fn history_approvals(fields: &mut Map<String, Value>, message: ErrorMessage) -> ErrorMessage {
    remove(fields, &["find", "label_section", "every_version"]);
    fields.insert("section".into(), json!(["approvals"]));
    fields.insert("source".into(), json!(DrugSource::Drugsfda));
    message
}

fn history_search(fields: &mut Map<String, Value>, message: ErrorMessage) -> ErrorMessage {
    let heading = heading(fields)
        .and_then(|name| name.parse::<LabelHistorySection>().ok())
        .unwrap_or(LabelHistorySection::BoxedWarning);
    let keep_approvals = fields
        .get("section")
        .and_then(Value::as_array)
        .is_some_and(|sections| {
            sections.iter().any(|s| s == "approvals")
                && sections.iter().any(|s| s == "label-history")
                && sections
                    .iter()
                    .all(|s| s == "approvals" || s == "label-history")
        });
    if !keep_approvals {
        fields.insert("section".into(), json!(["label-history"]));
        if fields
            .get("section_limit")
            .and_then(Value::as_u64)
            .is_some_and(|limit| limit > 50)
        {
            fields.insert("section_limit".into(), json!(50));
        }
    }
    if fields.get("section_limit").and_then(Value::as_u64) == Some(0) {
        fields.remove("section_limit");
    }
    fields.insert("source".into(), json!(DrugSource::Drugsfda));
    fields.insert("label_section".into(), json!(heading));
    if !present(fields, "find") {
        fields.insert("find".into(), json!(["warning"]));
    }
    message
}

fn current_label(fields: &mut Map<String, Value>, cause: &QueryInvalid) -> Option<ErrorMessage> {
    let message = ErrorMessage::DrugLabelEveryVersion;
    (cause.message() == Some(message)).then(|| history_search(fields, message))
}

fn heading(fields: &Map<String, Value>) -> Option<&'static str> {
    let name = fields.get("label_section")?.as_str()?;
    let parent = name.split_once(':').map(|(parent, _)| parent).or_else(|| {
        let (parent, child) = name.split_once('.')?;
        child
            .bytes()
            .all(|byte| byte.is_ascii_digit())
            .then_some(parent)
    });
    biomcp_types::openfda_label_field(parent.unwrap_or(name))
}

fn present(fields: &Map<String, Value>, name: &str) -> bool {
    match fields.get(name) {
        None | Some(Value::Null | Value::Bool(false)) => false,
        Some(Value::Array(items)) => !items.is_empty(),
        _ => true,
    }
}

fn remove(fields: &mut Map<String, Value>, names: &[&str]) {
    for name in names {
        fields.remove(*name);
    }
}

fn exact(cause: &QueryInvalid, names: &[&str]) -> bool {
    cause
        .arguments()
        .iter()
        .map(AsRef::as_ref)
        .eq(names.iter().copied())
}
