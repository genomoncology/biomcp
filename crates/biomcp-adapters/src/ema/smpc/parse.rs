//! Parse Annex I SmPC headings and sections from extracted EMA Product Information PDF text.
use super::qrd::QRD_SECTIONS;
use super::sections::{ParsedProductInfo, ParsedSection};
use std::ops::Range;

/// Parse Annex I SmPC sections from extracted Product Information PDF text.
pub fn parse_smpc(raw: &str) -> ParsedProductInfo {
    let cleaned = raw.replace("\r\n", "\n");
    let annex = annex_one(&cleaned);
    let tokens = tokenize(annex);
    let hits = find_headings(annex, &tokens);
    if hits.is_empty() {
        return ParsedProductInfo::default();
    }
    let smpcs = split_smpcs(&hits, annex.len());
    let multi = smpcs.len() > 1;
    let mut by_qrd: Vec<Vec<String>> = vec![Vec::new(); QRD_SECTIONS.len()];
    for smpc in smpcs {
        let product = smpc_product_name(annex, &smpc);
        for (idx, hit) in smpc.hits.iter().enumerate() {
            let end = section_end(&smpc, idx);
            let body = annex.get(hit.body_start..end).unwrap_or_default().trim();
            if body.is_empty() {
                continue;
            }
            let part = if multi && hit.qrd_idx != 0 && !product.is_empty() {
                format!("{product}\n\n{body}")
            } else {
                body.to_owned()
            };
            if let Some(slot) = by_qrd.get_mut(hit.qrd_idx) {
                slot.push(part);
            }
        }
    }
    let sections = QRD_SECTIONS
        .iter()
        .enumerate()
        .filter_map(|(idx, qrd)| {
            let parts = by_qrd.get_mut(idx).map(std::mem::take)?;
            (!parts.is_empty()).then(|| ParsedSection {
                number: qrd.number,
                heading: qrd.heading(),
                parts,
                parent: qrd.parent,
            })
        })
        .collect();
    ParsedProductInfo { sections }
}

struct HeadingHit {
    qrd_idx: usize,
    start: usize,
    body_start: usize,
}

struct SmpcRange {
    hits: Vec<HeadingHit>,
    end: usize,
}

fn annex_one(text: &str) -> &str {
    let tokens = tokenize(text);
    let start_tok = find_phrase(
        &tokens,
        text,
        0,
        &["SUMMARY", "OF", "PRODUCT", "CHARACTERISTICS"],
    )
    .or_else(|| find_phrase(&tokens, text, 0, &["ANNEX", "I"]))
    .unwrap_or(0);
    let start_byte = tokens.get(start_tok).map_or(0, |r| r.start);
    let end_tok = annex_title(&tokens, text, start_tok + 1);
    let end_byte = end_tok
        .and_then(|idx| tokens.get(idx))
        .map_or(text.len(), |r| r.start);
    text.get(start_byte..end_byte).unwrap_or(text)
}

/// The next `ANNEX II` or `ANNEX III` title. EMA prints titles in capitals, so a sentence's
/// "see Annex II" does not end Annex I.
fn annex_title(tokens: &[Range<usize>], text: &str, from: usize) -> Option<usize> {
    let word = |idx: usize| tokens.get(idx).and_then(|r| text.get(r.clone()));
    (from..tokens.len())
        .find(|&idx| word(idx) == Some("ANNEX") && matches!(word(idx + 1), Some("II" | "III")))
}

/// Whether the number at `idx` is cited in a sentence ("see section 5.1"), not a heading.
fn cited(tokens: &[Range<usize>], text: &str, idx: usize) -> bool {
    idx.checked_sub(1)
        .and_then(|before| tokens.get(before))
        .and_then(|r| text.get(r.clone()))
        .is_some_and(|word| {
            let word = word.trim_start_matches('(');
            ["section", "sections", "see", "and", "or"]
                .iter()
                .any(|cue| word.eq_ignore_ascii_case(cue))
        })
}

fn tokenize(text: &str) -> Vec<Range<usize>> {
    let mut tokens = Vec::new();
    let mut start = None;
    for (idx, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if let Some(begin) = start.take() {
                tokens.push(begin..idx);
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(begin) = start {
        tokens.push(begin..text.len());
    }
    tokens
}

fn find_phrase(tokens: &[Range<usize>], text: &str, from: usize, words: &[&str]) -> Option<usize> {
    if words.is_empty() || tokens.len() < words.len() {
        return None;
    }
    let last = tokens.len().saturating_sub(words.len());
    for idx in from..=last {
        let matched = words.iter().enumerate().all(|(offset, expected)| {
            tokens
                .get(idx + offset)
                .and_then(|r| text.get(r.clone()))
                .is_some_and(|tok| tok.eq_ignore_ascii_case(expected))
        });
        if matched {
            return Some(idx);
        }
    }
    None
}

fn find_headings(text: &str, tokens: &[Range<usize>]) -> Vec<HeadingHit> {
    let mut hits = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let Some(tok_range) = tokens.get(i) else {
            break;
        };
        let tok = text.get(tok_range.clone()).unwrap_or_default();
        let num = tok.trim_end_matches('.');
        if !cited(tokens, text, i)
            && let Some((qrd_idx, consumed)) = match_qrd_heading(num, tokens, text, i + 1)
        {
            let body_start = tokens.get(i + consumed).map_or(text.len(), |r| r.end);
            hits.push(HeadingHit {
                qrd_idx,
                start: tok_range.start,
                body_start,
            });
            i += 1 + consumed;
        } else {
            i += 1;
        }
    }
    hits
}

fn match_qrd_heading(
    num: &str,
    tokens: &[Range<usize>],
    text: &str,
    title_start: usize,
) -> Option<(usize, usize)> {
    for (qrd_idx, qrd) in QRD_SECTIONS.iter().enumerate() {
        if qrd.number != num {
            continue;
        }
        for alias in qrd.aliases {
            if let Some(consumed) = match_alias(alias, tokens, text, title_start) {
                return Some((qrd_idx, consumed));
            }
        }
    }
    None
}

fn match_alias(alias: &str, tokens: &[Range<usize>], text: &str, start: usize) -> Option<usize> {
    let expected: Vec<&str> = alias.split_whitespace().collect();
    if expected.is_empty() || start + expected.len() > tokens.len() {
        return None;
    }
    for (offset, word) in expected.iter().enumerate() {
        let actual = tokens
            .get(start + offset)
            .and_then(|r| text.get(r.clone()))?;
        if !actual.eq_ignore_ascii_case(word) {
            return None;
        }
    }
    Some(expected.len())
}

fn split_smpcs(hits: &[HeadingHit], text_len: usize) -> Vec<SmpcRange> {
    let mut groups: Vec<Vec<&HeadingHit>> = Vec::new();
    for hit in hits {
        if hit.qrd_idx == 0 || groups.is_empty() {
            groups.push(vec![hit]);
        } else if let Some(last) = groups.last_mut()
            && last.last().is_none_or(|prev| hit.qrd_idx > prev.qrd_idx)
        {
            last.push(hit);
        }
    }
    let starts: Vec<usize> = groups
        .iter()
        .filter_map(|g| g.first().map(|h| h.start))
        .collect();
    groups
        .into_iter()
        .enumerate()
        .map(|(idx, group)| {
            let end = starts.get(idx + 1).copied().unwrap_or(text_len);
            let owned = group
                .into_iter()
                .map(|h| HeadingHit {
                    qrd_idx: h.qrd_idx,
                    start: h.start,
                    body_start: h.body_start,
                })
                .collect();
            SmpcRange { hits: owned, end }
        })
        .collect()
}

fn section_end(smpc: &SmpcRange, idx: usize) -> usize {
    let Some(current) = smpc.hits.get(idx) else {
        return smpc.end;
    };
    let is_parent = QRD_SECTIONS.get(current.qrd_idx).is_some_and(|q| q.parent);
    if is_parent {
        smpc.hits
            .iter()
            .skip(idx + 1)
            .find(|next| {
                QRD_SECTIONS
                    .get(next.qrd_idx)
                    .is_some_and(|q| !q.number.contains('.'))
            })
            .map_or(smpc.end, |next| next.start)
    } else {
        smpc.hits.get(idx + 1).map_or(smpc.end, |next| next.start)
    }
}

fn smpc_product_name(annex: &str, smpc: &SmpcRange) -> String {
    let Some((idx, hit)) = smpc.hits.iter().enumerate().find(|(_, h)| h.qrd_idx == 0) else {
        return String::new();
    };
    let end = section_end(smpc, idx);
    annex
        .get(hit.body_start..end)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(200)
        .collect()
}
