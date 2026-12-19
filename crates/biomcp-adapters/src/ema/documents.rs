//! On-demand discovery and reading of EMA English product information and opinion summaries.
//!
//! Checked 2026-12-19:
//! - `https://www.ema.europa.eu/robots.txt` disallows only Drupal admin/core/profiles/user/search/
//!   media/oembed/README paths and allows `/en/medicines/`, `/en/documents/`, and
//!   `/*/documents/report/*.json$` with no `Crawl-delay`.
//! - `https://www.ema.europa.eu/en/about-us/about-website/legal-notice` permits commercial and
//!   non-commercial reproduction and distribution in whole or in part with EMA acknowledged as
//!   source, excluding content under third-party copyright.
//! - `https://www.ema.europa.eu/en/about-us/about-website/download-website-data-json-data-format`
//!   explicitly permits automated systems programmatically fetching documents or metadata.
mod dates;
#[cfg(test)]
#[path = "documents_tests.rs"]
mod documents_tests;
mod links;

use biodata::{Attribution, DrugId, DrugLabelReference, PublisherDate, Text};
use biomcp_fetch::{DocumentMedia, Freshness, Input, Leg, Read, RequestError, bad_reply};
use biomcp_types::{PdfText, Source, SourceNotice};
pub use links::parse_medicine_page;

/// Bounded HTML page size for one EMA medicine page (live EPAR pages reach ~300 KiB).
const MAX_PAGE_BYTES: u64 = 4 * 1024 * 1024;

/// Which EMA document a link on a medicine page represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    /// Annex I–III Product Information (containing the Summary of Product Characteristics).
    ProductInformation,
    /// Initial CHMP Summary of Opinion.
    SummaryOfOpinion,
    /// EMA refusal summary (Questions and answers on the refusal of marketing authorisation).
    RefusalSummary,
}

impl DocumentKind {
    /// Canonical section selector name for opinion/refusal documents.
    pub const fn selector_name(self) -> &'static str {
        match self {
            Self::ProductInformation => "product_information",
            Self::SummaryOfOpinion => "summary_of_opinion",
            Self::RefusalSummary => "refusal_summary",
        }
    }

    /// Checked selector text for opinion/refusal documents.
    pub fn selector_text(self) -> Text {
        match self {
            Self::ProductInformation => biodata::text!("product_information"),
            Self::SummaryOfOpinion => biodata::text!("summary_of_opinion"),
            Self::RefusalSummary => biodata::text!("refusal_summary"),
        }
    }

    /// Plain-English description of this document kind.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ProductInformation => "European product information",
            Self::SummaryOfOpinion => "summary of opinion",
            Self::RefusalSummary => "refusal summary",
        }
    }
}

/// One English PDF document discovered on an EMA medicine page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentLink {
    /// Document kind as classified from EMA's markup and medicine status.
    pub kind: DocumentKind,
    /// Published English PDF URL on `www.ema.europa.eu`.
    pub url: Text,
    /// Source attribution holding EMA's reference number (`version`) and `first_published` (`published`).
    pub attribution: Attribution,
    /// Last updated date stated beside the English PDF link.
    pub last_updated: Option<PublisherDate>,
}

impl DocumentLink {
    /// EMA document reference number (such as `EMA/336104/2020`), when present.
    pub fn reference(&self) -> Option<&Text> {
        self.attribution.version.as_ref()
    }

    /// First published date stated beside the English PDF link.
    pub fn first_published(&self) -> Option<&PublisherDate> {
        self.attribution.published.as_ref()
    }

    /// Most recent date stated on the medicine page for this document.
    pub fn stated_date(&self) -> Option<&PublisherDate> {
        self.last_updated.as_ref().or(self.first_published())
    }
}

/// English documents discovered on an EMA medicine page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MedicineDocuments {
    /// Current English EPAR Product Information PDF, when published.
    pub product_information: Option<DocumentLink>,
    /// Initial CHMP summary of opinion or refusal summary PDF, when published.
    pub opinion_summary: Option<DocumentLink>,
}

/// Fetch one EMA medicine page HTML from its published `medicine_url`.
pub fn fetch_medicine_page(
    leg: &Leg<'_>,
    medicine_url: &str,
) -> Result<(String, Option<i64>), RequestError> {
    if !links::on_site(medicine_url) {
        return Err(bad_reply(Source::Ema, None));
    }
    let endpoint = super::SPEC
        .download(medicine_url)?
        .bytes(MAX_PAGE_BYTES)
        .fresh(Freshness::Days(1));
    let read = Read::bytes().document_media(DocumentMedia::Html);
    let received = leg.call(&endpoint, Input::Params(&[]), read)?;
    let html = String::from_utf8(received.value.0).map_err(|_| bad_reply(Source::Ema, None))?;
    Ok((html, received.meta.fetched))
}

/// Download and read one EMA PDF with the bounded label-PDF page and size limits.
pub fn read_pdf(
    leg: &Leg<'_>,
    url: &Text,
) -> Result<(PdfText, biodata::DocumentText), RequestError> {
    crate::pdf::label(leg, &super::SPEC, url)
}

/// Disclose an EMA HTTP 4xx document refusal with its published URL and status.
pub fn pdf_refusal(url: &Text, error: &RequestError) -> Option<SourceNotice> {
    let (status, meaning) = crate::pdf::refused(error)?;
    Some(SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "EMA refused the download of {} with HTTP {status}{meaning} when BioMCP asked \
             for the PDF. Open the URL to check whether the document is still published.",
            url.as_str()
        )
        .into(),
        retry_after_seconds: None,
    })
}

/// Build the `DrugLabelReference` citing one EMA document's link, revision/reference and date.
pub fn reference(
    id: &DrugId,
    bundle_revision: Option<&Text>,
    doc: &DocumentLink,
) -> Result<DrugLabelReference, RequestError> {
    let bad = || bad_reply(Source::Ema, Some(200));
    let record_text = Text::new(&id.to_string()).map_err(|_| bad())?;
    let version = match doc.kind {
        DocumentKind::ProductInformation => bundle_revision.or(doc.reference()).cloned(),
        DocumentKind::SummaryOfOpinion | DocumentKind::RefusalSummary => doc
            .reference()
            .cloned()
            .or_else(|| bundle_revision.cloned()),
    };
    let mut attribution = Attribution::new(Source::Ema.text());
    attribution.record = Some(record_text);
    attribution.version.clone_from(&version);
    attribution.published = doc.first_published().cloned();
    attribution.url = Some(doc.url.clone());

    let mut label = DrugLabelReference::new(id.clone(), attribution);
    label.version = version;
    label.revised = doc.stated_date().cloned();
    label.url = Some(doc.url.clone());
    Ok(label)
}
