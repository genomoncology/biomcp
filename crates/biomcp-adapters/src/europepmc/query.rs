//! Europe PMC field syntax stays beside its sending adapter.
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{ArticleSearch, ArticleType};
/// Search typed selectors and retain the exact provider term and any query-form guidance.
///
/// Europe PMC's Lucene parser splits unquoted hyphenated name-plus-number tokens on the
/// hyphen (`SERENA-4` becomes `SERENA AND 4`). Rewriting those unquoted tokens as
/// parenthesized phrases (`("SERENA-4")`) keeps exact phrase matching and relevance order,
/// while leaving user-quoted text untouched.
pub fn search_query(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<ArticleSearch>,
) -> (
    Result<super::Search, RequestError>,
    String,
    Vec<biomcp_types::SourceNotice>,
) {
    let raw_words = query.words();
    let (words, quoted) = match biomcp_types::europepmc_hyphen_phrase(&raw_words) {
        Some((rewritten, tokens)) => (rewritten, tokens),
        None => (raw_words, Vec::new()),
    };
    let term = term(query, words);
    let result = super::search(leg, &term, query.sort());
    let mut notices = Vec::new();
    if !quoted.is_empty() && result.is_ok() {
        let forms = quoted
            .iter()
            .map(|token| format!("\"{token}\" as (\"{token}\")"))
            .collect::<Vec<_>>()
            .join(", ");
        notices.push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: format!(
                "Europe PMC splits unquoted hyphenated names, so BioMCP searched {forms}."
            )
            .into(),
            retry_after_seconds: None,
        });
    }
    (result, term, notices)
}
fn term(query: &ArticleSearch, words: String) -> String {
    let mut parts = Vec::new();
    if let Some(gene) = query.gene() {
        parts.push(gene.to_string());
    }
    if !words.is_empty() {
        parts.push(words);
    }
    if let Some(author) = query.author() {
        parts.push(format!("AUTH:{}", field(author.as_str())));
    }
    if let Some(journal) = query.journal() {
        parts.push(format!("JOURNAL:{}", field(journal.as_str())));
    }
    if let Some(affiliation) = query.affiliation() {
        parts.push(format!("AFF:{}", field(affiliation.as_str())));
    }
    let (since, until) = query.dates();
    if since.is_some() || until.is_some() {
        parts.push(format!(
            "FIRST_PDATE:[{} TO {}]",
            since.map_or_else(|| "1800".into(), |v| v.to_string()),
            until.map_or_else(|| "3000".into(), |v| v.to_string())
        ));
    }
    if let Some(kind) = query.kind() {
        let name = match kind {
            ArticleType::Trial => "clinical trial",
            ArticleType::Randomized => "randomized controlled trial",
            ArticleType::Review => "review",
            ArticleType::SystematicReview => "systematic review",
            ArticleType::MetaAnalysis => "meta-analysis",
            ArticleType::Guideline => "guideline",
            ArticleType::CaseReport => "case reports",
        };
        parts.push(format!("PUB_TYPE:\"{name}\""));
    }
    let mut term = parts.join(" AND ");
    if query.open_access() {
        term.push_str(" AND OPEN_ACCESS:y");
    }
    if query.no_preprints() {
        term.push_str(" NOT SRC:PPR");
    }
    if query.exclude_retracted() {
        term.push_str(" NOT PUB_TYPE:\"retracted publication\"");
    }
    term
}

// Structured selectors are literal field values, not additional query syntax.
pub(super) fn field(value: &str) -> String {
    if value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
    {
        value.to_owned()
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}
