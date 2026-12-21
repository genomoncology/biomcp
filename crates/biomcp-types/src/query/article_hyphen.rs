//! General detection and rewriting for unquoted hyphenated name-plus-number tokens.

/// Whether one bare token has the shape of a hyphenated name-plus-number identifier
/// such as `SERENA-4`, `KEYNOTE-189`, `DESTINY-Breast04` or `TROPION-Breast-01`.
///
/// Excludes dates and numeric ranges (leading digit), hyphenated adjectives (`HER2-negative`,
/// `first-line`, `non-small`), and tokens carrying syntax punctuation (`:`, `[`, `/`, `.`).
pub fn is_hyphenated_name_number(token: &str) -> bool {
    if token.starts_with('-') || token.ends_with('-') || token.contains("--") {
        return false;
    }
    if !token
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return false;
    }
    let Some((prefix, suffix)) = token.rsplit_once('-') else {
        return false;
    };
    prefix
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic())
        && suffix.bytes().any(|b| b.is_ascii_digit())
}

/// Remove the hyphen immediately before the numbered segment (`SERENA-4` -> `SERENA4`,
/// `TROPION-Breast-01` -> `TROPION-Breast01`).
pub fn dehyphenated_name_number(token: &str) -> Option<String> {
    if !is_hyphenated_name_number(token) {
        return None;
    }
    let (prefix, suffix) = token.rsplit_once('-')?;
    Some(format!("{prefix}{suffix}"))
}

/// Quote unquoted hyphenated name-plus-number tokens for Europe PMC so Lucene keeps them
/// as an exact phrase instead of splitting on the hyphen, while parenthesizing top-level
/// phrases so Europe PMC keeps its relevance ranking.
///
/// Quoted text and fielded expressions remain untouched.
pub fn europepmc_hyphen_phrase(words: &str) -> Option<(String, Vec<String>)> {
    rewrite_unquoted(words, |token, depth| {
        if !is_hyphenated_name_number(token) {
            return None;
        }
        if depth > 0 {
            Some(format!("\"{token}\""))
        } else {
            Some(format!("(\"{token}\")"))
        }
    })
}

/// Rewrite unquoted hyphenated name-plus-number tokens into PubMed title/abstract OR groups
/// checking both the hyphenated form and the de-hyphenated form (`("SERENA-4"[Title/Abstract]
/// OR "SERENA4"[Title/Abstract])`).
///
/// Quoted text and already-fielded PubMed terms remain untouched.
pub fn pubmed_hyphen_fallback(words: &str) -> Option<(String, Vec<(String, String)>)> {
    let mut pairs = Vec::new();
    let (rewritten, _) = rewrite_unquoted(words, |token, _| {
        let joined = dehyphenated_name_number(token)?;
        if !pairs.iter().any(|(orig, _)| orig == token) {
            pairs.push((token.to_owned(), joined.clone()));
        }
        Some(format!(
            "(\"{token}\"[Title/Abstract] OR \"{joined}\"[Title/Abstract])"
        ))
    })?;
    Some((rewritten, pairs))
}

/// Remove unquoted hyphenated name-plus-number tokens from plain whitespace-separated text.
///
/// Returns `None` when the text holds quotes, parentheses, field tags, or Boolean operators
/// (so syntax is never broken), or when no hyphenated name-plus-number token is present.
pub(super) fn strip_hyphenated_name_numbers(input: &str) -> Option<String> {
    if input
        .chars()
        .any(|c| matches!(c, '"' | '(' | ')' | '[' | ']' | ':'))
    {
        return None;
    }
    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.iter().any(|t| matches!(*t, "AND" | "OR" | "NOT")) {
        return None;
    }
    let mut removed = false;
    let kept: Vec<&str> = tokens
        .into_iter()
        .filter(|token| {
            if is_hyphenated_name_number(token) {
                removed = true;
                false
            } else {
                true
            }
        })
        .collect();
    removed.then(|| kept.join(" "))
}

fn rewrite_unquoted(
    input: &str,
    mut transform: impl FnMut(&str, usize) -> Option<String>,
) -> Option<(String, Vec<String>)> {
    let mut out = String::with_capacity(input.len() + 32);
    let mut matched = Vec::new();
    let mut rest = input;
    let mut depth = 0usize;
    while let Some(ch) = rest.chars().next() {
        if ch.is_whitespace() {
            out.push(ch);
            rest = rest.get(ch.len_utf8()..).unwrap_or("");
        } else if ch == '(' {
            depth += 1;
            out.push(ch);
            rest = rest.get(1..).unwrap_or("");
        } else if ch == ')' {
            depth = depth.saturating_sub(1);
            out.push(ch);
            rest = rest.get(1..).unwrap_or("");
        } else if ch == '"' {
            let span = quoted_span(rest);
            out.push_str(span);
            rest = rest.get(span.len()..).unwrap_or("");
        } else {
            let word = next_word(rest);
            let after = rest.get(word.len()..).unwrap_or("");
            if after.starts_with('[') {
                let tag = bracket_span(after);
                out.push_str(word);
                out.push_str(tag);
                rest = after.get(tag.len()..).unwrap_or("");
            } else if word.contains(':') {
                out.push_str(word);
                rest = after;
            } else if let Some(replaced) = transform(word, depth) {
                if !matched.iter().any(|existing| existing == word) {
                    matched.push(word.to_owned());
                }
                out.push_str(&replaced);
                rest = after;
            } else {
                out.push_str(word);
                rest = after;
            }
        }
    }
    (!matched.is_empty()).then_some((out, matched))
}

fn quoted_span(rest: &str) -> &str {
    match rest.get(1..).and_then(|tail| tail.find('"')) {
        Some(end) => rest.get(..end + 2).unwrap_or(rest),
        None => rest,
    }
}

fn bracket_span(rest: &str) -> &str {
    match rest.find(']') {
        Some(end) => rest.get(..end + 1).unwrap_or(rest),
        None => rest,
    }
}

fn next_word(rest: &str) -> &str {
    let end = rest
        .char_indices()
        .find(|(_, c)| c.is_whitespace() || matches!(c, '(' | ')' | '"' | '['))
        .map_or(rest.len(), |(idx, _)| idx);
    rest.get(..end).unwrap_or(rest)
}
