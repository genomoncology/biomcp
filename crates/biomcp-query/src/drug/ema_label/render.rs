//! Render paged or excerpt-searched EMA label sections and opinion summaries into reply bodies.
use super::SOURCE;
use super::hints::{format_status, hint_text, medicine_name, no_room_hint, non_authorised_hint};
use super::load::LoadedPdf;
use crate::{Outcome, status};
use biomcp_adapters::ema::documents::{self, DocumentKind, DocumentLink};
use biomcp_adapters::ema::smpc::{self, ParsedProductInfo, ParsedSection};
use biomcp_adapters::{ema, received_date};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, DrugLabel, DrugLabelText, ReplyBody, Request, Section, StepKind,
};

pub(super) fn render_opinion(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    pdf: &LoadedPdf,
    has_pi: bool,
    (fetched, fresh, budget): (Option<i64>, bool, usize),
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let parts = vec![pdf.text.as_str().trim().to_owned()];
    let heading = pdf.doc.kind.selector_name();
    let reference = documents::reference(&record.header.id, record.revision_number(), &pdf.doc)?;
    let mut data = if !query.label_find().is_empty() {
        smpc::find_in_parts(reference, heading, &parts, query.label_find(), budget)?
    } else {
        let offset = query.section_offset().unwrap_or(0);
        let limit = query.section_limit().unwrap_or(50);
        smpc::page_section(reference, heading, &parts, offset, limit, budget)?
    };
    data.retrieved = received_date(fetched);
    if query.label_find().is_empty() {
        attach_page_next(query, fresh, &data, out);
    }
    let hint = if !has_pi {
        let status_note = format_status(record);
        Some(format!(
            "No European product information (SmPC) is published yet for {}{status_note}; showing EMA's {} ({}).",
            medicine_name(&record.header),
            pdf.doc.kind.label(),
            pdf.doc.url.as_str()
        ))
    } else {
        no_room_hint(&data)
    };
    let hint = hint.as_deref().and_then(|text| hint_text(text, out));
    let sections = std::iter::once(pdf.doc.kind.selector_text()).collect();
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Data {
            source: SOURCE,
            data,
        },
        sections,
        hint,
    );
    Ok(())
}

pub(super) fn render_section(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    doc: &DocumentLink,
    section: &ParsedSection,
    (fetched, fresh, budget): (Option<i64>, bool, usize),
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let reference = documents::reference(&record.header.id, record.revision_number(), doc)?;
    let heading = section.heading.heading.as_str();
    let mut data = if !query.label_find().is_empty() {
        smpc::find_in_parts(
            reference,
            heading,
            &section.parts,
            query.label_find(),
            budget,
        )?
    } else {
        let offset = query.section_offset().unwrap_or(0);
        let limit = query.section_limit().unwrap_or(50);
        smpc::page_section(reference, heading, &section.parts, offset, limit, budget)?
    };
    data.retrieved = received_date(fetched);
    if query.label_find().is_empty() {
        attach_page_next(query, fresh, &data, out);
    }
    let hint = no_room_hint(&data).or_else(|| non_authorised_hint(record, doc));
    let hint = hint.as_deref().and_then(|text| hint_text(text, out));
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Data {
            source: SOURCE,
            data,
        },
        Box::default(),
        hint,
    );
    Ok(())
}

pub(super) fn find_all_smpc(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    pdf: &LoadedPdf,
    parsed: &ParsedProductInfo,
    fetched: Option<i64>,
    budget: usize,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let mut matched: Option<DrugLabelText> = None;
    let mut readable: Option<DrugLabelText> = None;
    let mut other_sections = Vec::new();
    for section in parsed.searchable_sections() {
        let reference =
            documents::reference(&record.header.id, record.revision_number(), &pdf.doc)?;
        let data = smpc::find_in_parts(
            reference,
            section.heading.heading.as_str(),
            &section.parts,
            query.label_find(),
            budget,
        )?;
        if data.search.as_ref().is_some_and(|s| s.matched) {
            if matched.is_some() {
                other_sections.push(section.heading.heading.clone());
            } else {
                matched = Some(data);
            }
        } else if readable.is_none() {
            readable = Some(data);
        }
    }
    let hint = match (matched.is_some(), other_sections.is_empty()) {
        (false, _) => Some("No matches in the European product information sections."),
        (true, false) => Some("Use label_section to read other matches."),
        (true, true) => None,
    };
    let hint = hint.and_then(|text| hint_text(text, out));
    let label = match matched.or(readable) {
        Some(mut data) => {
            data.retrieved = received_date(fetched);
            Section::Data {
                source: SOURCE,
                data,
            }
        }
        None => Section::Empty {
            source: SOURCE,
            record: None,
        },
    };
    out.body = label_body(
        query,
        record.header.clone(),
        label,
        other_sections.into(),
        hint,
    );
    Ok(())
}

pub(super) fn all_headings(
    parsed: &ParsedProductInfo,
    opinion: Option<DocumentKind>,
) -> Box<[biodata::Text]> {
    parsed
        .headings()
        .into_iter()
        .chain(opinion.map(DocumentKind::selector_text))
        .collect()
}

pub(super) fn label_body(
    query: &DrugGet,
    identity: DrugHeader,
    label: Section<DrugLabelText>,
    sections: Box<[biodata::Text]>,
    hint: Option<biodata::Text>,
) -> biomcp_types::ReplyData {
    let mut outline = biodata::DrugLabelOutline::default();
    outline.sections = sections;
    (DrugLabel {
        identity,
        boxed_warning_notice: None,
        hint,
        outline,
        label,
    })
    .with_query(query.clone())
}

fn attach_page_next(query: &DrugGet, fresh: bool, data: &DrugLabelText, out: &mut Outcome) {
    let offset = data.offset;
    let returned = data.fragments.len() as u32;
    let total = data.total.unwrap_or(0);
    out.page = Some(status::page_info(offset, returned, total));
    if let Some(next) = offset
        .checked_add(returned)
        .filter(|n| u64::from(*n) < total)
        && let Some(request) =
            crate::next::checked(query.at_section_offset(next), SOURCE, &mut out.problems)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[SOURCE],
            Request::GetDrug(request),
            fresh,
        ));
    }
}
