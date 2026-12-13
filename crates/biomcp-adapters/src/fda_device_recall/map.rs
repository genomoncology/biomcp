use super::raw;
use crate::{
    mapped::{Mapped, field_text, push_problem, record},
    raw::Field,
};
use biodata::Text;
use biodata::{DeviceRecall, DeviceRecallHeader};
use biomcp_types::{Problem, Source};
#[cfg(feature = "fetch")]
use {biodata::DeviceRecallSummary, biomcp_types::DiagnosticCandidate};
const SOURCE: Source = Source::FdaDeviceRecall;
fn list(
    value: Option<Field<Vec<Field<Text>>>>,
    field: &str,
    id: Option<Text>,
    problems: &mut Vec<Problem>,
) -> Option<Box<[Text]>> {
    let values = match value? {
        Field::Value(values) => values,
        Field::Invalid(_) => {
            push_problem(problems, SOURCE, id, field);
            return None;
        }
    };
    let values: Box<[_]> = values
        .into_iter()
        .filter_map(|v| {
            let value = v.value();
            if value.is_none() {
                push_problem(problems, SOURCE, id.clone(), field);
            }
            value
        })
        .collect();
    (!values.is_empty()).then_some(values)
}
pub(super) fn mapped(row: raw::Record) -> Mapped<DeviceRecall> {
    let mut problems = Vec::new();
    let id = record(&row.product_res_number);
    let initiated = row.event_date_initiated.map(|value| {
        value
            .value()
            .map(|text| match text.parse::<biodata::PartialDate>() {
                Ok(day) if day.day().is_some() => day.into(),
                _ => biodata::PublisherDate::SourceText(text),
            })
    });
    if initiated
        .as_ref()
        .is_some_and(|value| value.as_ref().is_none_or(|date| date.date().is_none()))
    {
        push_problem(&mut problems, SOURCE, id.clone(), "event_date_initiated");
    }
    let mut text = |field, value| {
        if matches!(field, "res_event_number" | "product_code" | "recall_status") {
            crate::mapped::field_code_text(&mut problems, SOURCE, id.clone(), field, value)
        } else {
            field_text(&mut problems, SOURCE, id.clone(), field, value)
        }
    };
    let header = {
        let mut record = DeviceRecallHeader::new(row.product_res_number);
        record.event_number = text("res_event_number", row.res_event_number);
        record.firm = text("recalling_firm", row.recalling_firm);
        record.product_code = text("product_code", row.product_code);
        record.status = text("recall_status", row.recall_status);
        record.initiated = initiated.flatten();
        record
    };
    let reason = text("reason_for_recall", row.reason_for_recall);
    let root_cause = text("root_cause_description", row.root_cause_description);
    let product_description = text("product_description", row.product_description);
    let distribution_pattern = text("distribution_pattern", row.distribution_pattern);
    let k_numbers = list(row.k_numbers, "k_numbers", id.clone(), &mut problems);
    let pma_numbers = list(row.pma_numbers, "pma_numbers", id, &mut problems);
    Mapped {
        refusals: crate::Refusal::None,
        value: {
            let mut record = Row {
                header,
                product_description,
                reason,
            }
            .card();
            record.root_cause = root_cause;
            record.distribution_pattern = distribution_pattern;
            record.k_numbers = k_numbers;
            record.pma_numbers = pma_numbers;
            record
        },
        problems,
    }
}
#[cfg(feature = "fetch")]
pub(super) fn classification(row: raw::Enforcement) -> Mapped<Option<Text>> {
    let mut problems = Vec::new();
    let value = crate::mapped::field_code_text(
        &mut problems,
        SOURCE,
        record(row.recall_number),
        "classification",
        row.classification,
    );
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }
}
#[cfg(feature = "fetch")]
/// The exact enforcement record adds its classification and seriousness fields to the card.
/// An empty native string states no value.
pub(super) fn enforcement(row: raw::Enforcement, card: &mut DeviceRecall) -> Vec<Problem> {
    let mut problems = Vec::new();
    let id = record(&row.recall_number);
    let given = |value: Option<Field<String>>| {
        value.filter(|v| !matches!(v.as_ref(), Some(s) if s.trim().is_empty()))
    };
    let mut text = |field, value, code| {
        if code {
            crate::mapped::field_code_text(&mut problems, SOURCE, id.clone(), field, given(value))
        } else {
            field_text(&mut problems, SOURCE, id.clone(), field, given(value))
        }
    };
    card.classification = text("classification", row.classification, true);
    card.voluntary_mandated = text("voluntary_mandated", row.voluntary_mandated, true);
    card.initial_firm_notification = text(
        "initial_firm_notification",
        row.initial_firm_notification,
        false,
    );
    card.product_quantity = text("product_quantity", row.product_quantity, false);
    let mut date = |field, value| {
        crate::fda_drug_recall::date(SOURCE, value, field, id.clone(), &mut problems)
    };
    card.classified = date("center_classification_date", row.center_classification_date);
    card.reported = date("report_date", row.report_date);
    problems
}
/// The search fields of one native recall record: its header, product description and reason.
pub(super) struct Row {
    header: DeviceRecallHeader,
    product_description: Option<Text>,
    reason: Option<Text>,
}
impl Row {
    fn card(self) -> DeviceRecall {
        {
            let mut record = DeviceRecall::new(self.header);
            record.reason = self.reason;
            record.product_description = self.product_description;
            record
        }
    }
}
#[cfg(feature = "fetch")]
/// The compact search row of one native recall record.
pub(super) fn row(row: raw::Record, problems: &mut Vec<Problem>) -> Row {
    let row = mapped(row);
    problems.extend(row.problems);
    Row {
        header: row.value.header,
        product_description: row.value.product_description,
        reason: row.value.reason,
    }
}
#[cfg(feature = "fetch")]
/// An enforcement record without its recall record retains the shared identity and its own
/// reason_for_recall, which both openFDA datasets publish (0901).
pub(super) fn bare(class: &mut raw::Enforcement, problems: &mut Vec<Problem>) -> Row {
    let reason = field_text(
        problems,
        SOURCE,
        record(&class.recall_number),
        "reason_for_recall",
        class.reason_for_recall.take(),
    );
    Row {
        header: DeviceRecallHeader::new(class.recall_number.clone()),
        product_description: None,
        reason,
    }
}
#[cfg(feature = "fetch")]
/// A card backed only by an exact enforcement record.
pub(super) fn enforcement_card(mut row: raw::Enforcement) -> Mapped<DeviceRecall> {
    let mut problems = Vec::new();
    let mut value = bare(&mut row, &mut problems).card();
    problems.extend(enforcement(row, &mut value));
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }
}
#[cfg(feature = "fetch")]
/// One search row; a row without an enforcement record states no classification.
pub(super) fn candidate(
    row: Row,
    class: Option<raw::Enforcement>,
    problems: &mut Vec<Problem>,
) -> DiagnosticCandidate {
    let classification = class.and_then(|row| {
        let row = classification(row);
        problems.extend(row.problems);
        row.value
    });
    DiagnosticCandidate::DeviceRecall {
        recall: {
            let mut record = DeviceRecallSummary::new(row.header);
            record.classification = classification;
            record.product_description = row.product_description;
            record.reason = row.reason;
            record
        },
    }
}
