//! Guidance hints and display helpers for EMA label replies.
use super::SOURCE;
use crate::Outcome;
use biomcp_adapters::ema;
use biomcp_adapters::ema::documents::DocumentLink;
use biomcp_types::{DrugHeader, DrugLabelText, Problem, ProblemCode};

pub(super) fn bare_pi_hint(
    record: &ema::MedicineRecord,
    doc: &DocumentLink,
    opinion_selector: Option<&str>,
    opinion_url: Option<&biodata::Text>,
) -> String {
    let mut meta = Vec::new();
    if let Some(date) = doc.stated_date() {
        let shown = date
            .date()
            .map(|d| d.to_string())
            .or_else(|| date.source_text().map(str::to_owned))
            .unwrap_or_default();
        if !shown.is_empty() {
            meta.push(format!("revised {shown}"));
        }
    }
    if let Some(rev) = record.revision_number().or(doc.reference()) {
        meta.push(format!("revision {}", rev.as_str()));
    }
    meta.push(doc.url.to_string());
    let also = match (opinion_selector, opinion_url) {
        (Some(sel), Some(url)) => format!(" Also published: {sel} ({}).", url.as_str()),
        _ => String::new(),
    };
    format!(
        "EMA European product information ({}). Pass sections as label_section (--label-section on the command line), by number (such as 4.4) or name, separated by commas, to read their text.{also}",
        meta.join(", ")
    )
}

pub(super) fn non_authorised_hint(
    record: &ema::MedicineRecord,
    doc: &DocumentLink,
) -> Option<String> {
    let status = record.medicine_status()?.as_str();
    if status.eq_ignore_ascii_case("Authorised") {
        return None;
    }
    Some(format!(
        "EMA lists {} as {status}; this text is from its published {} ({}).",
        medicine_name(&record.header),
        doc.kind.label(),
        doc.url.as_str()
    ))
}

pub(super) fn no_room_hint(data: &DrugLabelText) -> Option<String> {
    (data.fragments.is_empty() && data.remaining.is_some()).then(|| {
        "No text: earlier sections in this reply used the label budget; follow next to read this section."
            .to_owned()
    })
}

pub(super) fn medicine_name(header: &DrugHeader) -> String {
    let id = header.id.to_string();
    match header.name.as_ref().map(ToString::to_string) {
        Some(name) if name != id => format!("{name} ({id})"),
        _ => id,
    }
}

pub(super) fn format_status(record: &ema::MedicineRecord) -> String {
    match (
        record.medicine_status().map(biodata::Text::as_str),
        record.opinion_status().map(biodata::Text::as_str),
    ) {
        (Some(status), Some(op)) => format!(" (status: {status}, {op})"),
        (Some(status), None) => format!(" (status: {status})"),
        (None, Some(op)) => format!(" (opinion: {op})"),
        (None, None) => String::new(),
    }
}

pub(super) fn hint_text(text: &str, out: &mut Outcome) -> Option<biodata::Text> {
    match text.parse() {
        Ok(value) => Some(value),
        Err(_) => {
            out.problems.push(Problem {
                source: SOURCE,
                record: None,
                field: "hint".into(),
                code: ProblemCode::ValueUnknown,
            });
            None
        }
    }
}
