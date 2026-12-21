//! Parse published English Product Information and opinion/refusal PDF links from EMA HTML.
use super::dates::extract_date;
use super::{DocumentKind, DocumentLink, MedicineDocuments};
use crate::fda_dsc::html::{attribute, visible};
use biodata::{Attribution, DrugId, PublisherDate, Text};
use biomcp_types::Source;

/// EMA's public website origin; document links outside this origin are ignored.
pub(super) const SITE: &str = "https://www.ema.europa.eu";

/// Whether a link is on EMA's own host, not one whose name merely begins with it.
pub(super) fn on_site(url: &str) -> bool {
    url.strip_prefix(SITE)
        .is_some_and(|path| path.starts_with('/'))
}

/// Resolve a relative or EMA-origin PDF href to a checked `Text` URL.
/// Returns `None` for off-host links and `Some(Err(_))` when an EMA link cannot form `Text`.
pub(super) fn resolve_ema_pdf_url(href: &str) -> Option<Result<Text, biodata::Error>> {
    let trimmed = href.trim();
    let full = if let Some(rest) = trimmed.strip_prefix('/') {
        format!("{SITE}/{rest}")
    } else if on_site(trimmed) {
        trimmed.to_owned()
    } else {
        return None;
    };
    Some(Text::new(&full))
}

/// Parse published English Product Information and initial opinion/refusal links from EMA HTML.
pub fn parse_medicine_page(
    record: Option<&DrugId>,
    html: &str,
    medicine_status: Option<&str>,
    opinion_status: Option<&str>,
) -> crate::Mapped<MedicineDocuments> {
    let mut problems = super::super::fields(record);
    let mut found = MedicineDocuments::default();
    for fragment in html.split("data-ema-document-type=\"").skip(1) {
        let Some((dtype, rest)) = fragment.split_once('"') else {
            continue;
        };
        if !matches!(dtype, "product-information" | "smop-initial") {
            continue;
        }
        let block = card_slice(rest);
        let title = extract_title(block);
        let reference = extract_reference(block);
        let Some((url, first_published, last_updated)) = extract_english_pdf(block, &mut problems)
        else {
            continue;
        };
        let kind = match dtype {
            "product-information" => DocumentKind::ProductInformation,
            _ => classify_opinion(medicine_status, opinion_status, title.as_deref()),
        };
        let mut attribution = Attribution::new(Source::Ema.text());
        attribution.version = problems.text("reference_number", reference.as_deref());
        attribution.published = first_published;
        attribution.url = Some(url.clone());
        let link = DocumentLink {
            kind,
            url,
            attribution,
            last_updated,
        };
        match kind {
            DocumentKind::ProductInformation if found.product_information.is_none() => {
                found.product_information = Some(link);
            }
            DocumentKind::SummaryOfOpinion | DocumentKind::RefusalSummary
                if found.opinion_summary.is_none() =>
            {
                found.opinion_summary = Some(link);
            }
            _ => {}
        }
    }
    crate::Mapped {
        value: found,
        problems: problems.list,
        refusals: crate::Refusal::None,
    }
}

fn card_slice(rest: &str) -> &str {
    let next_wrapper = rest.find("ema-file-wrapper");
    let next_type = rest.find("data-ema-document-type=\"");
    let end = match (next_wrapper, next_type) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => rest.len(),
    };
    rest.get(..end).unwrap_or(rest)
}

fn classify_opinion(
    medicine_status: Option<&str>,
    opinion_status: Option<&str>,
    title: Option<&str>,
) -> DocumentKind {
    let refused_status = medicine_status.is_some_and(|s| s.eq_ignore_ascii_case("Refused"));
    let negative_opinion = opinion_status.is_some_and(|s| s.eq_ignore_ascii_case("Negative"));
    let refusal_title = title.is_some_and(|t| t.to_ascii_lowercase().contains("refusal"));
    if refused_status || negative_opinion || refusal_title {
        DocumentKind::RefusalSummary
    } else {
        DocumentKind::SummaryOfOpinion
    }
}

fn extract_title(block: &str) -> Option<String> {
    for part in block.split("<h5").skip(1) {
        let Some((tag, content)) = part.split_once('>') else {
            continue;
        };
        if !tag.contains("file-title") {
            continue;
        }
        let Some((inner, _)) = content.split_once("</h5>") else {
            continue;
        };
        let text = visible(inner);
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

fn extract_reference(block: &str) -> Option<String> {
    let (_, after) = block.split_once("reference-number")?;
    let (_, val_after) = after.split_once("class=\"value\"")?;
    let (_, content) = val_after.split_once('>')?;
    let (inner, _) = content.split_once("</span>")?;
    let text = visible(inner);
    (!text.is_empty()).then_some(text)
}

fn extract_english_pdf(
    block: &str,
    problems: &mut crate::mapped::Problems,
) -> Option<(Text, Option<PublisherDate>, Option<PublisherDate>)> {
    for item in block.split("file-language-item").skip(1) {
        let end = item.find("file-translations").unwrap_or(item.len());
        let item = item.get(..end).unwrap_or(item);
        let is_english_lang = item.contains("lang=\"en\"");
        let Some(href) = first_pdf_href(item) else {
            continue;
        };
        let is_english_url = href.contains("/en/documents/") || href.ends_with("_en.pdf");
        if !is_english_lang && !is_english_url {
            continue;
        }
        let Some(resolved) = resolve_ema_pdf_url(href) else {
            continue;
        };
        let Some(full_url) = problems.optional("document_url", Some(resolved)) else {
            continue;
        };
        let first_published = extract_date(item, "first-published");
        let last_updated = extract_date(item, "last-updated");
        return Some((full_url, first_published, last_updated));
    }
    None
}

fn first_pdf_href(fragment: &str) -> Option<&str> {
    for anchor in fragment.split("<a ").skip(1) {
        let Some((tag, _)) = anchor.split_once('>') else {
            continue;
        };
        let href = attribute(tag, "href").or_else(|| {
            tag.strip_prefix("href=\"")?
                .split_once('"')
                .map(|(value, _)| value)
        });
        if let Some(href) = href
            && href.to_ascii_lowercase().ends_with(".pdf")
        {
            return Some(href);
        }
    }
    None
}
