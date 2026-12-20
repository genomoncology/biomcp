use super::raw;
use biodata::AuthorizationDateRole;
use biodata::{Attribution, AuthorizationDate, AuthorizationEvent, DrugIdentityLevel, Text};
#[cfg(feature = "fetch")]
use biomcp_types::{DrugCard, DrugSection, EmaRegulatoryFlags};
use biomcp_types::{DrugHeader, DrugSource};
/// EMA's own words for its medicine date keys, from two EMA pages:
/// - "Download website data in JSON data format", section "Medicines through centralised procedure -
///   data included":
///   <https://www.ema.europa.eu/en/about-us/about-website/download-website-data-json-data-format>.
///   It names "first published date" and "last updated date". It also names the
///   `european_commission_decision_date` key "European Commission decision date", which its
///   value does not bear out, as below.
/// - Each medicine's EPAR page, for example
///   <https://www.ema.europa.eu/en/medicines/human/EPAR/tecovirimat-siga>, shows the
///   `marketing_authorisation_date` value as "Marketing authorisation issued", the
///   `opinion_adopted_date` value as "Opinion adopted", and the `european_commission_decision_date`
///   value only beside "Latest procedure affecting product information" and its reference.
///
/// The `european_commission_decision_date` key is not the decision's date. For Tecovirimat SIGA
/// (read 2026-11-11) it holds 28/05/2026 beside REF/0000287477, while EMA's referral page and
/// referrals file give 29/05/2026 as the European Commission decision date for that procedure.
/// So its date is reported under [`LATEST_PROCEDURE_ROLE`] and no date carries the decision name.
///
/// Neither page labels the other date keys, such as `start_of_evaluation_date` or
/// `withdrawal_of_application_date`, so those keep their native name only.
fn date_label(role: &str) -> Option<Text> {
    Some(match role {
        LATEST_PROCEDURE_ROLE => biodata::text!("Latest procedure affecting product information"),
        "marketing_authorisation_date" => biodata::text!("Marketing authorisation issued"),
        "opinion_adopted_date" => biodata::text!("Opinion adopted"),
        "first_published_date" => biodata::text!("first published date"),
        "last_updated_date" => biodata::text!("last updated date"),
        _ => return None,
    })
}
/// EMA's native key whose value the EPAR page shows as the latest procedure's date.
const LATEST_PROCEDURE_KEY: &str = "european_commission_decision_date";
/// Role for that value, named for what EMA's product page shows beside it.
pub(super) const LATEST_PROCEDURE_ROLE: &str =
    "latest_procedure_affecting_product_information_date";
/// The role a native date key is reported under.
fn role(key: &str) -> &str {
    if key == LATEST_PROCEDURE_KEY {
        LATEST_PROCEDURE_ROLE
    } else {
        key
    }
}
/// Each date role in the event, labelled only with EMA's published words. The EPAR page shows
/// the latest procedure reference beside the latest procedure's date, so it is kept there.
pub(super) fn date_roles(
    row: &raw::Medicine,
    problems: &mut crate::mapped::Problems,
    event: &AuthorizationEvent,
) -> Box<[AuthorizationDateRole]> {
    event
        .dates
        .iter()
        .map(|date| {
            let mut record = AuthorizationDateRole::new(date.role.clone());
            record.label = date_label(date.role.as_str());
            record.procedure = (date.role.as_str() == LATEST_PROCEDURE_ROLE)
                .then(|| {
                    item(
                        row,
                        problems,
                        "latest_procedure_affecting_product_information",
                    )
                })
                .flatten();
            record
        })
        .collect()
}
pub(super) fn header(row: &raw::Medicine, problems: &mut crate::mapped::Problems) -> DrugHeader {
    problems.required(
        "_bundle_meta.timestamp",
        row.meta
            .timestamp
            .as_ref()
            .and_then(crate::raw::Field::as_ref),
    );
    DrugHeader {
        name_resolution: None,
        matched_name: None,
        matched_sentence: None,
        currency_notice: None,
        name_status: None,
        application_type_status: None,
        identity: {
            let mut record = biodata::DrugIdentity::new(
                row.id.clone(),
                DrugSource::Ema.source().text(),
                DrugIdentityLevel::Unknown,
            );
            // The feed's category describes Human/Veterinary, not identity granularity.
            record.name = {
                let name = item(row, problems, "name_of_medicine");
                problems.required("name_of_medicine", name)
            };

            record.r#type = {
                let category = item(row, problems, "category");
                problems.required("category", category)
            };
            record.url = item(row, problems, "medicine_url");
            record
        },
    }
}
#[cfg(feature = "fetch")]
pub(super) fn card(row: &raw::Medicine, problems: &mut crate::mapped::Problems) -> DrugCard {
    DrugCard {
        header: header(row, problems),
        cross_references: Box::default(),
        parents: Box::default(),
        products: Box::default(),
        formulations: Box::default(),
        retrieved: None,
        available_sections: vec![DrugSection::Regulatory, DrugSection::Label].into(),
        next: Box::default(),
        content_revision: None,
        details: {
            let mut record = biodata::DrugRecordDetails::default();

            record.version = item(row, problems, "revision_number");
            record.updated = problems.optional(
                "last_updated_date",
                row.field("last_updated_date")
                    .map(|value| value.map(raw::date)),
            );
            record
        },
    }
}
pub(super) fn event(
    row: &raw::Medicine,
    problems: &mut crate::mapped::Problems,
) -> AuthorizationEvent {
    let dates = row
        .fields
        .iter()
        .filter(|(key, _)| key.ends_with("_date"))
        .filter_map(|(key, _)| {
            Some(AuthorizationDate::new(
                problems.optional(key, Some(Text::new(role(key))))?,
                problems.optional(key, row.field(key).map(|value| value.map(raw::date)))?,
            ))
        })
        .collect();
    {
        let mut record = AuthorizationEvent::new(row.id.clone(), {
            let mut converted = Attribution::new(row.source.clone());
            converted.record = Some(row.record.clone());
            converted.version = item(row, problems, "revision_number");
            converted.release = problems.required(
                "_bundle_meta.timestamp",
                row.meta
                    .timestamp
                    .as_ref()
                    .and_then(crate::raw::Field::as_ref)
                    .cloned(),
            );
            converted.submitter = item(
                row,
                problems,
                "marketing_authorisation_developer_applicant_holder",
            );
            converted.url = item(row, problems, "medicine_url");
            converted
        });
        record.status = {
            let status = item(row, problems, "medicine_status");
            problems.required("medicine_status", status)
        };
        record.kind = item(row, problems, "opinion_status");
        record.dates = dates;
        record.indication = problems.optional(
            "therapeutic_indication",
            row.field("therapeutic_indication").map(|value| {
                value.and_then(|text| {
                    crate::mapped::source_text(&crate::source_text::decode_entities(text))
                })
            }),
        );
        record
    }
}

#[cfg(feature = "fetch")]
pub(super) fn flags(
    row: &raw::Medicine,
    problems: &mut crate::mapped::Problems,
) -> Option<EmaRegulatoryFlags> {
    let flags = EmaRegulatoryFlags {
        conditional_approval: yes_no(row, problems, "conditional_approval"),
        orphan_medicine: yes_no(row, problems, "orphan_medicine"),
        prime_priority_medicine: yes_no(row, problems, "prime_priority_medicine"),
        accelerated_assessment: yes_no(row, problems, "accelerated_assessment"),
        exceptional_circumstances: yes_no(row, problems, "exceptional_circumstances"),
        additional_monitoring: yes_no(row, problems, "additional_monitoring"),
        advanced_therapy: yes_no(row, problems, "advanced_therapy"),
        biosimilar: yes_no(row, problems, "biosimilar"),
        generic: yes_no(row, problems, "generic"),
        patient_safety: yes_no(row, problems, "patient_safety"),
    };
    (!flags.is_empty()).then_some(flags)
}

#[cfg(feature = "fetch")]
pub(super) fn semicolon_list(
    row: &raw::Medicine,
    problems: &mut crate::mapped::Problems,
    field: &str,
) -> Box<[Text]> {
    let Some(raw) = row.field(field) else {
        return Box::default();
    };
    let Some(text) = problems.optional(field, Some(raw)) else {
        return Box::default();
    };
    let decoded = crate::source_text::decode_entities(text);
    decoded
        .split(';')
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                None
            } else {
                problems.optional(field, Some(crate::mapped::source_text(trimmed)))
            }
        })
        .collect()
}

#[cfg(feature = "fetch")]
fn yes_no(
    row: &raw::Medicine,
    problems: &mut crate::mapped::Problems,
    field: &str,
) -> Option<bool> {
    let value = row.field(field)?;
    let parsed = value.and_then(|text| {
        let trimmed = text.trim();
        if trimmed.eq_ignore_ascii_case("yes") {
            Ok(Some(true))
        } else if trimmed.eq_ignore_ascii_case("no") {
            Ok(Some(false))
        } else if trimmed.is_empty() {
            Ok(None)
        } else {
            Err(biomcp_decode::BadReply)
        }
    });
    problems.optional(field, Some(parsed)).flatten()
}

fn item(row: &raw::Medicine, problems: &mut crate::mapped::Problems, field: &str) -> Option<Text> {
    problems.optional(
        field,
        row.field(field)
            .map(|value| value.and_then(crate::mapped::source_text)),
    )
}
