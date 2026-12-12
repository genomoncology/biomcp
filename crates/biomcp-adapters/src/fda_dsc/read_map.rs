//! Map FDA index rows and communication pages, retaining conflicting dates.
use super::{
    html::Date,
    page::{Listed, Page},
};
use biodata::{DrugSafetyCommunicationText, PartialDate, Text};
use biomcp_types::{DrugSafetyCommunication, Problem, ProblemCode, Source};

/// One communication as a get returns it, with its page's visible text: the page's facts under
/// the index's. A page with no visible text is an error, which a get refuses.
pub(super) fn communication(
    listed: &Listed,
    page: Page,
    problems: &mut Vec<Problem>,
) -> Result<(DrugSafetyCommunication, DrugSafetyCommunicationText), biodata::Error> {
    let text = crate::native_text::admit(&page.text)?.into();
    let read = with_page(listed, page, problems);
    Ok((row(listed, Some(read), problems), text))
}

pub(super) fn with_page(
    listed: &Listed,
    page: Page,
    problems: &mut Vec<Problem>,
) -> DrugSafetyCommunication {
    DrugSafetyCommunication {
        communication: biodata::DrugSafetyCommunication {
            id: listed.id.clone(),
            title: listed.title.clone(),
            date: None,
            issued: reported_date(page.issued, &listed.id, "issued", problems),
            updated: reported_date(page.updated, &listed.id, "updated", problems),
            url: listed.url.clone(),
            applications: page.applications.into(),
            drugs: page.drugs.into(),
        },
        page_read: true,
        matched_in: Box::default(),
    }
}

/// FDA's index states the title, date and address; a page read adds what it states.
pub(super) fn row(
    listed: &Listed,
    read: Option<DrugSafetyCommunication>,
    problems: &mut Vec<Problem>,
) -> DrugSafetyCommunication {
    let mut row = read.unwrap_or_else(|| DrugSafetyCommunication {
        communication: biodata::DrugSafetyCommunication {
            id: listed.id.clone(),
            title: listed.title.clone(),
            date: None,
            issued: None,
            updated: None,
            url: listed.url.clone(),
            applications: Box::default(),
            drugs: Box::default(),
        },
        page_read: false,
        matched_in: Box::default(),
    });
    row.title = listed.title.clone();
    row.url = listed.url.clone();
    row.date = reported_date(listed.date, &row.id, "date", problems);
    if row.date.zip(row.issued).is_some_and(|(a, b)| a != b) {
        problems.push(Problem {
            source: Source::FdaDsc,
            record: Some(row.id.clone()),
            field: "issued".into(),
            code: ProblemCode::IdentityConflict,
        });
    }
    row
}

fn reported_date(
    date: Date,
    id: &Text,
    field: &str,
    problems: &mut Vec<Problem>,
) -> Option<PartialDate> {
    match date.transpose() {
        Ok(date) => date,
        Err(code) => {
            problems.push(Problem {
                source: Source::FdaDsc,
                record: Some(id.clone()),
                field: field.into(),
                code,
            });
            None
        }
    }
}
