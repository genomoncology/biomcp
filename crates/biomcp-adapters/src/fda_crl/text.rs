//! Opening-window matching and address/name redaction for openFDA Complete Response Letters.
#[cfg(feature = "fetch")]
use biodata::DocumentText;
#[cfg(feature = "fetch")]
use biomcp_types::{DrugCrlHeader, DrugCrlMatch};

/// Characters after the salutation (whitespace collapsed) that hold the subject drug.
const OPENING_CHARS: usize = 800;

/// Maximum length of a usable salutation line so scanned body paragraphs are never consumed.
const MAX_SALUTATION_CHARS: usize = 120;

/// Replacement for any later exact repetition of `company_rep` in served letter text.
const REDACTED_NAME: &str = "[name left out]";

/// Minimum alphabetic characters required before treating `company_rep` as a person's name
/// rather than an OCR artifact (`"a"`) or FOIA redaction marker (`"(b) (4)"`, `"(1b) (6)"`).
const MIN_REP_ALPHA_CHARS: usize = 4;

/// Served letter text after omitting the address block and any repeated representative name.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Served {
    /// Served letter text; fragment offsets and totals count this text.
    pub text: String,
    /// Whether the address block / salutation was left out.
    pub address_omitted: bool,
}

/// Byte slice covering at most `max_chars` Unicode scalar values from the start of `text`.
fn prefix_chars(text: &str, max_chars: usize) -> &str {
    match text.char_indices().nth(max_chars) {
        Some((end, _)) => text.get(..end).unwrap_or(text),
        None => text,
    }
}

/// Byte offset immediately after a usable `Dear ...:` (or `Dear ...,`) salutation line within the
/// first 800 characters of `text`, or `None` when none is present.
fn salutation_end(text: &str) -> Option<usize> {
    let head = prefix_chars(text, OPENING_CHARS);
    let mut offset = 0usize;
    for raw_line in head.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_end = offset + raw_line.len();
        let after = if text.as_bytes().get(line_end) == Some(&b'\n') {
            line_end + 1
        } else {
            line_end
        };
        if is_salutation_line(line) {
            return Some(after);
        }
        offset = after;
    }
    None
}

fn is_salutation_line(line: &str) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    if trimmed.chars().count() > MAX_SALUTATION_CHARS {
        return false;
    }
    let Some(head) = trimmed.get(..4) else {
        return false;
    };
    if !head.eq_ignore_ascii_case("dear") {
        return false;
    }
    let Some(rest) = trimmed.get(4..) else {
        return false;
    };
    let Some(first) = rest.chars().next() else {
        return false;
    };
    if !matches!(first, ' ' | '\t' | ':') {
        return false;
    }
    let Some((idx, _)) = rest.char_indices().rfind(|(_, ch)| matches!(ch, ':' | ',')) else {
        return false;
    };
    let Some(before) = rest.get(..idx) else {
        return false;
    };
    let Some(after_punct) = rest.get(idx + 1..).map(str::trim_end) else {
        return false;
    };
    before.chars().any(char::is_alphanumeric) && after_punct.chars().count() <= 3
}

fn cut_attention_to_please_refer(raw: &str) -> Option<String> {
    let head = prefix_chars(raw, OPENING_CHARS);
    let attn = head.find("Attention:")?;
    let rel_refer = raw.get(attn..)?.find("Please refer")?;
    let refer = attn + rel_refer;
    let before = raw.get(..attn)?.trim_end();
    let after = raw.get(refer..)?;
    if before.is_empty() {
        Some(after.to_owned())
    } else {
        Some(format!("{before}\n\n{after}"))
    }
}

fn usable_company_rep(company_rep: Option<&str>) -> Option<&str> {
    let trimmed = company_rep?.trim();
    if trimmed.chars().filter(|ch| ch.is_alphabetic()).count() >= MIN_REP_ALPHA_CHARS {
        Some(trimmed)
    } else {
        None
    }
}

/// Serve letter text starting after a usable salutation line in the first 800 characters; when no
/// usable salutation is present, cut from `Attention:` to `Please refer` when both are there,
/// otherwise serve the text whole. Replace any later exact `company_rep` string with
/// `[name left out]`.
pub(super) fn serve(raw: &str, company_rep: Option<&str>) -> Served {
    let (mut text, address_omitted) = if let Some(end) = salutation_end(raw) {
        (
            raw.get(end..).unwrap_or_default().trim_start().to_owned(),
            true,
        )
    } else if let Some(cut) = cut_attention_to_please_refer(raw) {
        (cut, true)
    } else {
        (raw.to_owned(), false)
    };
    if let Some(rep) = usable_company_rep(company_rep) {
        text = text.replace(rep, REDACTED_NAME);
    }
    Served {
        text,
        address_omitted,
    }
}

#[cfg(feature = "fetch")]
fn collapse_whitespace(text: &str, max_chars: Option<usize>) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    for word in text.split_whitespace() {
        if !out.is_empty() {
            if max_chars.is_some_and(|limit| count >= limit) {
                break;
            }
            out.push(' ');
            count += 1;
        }
        for ch in word.chars() {
            if max_chars.is_some_and(|limit| count >= limit) {
                return out;
            }
            out.push(ch);
            count += 1;
        }
    }
    out
}

/// First 800 whitespace-collapsed characters after a usable salutation line in the first 800
/// characters, or from the start of the text when no salutation is present.
#[cfg(feature = "fetch")]
pub fn opening(text: &str) -> String {
    let start = salutation_end(text).unwrap_or(0);
    let rest = text.get(start..).unwrap_or(text);
    collapse_whitespace(rest, Some(OPENING_CHARS))
}

/// Case-insensitive whole-word match with runs of whitespace collapsed in both inputs.
#[cfg(feature = "fetch")]
fn contains_whole_word(haystack: &str, needle: &str) -> bool {
    let folded_needle = collapse_whitespace(needle, None).to_lowercase();
    if folded_needle.is_empty() {
        return false;
    }
    let folded_haystack = collapse_whitespace(haystack, None).to_lowercase();
    let mut start = 0usize;
    while let Some(rel) = folded_haystack
        .get(start..)
        .and_then(|slice| slice.find(&folded_needle))
    {
        let idx = start + rel;
        let end = idx + folded_needle.len();
        let before_ok = folded_haystack
            .get(..idx)
            .and_then(|prefix| prefix.chars().next_back())
            .is_none_or(|ch| !ch.is_alphanumeric());
        let after_ok = folded_haystack
            .get(end..)
            .and_then(|suffix| suffix.chars().next())
            .is_none_or(|ch| !ch.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        let step = folded_haystack
            .get(idx..)
            .and_then(|slice| slice.chars().next())
            .map_or(1, char::len_utf8);
        start = idx + step;
    }
    false
}

/// Whether the letter's opening names any of `names` as whole words (case-insensitive).
#[cfg(feature = "fetch")]
pub fn opening_matches(text: Option<&DocumentText>, names: &[&str]) -> bool {
    let Some(text) = text else {
        return false;
    };
    let window = opening(text.as_str());
    names.iter().any(|name| contains_whole_word(&window, name))
}

/// Classify where a searched name (or any of its widened names) matched a letter row.
#[cfg(feature = "fetch")]
pub fn classify_match(
    header: &DrugCrlHeader,
    text: Option<&DocumentText>,
    names: &[&str],
) -> Option<DrugCrlMatch> {
    if names.is_empty() {
        return None;
    }
    if opening_matches(text, names) {
        return Some(DrugCrlMatch::Opening);
    }
    if header.company_name.as_ref().is_some_and(|company| {
        names
            .iter()
            .any(|name| contains_whole_word(company.as_str(), name))
    }) {
        return Some(DrugCrlMatch::Company);
    }
    if text.is_some() {
        return Some(DrugCrlMatch::LaterText);
    }
    if header.company_name.is_some() {
        return Some(DrugCrlMatch::Company);
    }
    None
}
