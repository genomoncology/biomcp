//! PubMed card resolution under one command deadline.
use crate::{Ctx, Outcome, status};
use biodata::Pmid;
use biomcp_adapters::{jats, pubmed};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::ReplyBody;
use biomcp_types::{Article, ArticleInput};
use biomcp_types::{
    ArticleCardItem, ArticleCards, ArticleGet, ArticleMatch, ArticleResolution, ArticleSectionWord,
    ReplyData, Source, SourceState, Status,
};
/// Resolve and hydrate article cards under one absolute command deadline.
pub(crate) fn get(cx: &Ctx<'_>, query: &ArticleGet) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let mut out = read(cx, query, &mut deadline, false);
    if let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &mut out.body
    {
        for item in &mut cards.items {
            bound_abstract(item);
        }
    }
    super::next::get(query, &mut out);
    command.finish(deadline.remaining());
    out
}

/// Compact JSON object and optional heading, excluding the text inside its quotes.
fn part_overhead(part: &biodata::AbstractPart) -> usize {
    let label = part.label.as_ref().map_or(0, |label| {
        r#""label":"","#.len() + jats::escaped_bytes(label.as_str())
    });
    r#"{"text":""}"#.len() + label
}

/// Bound the card projection only. The text reader and cached source keep the full record.
fn bound_abstract(item: &mut ArticleCardItem) {
    let Some(ArticleResolution::Resolved { card, .. }) = &mut item.answer else {
        return;
    };
    const LIMIT: usize = 8_000;
    let parts = &mut card.record.abstract_parts;
    // Ordinary text gets the full allowance. Guard separately against thousands of
    // tiny parts or oversized labels consuming the rest of the reply.
    if parts.iter().map(|p| p.text.as_str().len()).sum::<usize>() <= LIMIT
        && 2 + parts.len().saturating_sub(1)
            + parts
                .iter()
                .map(|p| part_overhead(p) + jats::escaped_bytes(p.text.as_str()))
                .sum::<usize>()
            <= 2 * LIMIT
    {
        return;
    }

    // For excerpts the whole compact JSON array must fit, including both brackets.
    let mut remaining = LIMIT - 2;
    let mut kept = 0;
    for part in parts.iter_mut() {
        remaining = remaining.saturating_sub(part_overhead(part) + usize::from(kept > 0));
        let text = part.text.as_str();
        let prefix = jats::escaped_prefix(text, &mut remaining);
        if prefix.len() == text.len() {
            kept += 1;
            continue;
        }
        let notice = match biodata::Markdown::new(prefix) {
            Ok(excerpt) => {
                part.text = excerpt;
                kept += 1;
                "Abstract truncated."
            }
            // The remaining space may fit only a label or leading whitespace.
            Err(_) => "Abstract truncated at a section boundary.",
        };
        item.abstract_truncated = Some(abstract_notice(notice, &card.record.identity));
        break;
    }
    if kept < parts.len() {
        let mut retained = std::mem::take(parts).into_vec();
        retained.truncate(kept);
        *parts = retained.into();
    }
}

fn abstract_notice(notice: &str, identity: &biodata::ArticleIdentity) -> Box<str> {
    let (url, reader) = if let Some(id) = identity.pmid() {
        (
            format!("https://pubmed.ncbi.nlm.nih.gov/{id}/"),
            id.to_string(),
        )
    } else if let Some(id) = identity.pmcid() {
        (
            format!("https://pmc.ncbi.nlm.nih.gov/articles/{id}/"),
            format!("{id} --part 1"),
        )
    } else if let Some(id) = identity.europepmc_id() {
        (
            format!("https://europepmc.org/article/PPR/{id}"),
            format!("{id} --part 1"),
        )
    } else if let Some(doi) = identity.doi() {
        return format!("{notice} Read the full abstract at https://doi.org/{doi}").into();
    } else {
        return notice.into();
    };
    format!("{notice} Read the full abstract at {url} or try biomcp article text {reader} for open full text.").into()
}

/// Hydrate the abstract and link without opening another PMC reader.
pub(super) fn text_card<'a>(
    cx: &Ctx<'a>,
    input: &ArticleInput,
    deadline: &mut Deadline<'a>,
) -> (ArticleGet, Outcome) {
    let query = ArticleGet::single_with_section(input.clone(), ArticleSectionWord::Fulltext);
    let card = read(cx, &query, deadline, true);
    (query, card)
}

/// Return the abstract card with the text reader's observed fulltext outcome.
pub(super) fn closed_card(query: &ArticleGet, card: Outcome, reader: Outcome) -> Outcome {
    let resolved = matches!(&card.body, ReplyData::ArticleCards { body: Some(cards), .. }
        if cards.items.iter().any(|item| matches!(item.answer, Some(ArticleResolution::Resolved { .. }))));
    let (mut out, extra) = if resolved {
        (card, reader)
    } else {
        (reader, card)
    };
    let partial = !resolved || out.status() == Status::Partial || extra.status() == Status::Partial;
    carry(&mut out, extra);
    status::item(&mut out, true, false, partial);
    if resolved {
        super::next::get(query, &mut out);
    }
    out
}

/// Keep the diagnostics and provenance from both PubMed reads.
pub(super) fn carry(out: &mut Outcome, extra: Outcome) {
    for source in extra.sources {
        if let Some(existing) = out
            .sources
            .iter_mut()
            .find(|row| row.source == source.source)
        {
            status::retain_source_state(existing, &source);
        } else {
            out.sources.push(source);
        }
    }
    status::append(&mut out.problems, extra.problems);
    out.local = out.local.or(extra.local);
    out.dropped |= extra.dropped;
}

fn read<'a>(
    cx: &Ctx<'a>,
    query: &ArticleGet,
    deadline: &mut Deadline<'a>,
    known_not_open: bool,
) -> Outcome {
    let leg = cx.fetch.leg(&pubmed::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let mut resolutions = Vec::new();
    let mut ids = Vec::new();
    let mut error = None;
    let mut local = None;
    for input in query.input() {
        let result = pubmed::resolve_ids(&leg, input, cx.ncbi_email.as_ref());
        match &result {
            Err(e) => {
                error.get_or_insert(*e);
                local = local.or(status::local(*e));
            }
            Ok(found) => {
                for id in found {
                    if !ids.contains(id) {
                        ids.push(*id);
                    }
                }
            }
        }
        resolutions.push(result);
    }
    let (records, failures) = fetch(&leg, &ids, cx);
    for (_, e) in &failures {
        error.get_or_insert(*e);
        local = local.or(status::local(*e));
    }
    let remaining = leg.remaining();
    let source = status::source(Source::PubMed, leg.finish(), error);
    let stale = source.state == SourceState::Stale;
    let mut items = Vec::new();
    for (input, resolution) in query.input().iter().zip(resolutions) {
        match resolution {
            Err(_) => items.push(item(
                input,
                crate::status::item_status(false, true, false),
                None,
            )),
            Ok(ids) => append(input, &ids, &records, &failures, stale, &mut items),
        }
    }
    let mut out = crate::status::finish(
        [status::status(items.iter().map(|i| i.status))],
        crate::status::Parts {
            dropped: records
                .iter()
                .any(|(record, _)| record.refusals == biomcp_adapters::Refusal::Refused),
            body: (ArticleCards {
                items: items.into(),
            })
            .with_query(query.clone()),
            sources: sources(query, source),
            page: None,
            problems: records
                .iter()
                .flat_map(|(record, _)| record.problems.iter().cloned())
                .collect(),
            next: Vec::new(),
            local,
        },
    );
    *deadline = deadline.after_stage(started.saturating_sub(remaining));
    super::preprint::cards(cx, deadline, &mut out);
    let requested = if let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &mut out.body
    {
        super::sections::prepare(query, &mut cards.items)
    } else {
        false
    };
    if known_not_open {
        super::sections::fulltext::mark_not_open(&mut out);
    } else if requested {
        super::sections::indexing::join(query, &records, &mut out);
        super::sections::run(cx, deadline, query, &mut out);
    }
    out
}
pub(super) type Record = (pubmed::FetchedArticle, Option<i64>);
type Failure = (Pmid, RequestError);
fn fetch(leg: &Leg<'_>, ids: &[Pmid], cx: &Ctx<'_>) -> (Vec<Record>, Vec<Failure>) {
    let chunks: Vec<_> = ids.chunks(200).collect();
    let results = leg.batch(&chunks, |child, ids| {
        pubmed::fetch_articles(child, ids, cx.ncbi_email.as_ref())
    });
    let mut records = Vec::new();
    let mut failures = Vec::new();
    for (ids, result) in chunks.into_iter().zip(results) {
        match result {
            Ok(batch) => {
                for row in batch.articles {
                    if row
                        .article
                        .identity
                        .pmid()
                        .is_some_and(|id| ids.contains(&id))
                        && !records.iter().any(|(r, _): &Record| {
                            r.article.identity.pmid() == row.article.identity.pmid()
                        })
                    {
                        records.push((row, batch.metadata.fetched));
                    }
                }
                if batch.unbound_book {
                    let error = biomcp_fetch::SourceError {
                        source: Source::PubMed,
                        reason: biomcp_types::Reason::BadReply,
                        status: None,
                        tls_cause: None,
                        retry_after: None,
                    };
                    failures.extend(
                        ids.iter()
                            .filter(|id| {
                                !records
                                    .iter()
                                    .any(|(row, _)| row.article.identity.pmid() == Some(**id))
                            })
                            .map(|id| (*id, error.into())),
                    );
                }
            }
            Err(error) => failures.extend(ids.iter().map(|id| (*id, error))),
        }
    }
    (records, failures)
}
fn agrees(input: &ArticleInput, card: &Article) -> bool {
    match input {
        ArticleInput::Pmid(id) => Some(*id) == card.identity.pmid(),
        ArticleInput::Pmcid(id) => card.identity.pmcid().as_ref() == Some(id),
        ArticleInput::Doi(id) => card.identity.doi() == Some(id),
        ArticleInput::EuropePmc(id) => card.identity.europepmc_id() == Some(id),
    }
}
fn item(
    input: &ArticleInput,
    status: Status,
    answer: Option<ArticleResolution>,
) -> ArticleCardItem {
    ArticleCardItem {
        input: input.clone(),
        status,
        answer,
        abstract_truncated: None,
        sections: None,
        more: Box::default(),
    }
}
fn append(
    input: &ArticleInput,
    ids: &[Pmid],
    records: &[Record],
    failures: &[Failure],
    stale: bool,
    items: &mut Vec<ArticleCardItem>,
) {
    let mut found = false;
    for id in ids {
        if let Some((card, fetched)) = records.iter().find(|(card, _)| {
            card.article.identity.pmid() == Some(*id) && agrees(input, &card.article)
        }) {
            found = true;
            items.push(item(
                input,
                if stale
                    || card.refusals == biomcp_adapters::Refusal::Refused
                    || unchecked(&card.article)
                {
                    crate::status::item_status(true, false, true)
                } else {
                    crate::status::item_status(true, false, false)
                },
                Some(ArticleResolution::Resolved {
                    card: Box::new(card.article.clone().card()),
                    r#match: ArticleMatch { kind: input.kind() },
                    fetched: fetched.and_then(|value| u64::try_from(value).ok()),
                }),
            ));
        }
    }
    let failed = ids
        .iter()
        .any(|id| failures.iter().any(|(failed, _)| id == failed));
    if failed {
        items.push(item(
            input,
            crate::status::item_status(false, true, false),
            None,
        ));
    } else if !found {
        items.push(item(
            input,
            crate::status::item_status(false, false, false),
            Some(ArticleResolution::NotFound),
        ));
    }
}

/// A card whose license lookup did not finish is not a whole answer.
fn unchecked(article: &Article) -> bool {
    article
        .text_withheld
        .as_ref()
        .is_some_and(|notice| notice.reason == biomcp_types::Reason::Unavailable)
}

fn sources(
    query: &ArticleGet,
    mut source: biomcp_types::SourceOutcome,
) -> Vec<biomcp_types::SourceOutcome> {
    if query
        .input()
        .iter()
        .any(|input| matches!(input, ArticleInput::Doi(_)))
    {
        source
            .guide("DOI lookup tries PubMed first and checks Europe PMC when PubMed has no match.");
    }
    if query
        .input()
        .iter()
        .any(|input| matches!(input, ArticleInput::Pmcid(_)))
    {
        source.guide(
            "PMC ID lookup tries PubMed first and checks Europe PMC when PubMed has no match.",
        );
    }
    if query
        .input()
        .iter()
        .any(|i| !matches!(i, ArticleInput::EuropePmc(_)))
    {
        vec![source]
    } else {
        Vec::new()
    }
}
