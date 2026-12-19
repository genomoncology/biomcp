use super::raw;
use crate::{
    mapped::{Mapped, field_text, push_problem, record},
    raw::Field,
};
use biodata::{DocumentText, PublisherDate, Text};
use biomcp_types::{DrugCrlHeader, Problem, Source};

const SOURCE: Source = Source::FdaCrl;

/// One mapped complete response letter header paired with its served text, when supplied.
#[derive(Debug)]
pub struct Letter {
    /// Published letter metadata; company representative contact fields are omitted.
    pub header: DrugCrlHeader,
    /// Served letter text after omitting the address block and any repeated representative name,
    /// before mechanical fragment splitting.
    pub text: Option<DocumentText>,
    /// Whether the letter's address block and salutation were left out of `text`.
    pub address_omitted: bool,
}

fn record_id(row: &raw::Record) -> Option<Text> {
    if let Some(name) = row.file_name.as_ref().and_then(Field::as_ref)
        && let Some(id) = record(name)
    {
        return Some(id);
    }
    row.application_number
        .as_ref()
        .and_then(Field::as_ref)
        .and_then(|items| items.iter().find_map(Field::as_ref))
        .and_then(record)
}

fn letter_date(
    value: Option<Field<String>>,
    id: Option<Text>,
    problems: &mut Vec<Problem>,
) -> Option<PublisherDate> {
    match value? {
        Field::Value(text) => {
            let parsed =
                match crate::source_date::NumericDate::MonthFirstSlashOrDash.parse(text.trim()) {
                    Some(Ok(day)) => Some(day),
                    _ => {
                        push_problem(problems, SOURCE, id, "letter_date");
                        None
                    }
                };
            Some(PublisherDate::read(&text, parsed))
        }
        Field::Invalid(_) => {
            push_problem(problems, SOURCE, id, "letter_date");
            None
        }
    }
}

fn text_list(
    problems: &mut Vec<Problem>,
    id: Option<Text>,
    field: &str,
    value: Option<Field<Vec<Field<String>>>>,
) -> Box<[Text]> {
    let Some(value) = value else {
        return Box::default();
    };
    match value {
        Field::Value(items) => items
            .into_iter()
            .filter_map(|item| field_text(problems, SOURCE, id.clone(), field, Some(item)))
            .collect(),
        Field::Invalid(_) => {
            push_problem(problems, SOURCE, id, field);
            Box::default()
        }
    }
}

pub(super) fn mapped(row: raw::Record) -> Mapped<Letter> {
    let mut problems = Vec::new();
    let id = record_id(&row);
    let application_numbers = text_list(
        &mut problems,
        id.clone(),
        "application_number",
        row.application_number,
    );
    let letter_date = letter_date(row.letter_date, id.clone(), &mut problems);
    let approver_center = text_list(
        &mut problems,
        id.clone(),
        "approver_center",
        row.approver_center,
    );
    let company_rep = row
        .company_rep
        .as_ref()
        .and_then(Field::as_ref)
        .map(String::as_str);
    let (text, address_omitted) = match row.text {
        Some(Field::Value(value)) if !value.is_empty() => {
            let served = super::text::serve(&value, company_rep);
            let text = (!served.text.is_empty()).then(|| DocumentText::from(served.text));
            (text, served.address_omitted)
        }
        Some(Field::Value(_)) | None => (None, false),
        Some(Field::Invalid(_)) => {
            push_problem(&mut problems, SOURCE, id.clone(), "text");
            (None, false)
        }
    };
    let mut optional = |field, value| field_text(&mut problems, SOURCE, id.clone(), field, value);
    let header = DrugCrlHeader {
        application_numbers,
        letter_date,
        letter_type: optional("letter_type", row.letter_type),
        approval_status: optional("approval_status", row.approval_status),
        company_name: optional("company_name", row.company_name),
        file_name: optional("file_name", row.file_name),
        approver_name: optional("approver_name", row.approver_name),
        approver_title: optional("approver_title", row.approver_title),
        approver_center,
        matched_in: None,
    };
    Mapped {
        value: Letter {
            header,
            text,
            address_omitted,
        },
        problems,
        refusals: crate::Refusal::None,
    }
}
