//! Route one EMA label query to product information, opinion/refusal summary, or honest absence.
use super::super::section_name;
use super::SOURCE;
use super::hints::{bare_pi_hint, format_status, hint_text, medicine_name};
use super::load::{LoadedDocs, empty};
use super::render::{all_headings, find_all_smpc, label_body, render_opinion, render_section};
use crate::{Outcome, status};
use biomcp_adapters::ema;
use biomcp_adapters::ema::documents::{DocumentKind, DocumentLink};
use biomcp_adapters::ema::smpc::{self, Selector};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, PdfText, PdfTextState, Reason, Request, Section, SourceStatus, StepKind,
};

pub(super) fn no_medicine_url(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
    report: &biomcp_types::SourceOutcome,
) -> Outcome {
    let mut out = empty(query);
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems.iter().cloned());
    out.sources.push(report.clone());
    let hint = format!(
        "No European product information or summary of opinion is published: EMA's record for {} lists no medicine page URL.",
        medicine_name(&record.header)
    );
    let hint = hint_text(&hint, &mut out);
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        Box::default(),
        hint,
    );
    status::item(&mut out, true, false, false);
    out
}

pub(super) fn answer_one(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
) -> (Outcome, Option<RequestError>, Option<biodata::Text>) {
    let mut out = empty(query);
    out.include_refusals(mapped.refusals);
    out.problems.extend(mapped.problems.iter().cloned());
    out.problems.extend(loaded.page_problems.iter().cloned());
    out.sources
        .push(biomcp_adapters::registry::outcome(SOURCE, SourceStatus::Ok));
    if loaded.docs.product_information.is_none() && loaded.docs.opinion_summary.is_none() {
        none_published(query, loaded.record, &mut out);
        return (out, None, None);
    }
    let (err, refused_url) = match query
        .label_section()
        .map(|s| smpc::parse_selector(s.as_str()))
    {
        Some(Selector::Opinion) => answer_opinion(query, loaded, fresh, budget, false, &mut out),
        Some(Selector::Refusal) => answer_opinion(query, loaded, fresh, budget, true, &mut out),
        Some(Selector::Smpc(asked)) => {
            let answer = answer_smpc(query, loaded, asked, fresh, budget, &mut out);
            if !smpc::known_section(asked) {
                section_name::report(&mut out, SOURCE, asked);
            }
            answer
        }
        None => answer_bare(query, loaded, fresh, budget, &mut out),
    };
    (out, err, refused_url)
}

fn none_published(query: &DrugGet, record: &ema::MedicineRecord, out: &mut Outcome) {
    let status_note = format_status(record);
    let page_note = record
        .medicine_url()
        .map(|u| format!(" Page: {}.", u.as_str()))
        .unwrap_or_default();
    let hint = format!(
        "No European product information or summary of opinion is published on EMA's medicine page for {}{status_note}.{page_note}",
        medicine_name(&record.header)
    );
    let hint = hint_text(&hint, out);
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        Box::default(),
        hint,
    );
    status::item(out, true, false, false);
}

fn answer_bare(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    if loaded.docs.product_information.is_none() {
        return answer_opinion(query, loaded, fresh, budget, false, out);
    }
    let pi_url = loaded
        .docs
        .product_information
        .as_ref()
        .map(|d| d.url.clone());
    let opinion_kind = loaded.docs.opinion_summary.as_ref().map(|d| d.kind);
    let opinion_url = loaded.docs.opinion_summary.as_ref().map(|d| d.url.clone());
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let Some(res) = loaded.load_pi() else {
        none_published(query, &record, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), pi_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    let Some(parsed) = pdf.parsed.as_ref().filter(|p| !p.sections.is_empty()) else {
        no_smpc_headings(query, &record.header, &pdf.doc, out);
        return (None, None);
    };
    status::pdf_item(out, SOURCE, &pdf.status);
    if !query.label_find().is_empty() {
        let res = find_all_smpc(query, &record, pdf, parsed, fetched, budget, out);
        return match res {
            Ok(()) => (None, None),
            Err(error) => (Some(error), None),
        };
    }
    let sections = all_headings(parsed, opinion_kind);
    let hint = bare_pi_hint(
        &record,
        &pdf.doc,
        opinion_kind.map(DocumentKind::selector_name),
        opinion_url.as_ref(),
    );
    let hint = hint_text(&hint, out);
    out.body = label_body(
        query,
        record.header,
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        hint,
    );
    (None, None)
}

fn answer_smpc(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    asked: &str,
    fresh: bool,
    budget: usize,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let opinion = loaded.docs.opinion_summary.clone();
    if loaded.docs.product_information.is_none() {
        no_pi_yet(query, &record, opinion.as_ref(), fresh, out);
        return (None, None);
    }
    let pi_url = loaded
        .docs
        .product_information
        .as_ref()
        .map(|d| d.url.clone());
    let Some(res) = loaded.load_pi() else {
        no_pi_yet(query, &record, opinion.as_ref(), fresh, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), pi_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    let Some(parsed) = pdf.parsed.as_ref().filter(|p| !p.sections.is_empty()) else {
        no_smpc_headings(query, &record.header, &pdf.doc, out);
        return (None, None);
    };
    status::pdf_item(out, SOURCE, &pdf.status);
    let Some(section) = parsed.get(asked) else {
        let sections = all_headings(parsed, opinion.as_ref().map(|o| o.kind));
        let hint = if smpc::known_section(asked) {
            format!(
                "{}'s European product information has no {asked} section; sections lists the sections it has, and label_section (--label-section on the command line) reads one.",
                medicine_name(&record.header)
            )
        } else {
            format!("{}.", section_name::hint(SOURCE, asked))
        };
        let hint = hint_text(&hint, out);
        out.body = label_body(
            query,
            record.header,
            Section::Empty {
                source: SOURCE,
                record: None,
            },
            sections,
            hint,
        );
        return (None, None);
    };
    let res = render_section(
        query,
        &record,
        &pdf.doc,
        section,
        (fetched, fresh, budget),
        out,
    );
    match res {
        Ok(()) => (None, None),
        Err(error) => (Some(error), None),
    }
}

fn answer_opinion(
    query: &DrugGet,
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    budget: usize,
    require_refusal: bool,
    out: &mut Outcome,
) -> (Option<RequestError>, Option<biodata::Text>) {
    let record = loaded.record.clone();
    let fetched = loaded.page_fetched;
    let has_pi = loaded.docs.product_information.is_some();
    let op_meta = loaded.docs.opinion_summary.clone();
    let missing_refusal = require_refusal
        && op_meta
            .as_ref()
            .is_none_or(|d| d.kind != DocumentKind::RefusalSummary);
    if op_meta.is_none() || missing_refusal {
        missing_opinion(query, &record, op_meta.as_ref(), require_refusal, out);
        return (None, None);
    }
    let op_url = op_meta.as_ref().map(|d| d.url.clone());
    let Some(res) = loaded.load_opinion() else {
        none_published(query, &record, out);
        return (None, None);
    };
    let pdf = match res {
        Ok(pdf) => pdf,
        Err(error) => return (Some(*error), op_url),
    };
    if !pdf.status.state.readable() {
        unreadable_pdf(query, &record.header, &pdf.doc, &pdf.status, out);
        return (None, None);
    }
    status::pdf_item(out, SOURCE, &pdf.status);
    match render_opinion(query, &record, pdf, has_pi, (fetched, fresh, budget), out) {
        Ok(()) => (None, None),
        Err(error) => (Some(error), None),
    }
}

fn missing_opinion(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    op_meta: Option<&DocumentLink>,
    require_refusal: bool,
    out: &mut Outcome,
) {
    let kind_name = if require_refusal {
        "refusal summary"
    } else {
        "summary of opinion"
    };
    let extra = op_meta
        .map(|d| format!(" EMA publishes a {} instead.", d.kind.selector_name()))
        .unwrap_or_default();
    let hint = format!(
        "No {kind_name} is published on EMA's medicine page for {}.{}",
        medicine_name(&record.header),
        extra
    );
    let hint = hint_text(&hint, out);
    let sections = op_meta
        .map(|d| d.kind.selector_text())
        .into_iter()
        .collect();
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        hint,
    );
    status::item(out, true, false, false);
}

fn no_pi_yet(
    query: &DrugGet,
    record: &ema::MedicineRecord,
    opinion: Option<&DocumentLink>,
    fresh: bool,
    out: &mut Outcome,
) {
    let status_note = format_status(record);
    let (sections, hint) = if let Some(op) = opinion {
        let sel = op.kind.selector_name();
        let sel_text = op.kind.selector_text();
        if let Some(req) =
            crate::next::checked(query.for_label(sel_text.clone()), SOURCE, &mut out.problems)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Section,
                &[SOURCE],
                Request::GetDrug(req),
                fresh,
            ));
        }
        (
            std::iter::once(sel_text).collect(),
            format!(
                "No European product information (SmPC) is published yet for {}{status_note}. EMA has published a {}; pass label_section {sel} (--label-section {sel}) to read it.",
                medicine_name(&record.header),
                op.kind.label()
            ),
        )
    } else {
        (
            Box::default(),
            format!(
                "No European product information (SmPC) is published yet for {}{status_note}.",
                medicine_name(&record.header)
            ),
        )
    };
    let hint = hint_text(&hint, out);
    out.body = label_body(
        query,
        record.header.clone(),
        Section::Empty {
            source: SOURCE,
            record: None,
        },
        sections,
        hint,
    );
    status::item(out, true, false, false);
}

fn unreadable_pdf(
    query: &DrugGet,
    header: &DrugHeader,
    doc: &DocumentLink,
    pdf: &PdfText,
    out: &mut Outcome,
) {
    let (reason, why) = match pdf.state {
        PdfTextState::NoText => (
            Reason::Unsupported,
            "the PDF has no embedded text (such as a scan)",
        ),
        PdfTextState::TooLarge => (
            Reason::TooLarge,
            "the PDF exceeds BioMCP's page or size limits",
        ),
        PdfTextState::Garbled => (
            Reason::BadReply,
            "its fonts lack a usable character map and read as gibberish",
        ),
        PdfTextState::Unsupported => (
            Reason::Unsupported,
            "the PDF requires a password or uses an unsupported feature",
        ),
        PdfTextState::Damaged => (Reason::BadReply, "the PDF structure is damaged"),
        PdfTextState::Refused => (
            Reason::DeadlineExceeded,
            "reading exceeded BioMCP's memory or time limit",
        ),
        PdfTextState::Text | PdfTextState::Partial => {
            (Reason::BadReply, "its text could not be read")
        }
    };
    let hint = format!(
        "EMA's published {} ({}) could not be read: {why}.",
        doc.kind.label(),
        doc.url.as_str()
    );
    let hint = hint_text(&hint, out);
    out.body = label_body(
        query,
        header.clone(),
        Section::unavailable(SOURCE, reason),
        Box::default(),
        hint,
    );
    status::pdf_item(out, SOURCE, pdf);
}

fn no_smpc_headings(query: &DrugGet, header: &DrugHeader, doc: &DocumentLink, out: &mut Outcome) {
    let hint = format!(
        "EMA's published {} ({}) could not be read: no standard SmPC section headings were found in Annex I.",
        doc.kind.label(),
        doc.url.as_str()
    );
    let hint = hint_text(&hint, out);
    out.body = label_body(
        query,
        header.clone(),
        Section::unavailable(SOURCE, Reason::BadReply),
        Box::default(),
        hint,
    );
    status::item(out, true, false, true);
}
