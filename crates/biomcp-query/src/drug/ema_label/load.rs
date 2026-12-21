//! Fetch EMA medicine metadata and pages, cache PDF reads within one call, and finalize outcomes.
use super::SOURCE;
use super::answers::{answer_one, no_medicine_url};
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::ema;
use biomcp_adapters::ema::documents::{self, DocumentLink, MedicineDocuments};
use biomcp_adapters::ema::smpc::{self, ParsedProductInfo};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugLabel, PdfText, Problem, ReplyBody, Section, SourceStatus, StepKind,
};

const FIND_PART_OVERHEAD: usize = 700;

/// Read EMA label sections for one or more queries sharing the same EMA product number.
pub(in crate::drug) fn get_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let multi = queries.len() > 1;
    let mut left = cx.label_bytes;
    let outcomes = queries
        .chunk_by(|a, b| a.input() == b.input())
        .flat_map(|group| read_group(cx, group, deadline, multi, &mut left))
        .collect();
    command.finish(deadline.remaining());
    outcomes
}

/// Cached PDF reads within one call so comma-separated headings read each PDF at most once.
pub(super) struct LoadedDocs<'a> {
    leg: &'a Leg<'a>,
    pub(super) record: &'a ema::MedicineRecord,
    pub(super) docs: MedicineDocuments,
    pub(super) page_problems: Vec<Problem>,
    pub(super) page_fetched: Option<i64>,
    pi: Option<Result<LoadedPdf, RequestError>>,
    opinion: Option<Result<LoadedPdf, RequestError>>,
}

pub(super) struct LoadedPdf {
    pub(super) doc: DocumentLink,
    pub(super) status: PdfText,
    pub(super) text: biodata::DocumentText,
    pub(super) parsed: Option<ParsedProductInfo>,
}

impl LoadedDocs<'_> {
    pub(super) fn load_pi(&mut self) -> Option<&Result<LoadedPdf, RequestError>> {
        let doc = self.docs.product_information.clone()?;
        if self.pi.is_none() {
            let loaded = documents::read_pdf(self.leg, &doc.url).map(|(status, text)| {
                let parsed = status
                    .state
                    .readable()
                    .then(|| smpc::parse_smpc(text.as_str()));
                LoadedPdf {
                    doc,
                    status,
                    text,
                    parsed,
                }
            });
            self.pi = Some(loaded);
        }
        self.pi.as_ref()
    }

    pub(super) fn load_opinion(&mut self) -> Option<&Result<LoadedPdf, RequestError>> {
        let doc = self.docs.opinion_summary.clone()?;
        if self.opinion.is_none() {
            let loaded = documents::read_pdf(self.leg, &doc.url).map(|(status, text)| LoadedPdf {
                doc,
                status,
                text,
                parsed: None,
            });
            self.opinion = Some(loaded);
        }
        self.opinion.as_ref()
    }
}

fn read_group(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    deadline: Deadline<'_>,
    multi: bool,
    left: &mut usize,
) -> Vec<Outcome> {
    let Some(first) = queries.first() else {
        return Vec::new();
    };
    if !first.supports_sections() {
        return queries
            .iter()
            .map(|q| crate::drug::unsupported(q.source(), empty(q)))
            .collect();
    }
    let id = match first.native_input() {
        Ok(id) => id,
        Err(_) => {
            return queries
                .iter()
                .map(|q| crate::drug::rejected_input(q.source(), "input", empty(q)))
                .collect();
        }
    };
    let leg = cx.fetch.leg(&ema::SPEC, deadline).fresh(cx.fresh);
    let mapped = match ema::medicine(&leg, &id) {
        Ok(mapped) => mapped,
        Err(error) => {
            let report = status::source(SOURCE, leg.finish(), Some(error));
            return failed_all(queries, &report, error, None);
        }
    };
    let Some(record) = mapped.value.clone() else {
        let report = status::source(SOURCE, leg.finish(), None);
        return absent_all(queries, &mapped, &report);
    };
    let Some(medicine_url) = record.medicine_url() else {
        let report = status::source(SOURCE, leg.finish(), None);
        return queries
            .iter()
            .map(|q| no_medicine_url(q, &record, &mapped, &report))
            .collect();
    };
    let (html, page_fetched) = match documents::fetch_medicine_page(&leg, medicine_url.as_str()) {
        Ok(page) => page,
        Err(error) => {
            let report = status::source(SOURCE, leg.finish(), Some(error));
            return failed_all(queries, &report, error, None);
        }
    };
    let page_docs = documents::parse_medicine_page(
        Some(&id),
        &html,
        record.medicine_status().map(biodata::Text::as_str),
        record.opinion_status().map(biodata::Text::as_str),
    );
    let mut loaded = LoadedDocs {
        leg: &leg,
        record: &record,
        docs: page_docs.value,
        page_problems: page_docs.problems,
        page_fetched,
        pi: None,
        opinion: None,
    };
    let parts = answer_group(queries, &mut loaded, cx.fresh, multi, left, &mapped);
    let ok_report = status::source(SOURCE, leg.finish(), None);
    parts
        .into_iter()
        .map(|(mut out, err, refused_url)| {
            finalize_outcome(&mut out, &ok_report, err, refused_url.as_ref());
            out
        })
        .collect()
}

fn absent_all(
    queries: &[DrugGet],
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
    report: &biomcp_types::SourceOutcome,
) -> Vec<Outcome> {
    queries
        .iter()
        .map(|q| {
            let mut out = empty(q);
            out.include_refusals(mapped.refusals);
            out.problems.extend(mapped.problems.iter().cloned());
            out.sources.push(report.clone());
            status::item(&mut out, false, false, false);
            out
        })
        .collect()
}

fn answer_group(
    queries: &[DrugGet],
    loaded: &mut LoadedDocs<'_>,
    fresh: bool,
    multi: bool,
    left: &mut usize,
    mapped: &biomcp_adapters::Mapped<Option<ema::MedicineRecord>>,
) -> Vec<(Outcome, Option<RequestError>, Option<biodata::Text>)> {
    let mut parts = Vec::with_capacity(queries.len());
    for query in queries {
        let budget = if multi && !query.label_find().is_empty() {
            left.saturating_sub(FIND_PART_OVERHEAD)
        } else {
            *left
        };
        let (part, err, refused_url) = answer_one(query, loaded, fresh, budget, mapped);
        *left = left.saturating_sub(used_bytes(&part, query));
        parts.push((part, err, refused_url));
    }
    parts
}

fn finalize_outcome(
    out: &mut Outcome,
    base: &biomcp_types::SourceOutcome,
    error: Option<RequestError>,
    refused_url: Option<&biodata::Text>,
) {
    let mut report = base.clone();
    if let Some(err) = error {
        report.set_status(SourceStatus::Failed(status::reason(err)));
        if let Some(url) = refused_url
            && let Some(notice) = documents::pdf_refusal(url, &err)
        {
            report.notices.push(notice);
        }
    }
    if let Some(existing) = out.sources.iter_mut().find(|s| s.source == SOURCE) {
        let notices = std::mem::take(&mut existing.notices);
        report.notices.extend(notices);
        *existing = report;
    } else {
        out.sources.push(report);
    }
    if let Some(err) = error {
        out.local = status::local(err);
        status::item(out, false, true, false);
    }
    sync_step(out);
}

fn failed_all(
    queries: &[DrugGet],
    report: &biomcp_types::SourceOutcome,
    error: RequestError,
    refused_url: Option<&biodata::Text>,
) -> Vec<Outcome> {
    queries
        .iter()
        .map(|q| {
            let mut out = empty(q);
            finalize_outcome(&mut out, report, Some(error), refused_url);
            out
        })
        .collect()
}

fn used_bytes(part: &Outcome, query: &DrugGet) -> usize {
    if !query.label_find().is_empty() {
        return match &part.body {
            biomcp_types::ReplyData::DrugLabel {
                body: Some(body), ..
            } => serde_json::to_vec(body).map_or(0, |bytes| bytes.len()),
            _ => 0,
        };
    }
    match &part.body {
        biomcp_types::ReplyData::DrugLabel {
            body: Some(body), ..
        } => match &body.label {
            Section::Data { data, .. } => {
                serde_json::to_string(&data.text).map_or(0, |text| text.len().saturating_sub(2))
            }
            _ => 0,
        },
        _ => 0,
    }
}

pub(super) fn empty(query: &DrugGet) -> Outcome {
    crate::drug::empty(DrugLabel::into_reply(query.clone(), None))
}

fn sync_step(out: &mut Outcome) {
    if out.sources.iter().any(crate::next::wants_sync) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[SOURCE],
            Action::Sync {
                bundle: Bundle::EMA,
            },
        ));
    }
}
