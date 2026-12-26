//! PGx discovery keeps CPIC pairs and ClinPGx annotations in separate replies.
use super::{finish, names, next, page_info};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{clinpgx, cpic};
use biomcp_fetch::Leg;
use biomcp_types::Paged;
use biomcp_types::{
    PgxDiscovery, PgxHeader, PgxPage, PgxSearch, PgxSearchHeader, PgxSource, PgxTotalKind,
    ReplyBody, Request, Source, SourceState, Status,
};

/// A typed gene is looked up in HGNC before CPIC is asked, by the one rule every gene-taking
/// command shares (1427): HER2 is searched as ERBB2 and the reply says so; an alias of several
/// genes, or a failed lookup, leaves the answer `partial`.
pub(crate) fn search(cx: &Ctx<'_>, query: &PgxSearch) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let out = match query.gene() {
        Some(typed) => search_gene(cx, deadline, query, typed),
        None => search_named(cx, deadline, query),
    };
    command.finish(deadline.remaining());
    out
}

/// Search one gene's pairs, which only CPIC lists: a ClinPGx search takes no gene.
fn search_gene<'a>(
    cx: &Ctx<'a>,
    deadline: biomcp_fetch::Deadline<'a>,
    query: &PgxSearch,
    typed: &biodata::GeneSymbol,
) -> Outcome {
    let request = Request::SearchPgx(query.clone());
    let keep = |out: &mut Outcome, names| {
        super::listed(cx, deadline, &request, out, names, |leg, names| {
            cpic::pair_genes_listed(leg, names, query.cpic_level())
        })
    };
    crate::gene::run_listed(
        cx,
        typed,
        biodata::text!("/query/gene"),
        // Only a current, whole reply says that CPIC lists no pair under this symbol (1677).
        |out| {
            out.status() != Status::Complete
                || !matches!(
                    &out.body,
                    biomcp_types::ReplyData::PgxPage { body: Some(body), .. }
                        if body.page.total == 0
                )
        },
        |symbol| search_named(cx, deadline, &query.with_gene(symbol.clone())),
        |gene| {
            crate::next::Step::run(
                biomcp_types::StepKind::Disambiguate,
                &[query.source().source()],
                Request::SearchPgx(query.restart().with_gene(gene.clone())),
                cx.fresh,
            )
        },
        Some(crate::gene::Listing {
            deadline,
            keep: &keep,
            retry: super::retry(&request),
        }),
    )
}

fn search_named<'a>(
    cx: &Ctx<'a>,
    deadline: biomcp_fetch::Deadline<'a>,
    query: &PgxSearch,
) -> Outcome {
    let source = query.source();
    let spec = match source {
        PgxSource::Cpic => &cpic::SPEC,
        PgxSource::Clinpgx => &clinpgx::SPEC,
    };
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let (mut out, consumed) = match source {
        // CPIC is asked the typed name first; the drug's other names follow when it lists none.
        PgxSource::Cpic => other_names(cx, deadline, query, pairs(leg, &typed(query))),
        PgxSource::Clinpgx => clinical(cx, deadline, leg, query),
    };
    out.next = next::steps_with(&Request::SearchPgx(query.clone()), &mut out, Some(consumed));
    out
}

/// CPIC lists each drug under one name, so a brand, salt form or abbreviation such as Plavix,
/// Coumadin or 5-FU finds no pair. When the typed name finds none, CPIC's drug list is asked for
/// all the drug's other names at once, and the reply names the one CPIC lists; when none is
/// listed, the reply lists the names tried. The total decides, so a later page asked for by the
/// brand finds the same pairs, and a page past the end of a listed name stays empty (1677).
fn other_names<'a>(
    cx: &Ctx<'a>,
    deadline: biomcp_fetch::Deadline<'a>,
    query: &PgxSearch,
    (mut out, consumed, empty): (Outcome, u32, bool),
) -> (Outcome, u32) {
    let Some(drug) = query.drug() else {
        return (out, consumed);
    };
    if !empty {
        return (out, consumed);
    }
    // A saved copy that could not be refreshed leaves open what CPIC lists under the typed name.
    let stale = out
        .sources
        .first()
        .filter(|row| row.state == SourceState::Stale)
        .map(|row| row.status());
    let leg = cx.fetch.leg(&cpic::SPEC, deadline).fresh(cx.fresh);
    let mut widened = names::widen(cx, deadline, drug, Some(&leg));
    let lookups = std::mem::take(&mut widened.lookups.sources);
    status::append(
        &mut out.problems,
        std::mem::take(&mut widened.lookups.problems),
    );
    if let Some(name) = widened.cpic_name() {
        let (mut found, found_consumed, none) = pairs(leg, &query.with_drug(&name));
        let answered = found.status() != Status::Failed;
        if let Some(source) = found.sources.first_mut().filter(|_| answered) {
            source.guide(if stale.is_some() {
                format!(
                    "CPIC lists this drug as \"{name}\", one of the other names of \"{drug}\"; what \
                     it lists under \"{drug}\" now could not be read."
                )
            } else if none {
                format!(
                    "CPIC lists no pair under \"{drug}\"; it lists this drug as \"{name}\", \
                     one of the drug's other names, and holds no pair for it."
                )
            } else {
                format!(
                    "CPIC lists no pair under \"{drug}\"; it lists this drug as \"{name}\", \
                     one of the drug's other names, and these are its pairs."
                )
            });
        }
        if let Some(stale) = stale
            && answered
        {
            if let Some(source) = found.sources.first_mut() {
                source.set_status(stale);
            }
            status::item(&mut found, true, false, false);
        }
        found.sources.splice(0..0, lookups);
        status::append(&mut found.problems, std::mem::take(&mut out.problems));
        return (found, found_consumed);
    }
    let read = status::source(Source::Cpic, leg.finish(), widened.error);
    if let Some(row) = out.sources.first_mut() {
        status::retain_source_state(row, &read);
    }
    out.sources.extend(lookups);
    let missed = if stale.is_some() {
        "CPIC could not be read again, and its saved copy lists no pair"
    } else {
        "CPIC lists no pair"
    };
    widened.none_found(&mut out, 0, Source::Cpic, drug, missed);
    (out, consumed)
}

fn header(query: &PgxSearch) -> PgxSearchHeader {
    PgxSearchHeader {
        source: query.source(),
        drug: query.drug().cloned(),
        variant: query.variant().copied(),
    }
}

/// The search as typed: ClinPGx and CPIC are asked the typed name, or CPIC's accession for it,
/// before the drug's other names.
fn typed(query: &PgxSearch) -> biomcp_types::ResolvedSearch<PgxSearch> {
    crate::drug::search_names::typed_search(query.clone())
}

fn pairs(leg: Leg<'_>, query: &biomcp_types::ResolvedSearch<PgxSearch>) -> (Outcome, u32, bool) {
    let gene = query.gene().zip(query.gene_context());
    let header = header(query);
    let body = |items: Vec<_>, total| {
        let page = page_info(query.offset(), items.len(), total);
        let items = items.into();
        if let Some((symbol, context)) = &gene {
            PgxPage {
                header: PgxHeader {
                    gene: (*symbol).clone(),
                    source: query.source(),
                },
                page,
                items,
            }
            .with_query(context.clone())
        } else {
            PgxDiscovery::Pairs {
                header: header.clone(),
                page,
                items,
            }
            .with_query(PgxSearch::clone(query))
        }
    };
    let mut consumed = 0;
    let mut empty_pairs = false;
    let mut problems = Vec::new();
    let mut refusals = biomcp_adapters::Refusal::None;
    let reply = cpic::search(&leg, query).map(|page| {
        empty_pairs = page.total == 0;
        refusals = page.refusals;
        problems = page.problems;
        consumed = page.consumed;
        body(page.items, page.total)
    });
    leg.retain_reply_copies();
    let mut out = finish(leg, reply, body(vec![], 0), query.source().source());
    if empty_pairs && let Some(source) = out.sources.first_mut() {
        source.guide(cpic::PAIR_SCOPE);
    }
    out.include_refusals(refusals);
    status::append(&mut out.problems, problems);
    (out, consumed, empty_pairs)
}

fn clinical(
    cx: &Ctx<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    leg: Leg<'_>,
    query: &PgxSearch,
) -> (Outcome, u32) {
    let header = header(query);
    let body = |items: Vec<_>, total| {
        let mut page = page_info(query.offset(), items.len(), total);
        page.total_kind = PgxTotalKind::Observed;
        PgxDiscovery::Clinical {
            header: header.clone(),
            page,
            items: items.into(),
        }
        .with_query(query.clone())
    };
    let mut consumed = 0;
    let mut total = 0;
    let mut problems = Vec::new();
    let mut refusals = biomcp_adapters::Refusal::None;
    // ClinPGx matches drug names case-sensitively; CPIC's case-insensitive drug match supplies
    // the ClinPGx accession when it knows the drug, and otherwise the name goes as typed.
    let mut cpic_leg = None;
    let chemical = match query.drug() {
        Some(drug) if query.variant().is_none() && !cx.fetch.disabled(Source::Cpic) => {
            let leg = cx.fetch.leg(&cpic::SPEC, deadline).fresh(cx.fresh);
            match cpic::clinpgx_drug(&leg, drug.as_str()) {
                Ok(chemical) => {
                    cpic_leg = Some(leg);
                    chemical
                }
                Err(error) => {
                    return (finish(leg, Err(error), body(vec![], 0), Source::Cpic), 0);
                }
            }
        }
        _ => None,
    };
    let mut reply = clinpgx::search(&leg, &typed(query), chemical.as_ref());
    // A brand or synonym ClinPGx does not list finds nothing; its other names are tried.
    let widened = names::clinpgx_widen(
        cx,
        deadline,
        (query, chemical.is_some()),
        (cpic_leg.as_ref(), &leg),
        &mut reply,
    );
    let lookup = cpic_leg.map(|cpic_leg| {
        let error = widened.as_ref().and_then(|(found, _)| found.error);
        status::source(Source::Cpic, cpic_leg.finish(), error)
    });
    let reply = reply.map(|rows| {
        refusals = rows.refusals;
        problems = rows.problems;
        total = rows.value.len() as u64;
        let items: Vec<_> = rows
            .value
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .collect();
        consumed = items.len() as u32;
        body(items, total)
    });
    let answered = reply.is_ok();
    let mut out = finish(leg, reply, body(vec![], 0), query.source().source());
    out.sources.splice(0..0, lookup);
    out.include_refusals(refusals);
    if answered {
        super::clinpgx_identity::collection_status(&mut out, total);
        if out.status() == Status::Absent {
            out.body = PgxDiscovery::into_reply(query.clone(), None);
        }
    }
    status::append(&mut out.problems, problems);
    if let Some((found, answered_as)) = widened
        && let Some(drug) = query.drug()
    {
        found.disclose_clinpgx(
            &mut out,
            drug,
            (answered_as.as_deref(), answered && total == 0),
        );
    }
    (out, consumed)
}
