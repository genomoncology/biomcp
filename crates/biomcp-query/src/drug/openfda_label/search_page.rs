//! Preserve native SPL membership, order and offset paging.
use super::SOURCE;
use crate::{Ctx, Outcome};
use biomcp_adapters::openfda_label as source;
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugPage, DrugSearch, DrugSource, Paged, ReplyBody, Request, StepKind,
};
pub(super) fn apply(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    window: biomcp_adapters::NativeWindow<biomcp_types::DrugHeader>,
    application_types: Option<source::ApplicationTypeCounts>,
    per_row_disambiguate: bool,
    out: &mut Outcome,
) {
    let total = window.total().unwrap_or(0);
    let next_offset = window.next_offset();
    let mut items = window.rows;
    let returned = items.len() as u32;
    crate::status::item(out, returned != 0, false, false);
    if let Some(source) = out.sources.first_mut() {
        source.count = Some(total);
        source.retrieved_count = Some(returned);
    }
    out.page = Some(crate::status::page_info(query.offset(), returned, total));
    untagged_application_types(query, application_types, out);
    nameless(&mut items, out);
    // Search pages already list every SPL set ID in `items`; emit at most one example get step
    // unless a single-record application lookup genuinely tied across multiple labels.
    for item in &items {
        if let Some(get) = crate::next::checked(
            DrugGet::new(item.id.clone(), DrugSource::OpenfdaLabel),
            SOURCE,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[SOURCE],
                Request::GetDrug(get),
                cx.fresh,
            ));
            if !per_row_disambiguate {
                break;
            }
        }
    }
    if let Some(offset) = next_offset {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[SOURCE],
            Request::SearchDrug(query.at_offset(offset)),
            cx.fresh,
        ));
    }
    out.body = (DrugPage {
        items: items.into(),
        total: Some(total),
        application_type_matched: application_types.map(|counts| counts.matched),
        application_type_not_stated: application_types.map(|counts| counts.not_stated),
    })
    .with_query(query.clone());
}

pub(super) fn headers(
    rows: &[source::Record],
    confirmed_rows: usize,
    query: &DrugSearch,
) -> Result<Vec<biomcp_types::DrugHeader>, RequestError> {
    rows.iter()
        .enumerate()
        .map(|(index, record)| {
            let mut header = if let Some(mechanism) = query.mechanism_of_action() {
                let mut header = record.mechanism_header()?;
                header.matched_sentence = record.sentence(MECHANISM, mechanism.as_str())?;
                header
            } else {
                record.header()?
            };
            header.matched_name = query.query().and_then(|name| record.name_match(name));
            if index >= confirmed_rows {
                header.application_type_status =
                    Some(biomcp_types::LabelApplicationTypeStatus::NotStated);
            }
            Ok(header)
        })
        .collect()
}

/// openFDA's Mechanism of Action field.
const MECHANISM: &str = "mechanism_of_action";

/// Describe the normalized mechanism search and its coverage even when no labels are returned.
pub(super) fn mechanism(query: &DrugSearch, out: &mut Outcome) {
    let (Some(mechanism), Some(source)) = (query.mechanism_of_action(), out.sources.first_mut())
    else {
        return;
    };
    if query.query().is_none() {
        match source::scope(query).map(|scope| scope.parse()).transpose() {
            Ok(term) => source.term = term,
            // The selector holds the checked mechanism words, so only a local fault reaches this.
            Err(_) => out.local = crate::status::local(biomcp_fetch::bad_reply(SOURCE, Some(200))),
        }
    }
    let words = biomcp_types::openfda_words(mechanism.as_str());
    let message = format!(
        "The search uses \"{words}\" in the {MECHANISM} field only. Labels without that field or with different wording are excluded. \
         No synonyms or drug class inference are used. Totals count matching labels. When present, matched_sentence quotes the label."
    );
    source
        .notices
        .push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
}

/// Disclose separate confirmed and untagged totals when `--application-type` also kept labels
/// whose openFDA record states no application numbers (1598).
fn untagged_application_types(
    query: &DrugSearch,
    counts: Option<source::ApplicationTypeCounts>,
    out: &mut Outcome,
) {
    let (Some(counts), Some(source)) = (counts, out.sources.first_mut()) else {
        return;
    };
    let types: Vec<&str> = query
        .application_type()
        .iter()
        .map(|kind| kind.prefix())
        .collect();
    let matched_label = if counts.matched == 1 {
        "label states"
    } else {
        "labels state"
    };
    let message = if counts.not_stated == 1 {
        format!(
            "{} {matched_label} a requested application type ({}) and 1 more matching label has no \
             application numbers in openFDA; it follows the confirmed rows marked \
             application_type_status=not-stated without inferring its application type.",
            counts.matched,
            types.join(", ")
        )
    } else {
        format!(
            "{} {matched_label} a requested application type ({}) and {} more matching labels have \
             no application numbers in openFDA; they follow the confirmed rows marked \
             application_type_status=not-stated without inferring their application type.",
            counts.matched,
            types.join(", "),
            counts.not_stated
        )
    };
    source
        .notices
        .push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
}

/// Say plainly which rows have no name, since their labels state none (1060).
fn nameless(items: &mut [biomcp_types::DrugHeader], out: &mut Outcome) {
    let ids: Vec<String> = items
        .iter_mut()
        .filter(|item| item.name.is_none())
        .map(|item| {
            item.name_status = Some(biomcp_types::LabelNameStatus::NotStated);
            item.id.to_string()
        })
        .collect();
    let Some(first) = ids.first() else {
        return;
    };
    let message = format!(
        "No drug name: openFDA gives none and the label's own text marks none for {}. Read one with: get drug {first} --source openfda-label",
        ids.join(", ")
    );
    if let Some(source) = out.sources.first_mut() {
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: message.into(),
                retry_after_seconds: None,
            });
    }
}
