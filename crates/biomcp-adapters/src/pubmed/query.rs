//! PubMed wire terms preserve structured selectors and resolved gene names.
use biodata::Pmid;
use biomcp_fetch::{Arg, Endpoint, Freshness, Input, Leg, Read, RequestError, Secret};
use biomcp_types::{ArticleInput, ArticleSearch, ArticleType};
/// Marker phrase used to recognize an unmatched hyphenated name-plus-number guidance notice.
const UNMATCHED_HYPHEN_PHRASE: &str = "was not matched in PubMed titles or abstracts";

/// Whether PubMed reported that an unquoted hyphenated name-plus-number was not matched
/// in PubMed titles or abstracts.
pub fn has_unmatched_hyphen(sources: &[biomcp_types::SourceOutcome]) -> bool {
    sources.iter().any(|source| {
        source.source == biomcp_types::Source::PubMed
            && source.notices.iter().any(|notice| {
                matches!(
                    notice,
                    biomcp_types::SourceNotice::RequestGuidance { message, .. }
                        if message.contains(UNMATCHED_HYPHEN_PHRASE)
                )
            })
    })
}

/// Search typed selectors and retain the exact provider term for disclosure.
///
/// When an unquoted hyphenated name-plus-number query (such as `SERENA-4` or `ADAURA-2`)
/// returns at most one PubMed All Fields match, verify it in `[Title/Abstract]` alongside
/// the de-hyphenated spelling (`SERENA4`, `ADAURA2`) so affiliation-only false positives
/// are not returned as complete matches and unhyphenated trial spellings are still found.
/// Working searches (`count > 1`, or a single real title/abstract match) and user-quoted
/// text stay unchanged.
pub fn search_query(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<ArticleSearch>,
    names: &[String],
    email: Option<&Secret>,
) -> (Result<super::SearchIds, RequestError>, String) {
    let raw_words = query.words();
    let term = build_term(query, raw_words.clone(), names);
    let first_ids = match super::search_ids(leg, &term, query.sort(), email) {
        Ok(ids) => ids,
        Err(error) => return (Err(error), term),
    };
    if first_ids.count > 1 || leg.remaining().is_zero() {
        return (Ok(first_ids), term);
    }
    let Some((fallback_words, pairs)) = biomcp_types::pubmed_hyphen_fallback(&raw_words) else {
        return (Ok(first_ids), term);
    };
    let fallback_term = build_term(query, fallback_words, names);
    let mut second_ids = match super::search_ids(leg, &fallback_term, query.sort(), email) {
        Ok(ids) => ids,
        Err(error) => return (Err(error), fallback_term),
    };
    if first_ids.count == 1
        && first_ids
            .ids
            .first()
            .is_some_and(|id| second_ids.ids.contains(id))
    {
        return (Ok(first_ids), term);
    }
    let notice = hyphen_notice(query, &pairs, first_ids.count, second_ids.count > 0);
    second_ids
        .notices
        .push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: notice.into(),
            retry_after_seconds: None,
        });
    (Ok(second_ids), fallback_term)
}

fn build_term(query: &ArticleSearch, words: String, names: &[String]) -> String {
    let group = if names.len() > 1 {
        format!("({})", names.join(" OR "))
    } else {
        names.join("")
    };
    let words = if group.is_empty() {
        words
    } else if words.is_empty() {
        group
    } else {
        format!("{group} AND {words}")
    };
    filters(query, words)
}

fn hyphen_notice(
    query: &ArticleSearch,
    pairs: &[(String, String)],
    first_count: u64,
    matched: bool,
) -> String {
    let names = pairs
        .iter()
        .map(|(orig, _)| format!("\"{orig}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let forms = pairs
        .iter()
        .map(|(orig, joined)| format!("\"{orig}\"[Title/Abstract] and \"{joined}\"[Title/Abstract]"))
        .collect::<Vec<_>>()
        .join(", ");
    let non_tiab = if first_count == 1 {
        "; 1 All Fields match was outside titles and abstracts"
    } else {
        ""
    };
    if matched {
        format!(
            "PubMed found no title or abstract matches for {names} (searched {forms}{non_tiab})."
        )
    } else {
        let advice = if query.without_hyphenated_name_numbers().is_some() {
            format!("Try Europe PMC for full-text mentions, or search without {names}.")
        } else if first_count == 1 {
            format!(
                "Try Europe PMC for full-text mentions, or quote {names} for an exact PubMed All Fields search."
            )
        } else {
            "Try Europe PMC for full-text mentions, or check ClinicalTrials.gov for the trial."
                .to_owned()
        };
        format!("{names} {UNMATCHED_HYPHEN_PHRASE} (searched {forms}{non_tiab}). {advice}")
    }
}
fn filters(query: &ArticleSearch, words: String) -> String {
    let mut parts: Vec<String> = (!words.is_empty()).then_some(words).into_iter().collect();
    if let Some(author) = query.author() {
        parts.push(format!("{author}[au]"));
    }
    if let Some(journal) = query.journal() {
        parts.push(format!("{journal}[ta]"));
    }
    // Quoted, so words such as OR stay part of the institution name.
    if let Some(affiliation) = query.affiliation() {
        parts.push(format!("\"{}\"[ad]", affiliation.as_str().replace('"', "")));
    }
    let (since, until) = query.dates();
    if since.is_some() || until.is_some() {
        let date = |value: Option<biodata::PartialDate>, default: &str| {
            value.map_or_else(|| default.to_owned(), |v| v.to_string().replace('-', "/"))
        };
        parts.push(format!(
            "{}:{}[dp]",
            date(since, "1800"),
            date(until, "3000")
        ));
    }
    if let Some(kind) = query.kind() {
        parts.push(
            match kind {
                ArticleType::Trial => "\"clinical trial\"[pt]",
                ArticleType::Randomized => "\"randomized controlled trial\"[pt]",
                ArticleType::Review => "review[pt]",
                ArticleType::SystematicReview => "\"systematic review\"[pt]",
                ArticleType::MetaAnalysis => "\"meta-analysis\"[pt]",
                ArticleType::Guideline => "(guideline[pt] OR \"practice guideline\"[pt])",
                ArticleType::CaseReport => "\"case reports\"[pt]",
            }
            .to_owned(),
        );
    }
    let mut term = parts.join(" AND ");
    if query.open_access() {
        term.push_str(" AND \"pubmed pmc open access\"[filter]");
    }
    if query.no_preprints() {
        term.push_str(" NOT preprint[pt]");
    }
    if query.exclude_retracted() {
        term.push_str(" NOT retracted publication[pt]");
    }
    term
}

/// Resolve an explicit DOI group with native PubMed syntax and request identities.
pub fn search_dois(
    leg: &biomcp_fetch::Leg<'_>,
    batch: &[biodata::Doi],
    email: Option<&biomcp_fetch::Secret>,
) -> Result<super::SearchIds, RequestError> {
    let term = batch
        .iter()
        .map(|doi| {
            format!(
                "\"{}\"[doi]",
                doi.to_string()
                    .to_ascii_lowercase()
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ");
    let inputs = Some(biomcp_fetch::Identities {
        namespace: "doi".into(),
        ids: batch.iter().map(ToString::to_string).collect(),
    });
    super::search_ids_with_inputs(leg, &term, biomcp_types::ArticleSort::Rank, email, inputs)
}

const RESOLVE: Endpoint = super::SPEC.get("/esearch.fcgi").fresh(Freshness::Days(1));
/// Resolve one namespace and retain distinct source matches.
pub fn resolve_ids(
    leg: &Leg<'_>,
    input: &ArticleInput,
    email: Option<&Secret>,
) -> Result<Vec<Pmid>, RequestError> {
    let term = match input {
        ArticleInput::EuropePmc(_) => return Ok(Vec::new()),
        ArticleInput::Pmid(id) => return Ok(vec![*id]),
        ArticleInput::Pmcid(id) => format!("{id}[pmc]"),
        ArticleInput::Doi(id) => format!("{id}[doi]"),
    };
    let mut params = vec![
        ("db", Arg::Text("pubmed")),
        ("term", Arg::Text(&term)),
        ("retmax", Arg::Num(9999)),
        ("retmode", Arg::Text("json")),
        ("tool", Arg::Text("biomcp")),
    ];
    if let Some(email) = email {
        params.push(("email", Arg::Contact(email)));
    }
    Ok(leg
        .call(
            &RESOLVE,
            Input::Params(&params),
            Read::<super::raw::Search>::json().check(&|reply| {
                let result = &reply.esearchresult;
                if result.count == result.idlist.len() as u64 {
                    Ok(())
                } else {
                    Err(biomcp_decode::BadReply)
                }
            }),
        )
        .map(|received| received.value)?
        .esearchresult
        .idlist)
}

const OPEN_FILTER: &str = "pubmed pmc open access";

/// PMIDs of `ids` in PubMed Central's open-access subset, from one ESearch with NCBI's
/// `"pubmed pmc open access"[filter]`. Rows not returned are not in that subset. A reply where
/// NCBI says it did not find or ignored the filter phrase, or whose warnings cannot be read, is a
/// failed check: without the filter, every row would read open access.
pub fn open_access(
    leg: &Leg<'_>,
    ids: &[Pmid],
    email: Option<&Secret>,
) -> Result<Vec<Pmid>, RequestError> {
    let group = ids
        .iter()
        .map(|id| format!("{id}[uid]"))
        .collect::<Vec<_>>()
        .join(" OR ");
    let term = format!("({group}) AND \"{OPEN_FILTER}\"[filter]");
    let inputs = Some(biomcp_fetch::Identities {
        namespace: "pmid".into(),
        ids: ids.iter().map(ToString::to_string).collect(),
    });
    let found =
        super::search_ids_with_inputs(leg, &term, biomcp_types::ArticleSort::Date, email, inputs)?;
    if !found.problems.is_empty() || found.notices.iter().any(names_filter) {
        return Err(biomcp_fetch::SourceError {
            source: biomcp_types::Source::PubMed,
            reason: biomcp_types::Reason::BadReply,
            status: None,
            tls_cause: None,
            retry_after: None,
        }
        .into());
    }
    Ok(found
        .ids
        .into_iter()
        .filter(|id| ids.contains(id))
        .collect())
}

/// NCBI lists a phrase it did not find or ignored, such as `quotedphrasesnotfound`.
fn names_filter(notice: &biomcp_types::SourceNotice) -> bool {
    let named = |phrase: &str| phrase.to_ascii_lowercase().contains(OPEN_FILTER);
    match notice {
        biomcp_types::SourceNotice::NotFoundWords { words } => {
            words.iter().any(|w| named(w.as_str()))
        }
        biomcp_types::SourceNotice::PubmedWarning { phrases, .. } => {
            phrases.iter().any(|p| named(p))
        }
        _ => false,
    }
}
