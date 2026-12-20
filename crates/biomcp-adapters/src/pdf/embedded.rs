//! Embedded text of PDF bytes already in hand, bounded by pages and expanded size.
use super::page::{Halt, too_large};
use biomcp_types::{PdfMissing, PdfTextState, Reason};
use std::num::NonZeroU32;

/// Pages to extract after the document passes the whole-file safety checks.
#[derive(Clone, Copy)]
pub(crate) enum Pages {
    /// Refuse if the whole document exceeds this page count.
    Whole(usize),
    /// Extract up to the normal page limit, starting at this physical page.
    Window(NonZeroU32),
}

impl Pages {
    pub(super) fn range(self, count: usize) -> Option<std::ops::Range<usize>> {
        match self {
            Self::Whole(limit) => (count <= limit).then_some(0..count),
            Self::Window(first) => {
                let start = (first.get() as usize - 1).min(count);
                Some(start..start.saturating_add(super::MAX_PAGES).min(count))
            }
        }
    }
}

/// The text read from one PDF; `text` is empty unless `state` is text, so gibberish is never
/// returned as text.
#[derive(Debug)]
pub struct Embedded {
    /// Pages in the document, when it opened.
    pub pages: Option<u32>,
    /// Whether text was read, absent, or over a bound.
    pub state: PdfTextState,
    /// The whole embedded text, pages in order.
    pub text: biodata::DocumentText,
    /// UTF-8 byte offset of each physical page, including pages without text.
    pub page_starts: Vec<usize>,
    /// Why a partial read may miss text.
    pub missing: Option<PdfMissing>,
    /// A private-use Symbol character was kept in the text.
    pub private_symbol: bool,
}

/// Read every page's embedded text from `bytes`, refusing more than `max_pages` pages or
/// [`super::MAX_EXPANDED_BYTES`] of expanded content; `expired` stops the work between pages.
pub fn embedded(
    bytes: &[u8],
    max_pages: usize,
    expired: &dyn Fn() -> bool,
) -> Result<Embedded, Reason> {
    extract(bytes, Pages::Whole(max_pages), expired)
}

pub(super) fn extract(
    bytes: &[u8],
    selection: Pages,
    expired: &dyn Fn() -> bool,
) -> Result<Embedded, Reason> {
    let mut result = Embedded {
        pages: None,
        state: PdfTextState::NoText,
        text: String::new().into(),
        page_starts: Vec::new(),
        missing: None,
        private_symbol: false,
    };
    if !bytes.starts_with(b"%PDF-") {
        return Err(Reason::NotPdf);
    }
    check(expired)?;
    let prepared = match super::scan::loadable(bytes, expired) {
        Ok(prepared) => prepared,
        Err(super::scan::Refusal::Expired) => return Err(Reason::DeadlineExceeded),
        Err(refusal) => {
            result.state = match refusal {
                super::scan::Refusal::TooLarge => PdfTextState::TooLarge,
                super::scan::Refusal::Unsupported => PdfTextState::Unsupported,
                _ => PdfTextState::Damaged,
            };
            return Ok(result);
        }
    };
    let bytes = prepared.as_ref();
    let mut options =
        lopdf::LoadOptions::with_max_decompressed_size(super::scan::LOAD_STREAM_BYTES);
    options.strict = true;
    let mut document = match lopdf::Document::load_mem_with_options(bytes, options) {
        Ok(document) => document,
        Err(issue) if too_large(&issue) => return Err(Reason::TooLarge),
        Err(
            lopdf::Error::Unimplemented(_)
            | lopdf::Error::InvalidPassword
            | lopdf::Error::Decryption(_),
        ) => return Ok(unsupported(result)),
        Err(_) => {
            result.state = PdfTextState::Damaged;
            return Ok(result);
        }
    };
    check(expired)?;
    drop(prepared);
    // lopdf returns a locked document when the empty password did not work.
    if document.trailer.has(b"Encrypt") {
        return Ok(unsupported(result));
    }
    super::cmap::bound(&mut document, expired)?;
    check(expired)?;
    read_pages(&document, selection, expired, result)
}

fn unsupported(mut result: Embedded) -> Embedded {
    result.state = PdfTextState::Unsupported;
    result
}

fn check(expired: &dyn Fn() -> bool) -> Result<(), Reason> {
    if expired() {
        Err(Reason::DeadlineExceeded)
    } else {
        Ok(())
    }
}

fn read_pages(
    document: &lopdf::Document,
    selection: Pages,
    expired: &dyn Fn() -> bool,
    mut result: Embedded,
) -> Result<Embedded, Reason> {
    let limit = super::MAX_EXPANDED_BYTES;
    let pages = document.get_pages();
    result.pages = Some(u32::try_from(pages.len()).unwrap_or(u32::MAX));
    let Some(range) = selection.range(pages.len()) else {
        result.state = PdfTextState::TooLarge;
        return Ok(result);
    };
    let (mut text, mut unsound, mut skipped) = (String::new(), Vec::new(), false);
    let mut page_starts = Vec::with_capacity(range.len());
    let mut fonts = super::cmap::Cache::default();
    for page in pages.values().skip(range.start).take(range.len()) {
        check(expired)?;
        let part = match super::page::page(document, *page, limit, &mut fonts, expired) {
            Ok(part) => part,
            Err(Halt::Expired) => return Err(Reason::DeadlineExceeded),
            Err(Halt::Pdf(issue)) if too_large(&issue) => {
                result.state = PdfTextState::TooLarge;
                return Ok(result);
            }
            Err(Halt::Pdf(lopdf::Error::Unimplemented(_))) => return Ok(unsupported(result)),
            Err(Halt::Pdf(_)) => {
                result.state = PdfTextState::Damaged;
                return Ok(result);
            }
        };
        if text.len().saturating_add(part.text.len()) > limit {
            result.state = PdfTextState::TooLarge;
            return Ok(result);
        }
        let at = text.len();
        page_starts.push(at);
        unsound.extend(
            part.unsound
                .iter()
                .map(|(start, end)| (at + start, at + end)),
        );
        text.push_str(&part.text);
        skipped |= part.skipped;
        result.private_symbol |= part.private_symbol;
    }
    check(expired)?;
    Ok(settle(result, text, page_starts, &unsound, skipped))
}

/// The read's state and text once every page is read.
fn settle(
    mut result: Embedded,
    mut text: String,
    mut page_starts: Vec<usize>,
    unsound: &[(usize, usize)],
    skipped: bool,
) -> Embedded {
    let mut cut = false;
    // Only text shown in a composite font without a character map is judged; text read
    // through a map or a declared one-byte encoding is not, since tables, part numbers and
    // other languages are not gibberish. Gibberish is cut out and the rest is partial, unless
    // gibberish was most of the text.
    let shown: Vec<&str> = unsound
        .iter()
        .filter_map(|(start, end)| text.get(*start..*end))
        .collect();
    let judged = shown.join(" ");
    if super::garbled::garbled(&judged) {
        let kept = without(&text, unsound, &mut page_starts);
        if kept.trim().len() < judged.len() {
            result.state = PdfTextState::Garbled;
            return result;
        }
        text = kept;
        cut = true;
    }
    // A skipped part may have held all the text, so it is partial, never no-text.
    if !text.trim().is_empty() || skipped {
        result.missing = match (cut, skipped) {
            (true, true) => Some(PdfMissing::Both),
            (true, false) => Some(PdfMissing::Gibberish),
            (false, true) => Some(PdfMissing::Skipped),
            (false, false) => None,
        };
        result.state = if result.missing.is_some() {
            PdfTextState::Partial
        } else {
            PdfTextState::Text
        };
        result.text = text.into();
        result.page_starts = page_starts;
    }
    result
}

/// `text` without the byte `spans`, which are in order and do not overlap.
fn without(text: &str, spans: &[(usize, usize)], page_starts: &mut [usize]) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut from = 0;
    let mut pages = page_starts.iter_mut().peekable();
    for (start, end) in spans {
        while pages.peek().is_some_and(|page| **page <= *start) {
            if let Some(page) = pages.next() {
                *page = kept.len() + (*page - from);
            }
        }
        kept.push_str(text.get(from..*start).unwrap_or_default());
        kept.push(' ');
        from = *end;
    }
    for page in pages {
        *page = kept.len() + (*page - from);
    }
    kept.push_str(text.get(from..).unwrap_or_default());
    kept
}
