//! Resolve complete source names before the unchanged native-ID path.
use super::header::{annotate, header_mut};
use super::name_pages::{self, MychemNames};
use crate::drug::aliases::name_evidence::{Evidence, recovery};
use crate::drug::{cber, fork, label_choice, label_elsewhere, rejected_input, selected_as};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::drugsfda::SALT_OR_ESTER_RANK;
use biomcp_adapters::purple_book::CberProduct;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugCard, DrugGet, DrugHeader, DrugNameMatch, DrugNameResolution, DrugSearch, DrugSection,
    DrugSource, Reason, ReplyData, Request, Source, SourceState, Status, Step, StepKind,
    UsageArguments, UsageError,
};
use std::cmp::Reverse;

/// Name match, source tier (for a label, its reference designation), a label's original
/// packager before repackagers, a label's newest effective date first, then a source key.
pub(in crate::drug) type Rank = (u8, u8, u8, Reverse<u32>, String);
pub(in crate::drug) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    get_with_name_state(cx, query, &mut Evidence::default()).0
}

/// Also report whether MyChem left the name unresolved or tied.
pub(in crate::drug) fn get_with_name_state(
    cx: &Ctx<'_>,
    query: &DrugGet,
    evidence: &mut Evidence,
) -> (Outcome, bool) {
    let mut unsettled = false;
    let mut out = resolve_parts_from(
        cx,
        std::slice::from_ref(query),
        &mut unsettled,
        true,
        evidence,
    )
    .0;
    let out = out
        .pop()
        .unwrap_or_else(|| status::empty(ReplyData::Usage(UsageError::argument("input".into()))));
    (out, unsettled)
}

/// Resolve the name of the first query once and get every query for the chosen record, so
/// label headings of one name share one record read. A name that resolves to no record
/// answers with one outcome for all.
pub(in crate::drug) fn get_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    // Only recall gets discover a name through a widening search. These parts
    // are retries under a source-stated alias, already resolved by the caller.
    if queries.first().is_some_and(|query| {
        matches!(
            query.source(),
            DrugSource::FdaDrugRecall | DrugSource::Chembl
        )
    }) {
        return resolve_named(
            cx,
            queries,
            &mut false,
            Discovery::Exact,
            &mut NameRead::default(),
        );
    }
    resolve_parts(cx, queries, &mut false)
}

/// Also the brand's product line, for the record another source's name for it opens (1440:
/// ChEMBL names neomycin sulfate Neosporin).
pub(in crate::drug) fn get_parts_and_line(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
) -> (Vec<Outcome>, Line) {
    resolve_parts_from(cx, queries, &mut false, true, &mut Evidence::default())
}

fn resolve_parts(cx: &Ctx<'_>, queries: &[DrugGet], unsettled: &mut bool) -> Vec<Outcome> {
    resolve_parts_from(cx, queries, unsettled, true, &mut Evidence::default()).0
}

/// A brand's ingredient sets, when MyChem sells it as products of different ingredients.
pub(in crate::drug) type Line = Option<Vec<Vec<String>>>;

/// A brand MyChem lists only as products of one ingredient, such as Keytruda, opens that
/// ingredient's drug record, as the generic name does, and keeps each product as a next read
/// (1405). `products` is false for the ingredient's own read, so the redirect happens once.
/// The brand's product line comes back only when no record opened.
pub(super) fn resolve_parts_from(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    products: bool,
    evidence: &mut Evidence,
) -> (Vec<Outcome>, Line) {
    let mut read = NameRead::default();
    let mode = if products {
        Discovery::Normal
    } else {
        Discovery::Direct
    };
    let outs = resolve_named(cx, queries, unsettled, mode, &mut read);
    let NameRead {
        products_only,
        product_label,
        stated,
        line,
    } = read;
    if !products || !queries.first().is_some_and(super::combination::applies) {
        return (outs, None);
    }
    evidence.product_line |= product_label;
    if let Some(parts) = &stated {
        evidence.components.clone_from(parts);
    }
    // A name read that failed for any reason but MyChem's refusal of the input has not shown
    // which record the name opens, so no other source's reading of the brand stands in for it:
    // under load, Lexapro's failed read let Drugs@FDA's ingredient open escitalopram oxalate as
    // `complete` (1431). The failure stands, and the caller's recovery says why. A read MyChem
    // refuses for its input, as sacubitril/valsartan, still goes on to the combination check.
    if outs.first().is_some_and(cut_short) {
        return (outs, None);
    }
    // A brand whose MyChem product rows name two or more ingredients, or a name that opened no
    // drug record of its own, may be a combination product's (1420 review).
    let unopened = outs
        .first()
        .is_some_and(|out| super::combination::unopened(out, products_only));
    let had_record = outs
        .first()
        .is_some_and(|out| !super::combination::unopened(out, false));
    if (stated.is_some() || unopened)
        && let Some(parts) =
            super::combination::parts(cx, queries, unsettled, (stated, had_record), evidence)
    {
        return (parts, None);
    }
    // A brand sold as products of different ingredients names no one drug (1428 review). With
    // no record opened, the caller qualifies what another source's name opens (1440).
    let opened = outs
        .first()
        .is_some_and(|out| header_mut(&mut out.body.clone()).is_some());
    match (line, queries.first()) {
        ((Some(sets), _), Some(query)) if opened => (
            super::combination::lined(outs, query.input().as_str(), Some(&sets)),
            None,
        ),
        ((_, longer), _) => (outs, longer.filter(|_| !opened)),
    }
}

/// Whether a get failed because MyChem's read did not finish, so another read could answer
/// differently. Time and load (deadline, rate limit, quota, unavailable) are the common causes,
/// but a body cut off mid-read is a bad reply, and a handshake can fail the same way (1431
/// review), so every failure counts except the two that answer for the input: MyChem refused
/// the query (sacubitril/valsartan's 400) or found no such record.
fn cut_short(out: &Outcome) -> bool {
    out.status() == Status::Failed
        && out
            .sources
            .iter()
            .any(|row| row.source == Source::Mychem && row.reason.is_some_and(unfinished))
}

/// Whether a MyChem failure leaves its answer for the name unknown, rather than answering it.
pub(super) fn unfinished(why: Reason) -> bool {
    !matches!(why, Reason::Rejected | Reason::NotFound)
}

/// What MyChem's name read says about a brand, for the combination and product-line rules.
#[derive(Default)]
struct NameRead {
    /// The name found no drug record, only product rows or none.
    products_only: bool,
    product_label: bool,
    /// The one ingredient set of two or more the product rows sold under the name give.
    stated: Option<Vec<String>>,
    /// The different ingredient sets of products sold as the name (1428 review), and of those
    /// sold under it with longer names when none is sold exactly as it (1440).
    line: (Line, Line),
}

impl NameRead {
    fn of(names: &MychemNames, typed: &str) -> Self {
        Self {
            products_only: names.products_only(),
            // MyChem can file a trade name as a generic synonym on one drug
            // while listing the product as "Brand (ingredient description)".
            product_label: !names.named()
                && names.sold_rows().any(|(brand, generic)| {
                    brand.split_once(" (").is_some_and(|(prefix, suffix)| {
                        prefix.eq_ignore_ascii_case(typed)
                            && suffix
                                .strip_suffix(')')
                                .is_some_and(|s| s.eq_ignore_ascii_case(generic))
                    })
                }),
            stated: super::combination::stated(names, typed),
            line: super::combination::lines(names, typed),
        }
    }
}

enum Discovery {
    Normal,
    Direct,
    Exact,
}

fn resolve_named(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    mode: Discovery,
    read: &mut NameRead,
) -> Vec<Outcome> {
    let Some(query) = queries.first() else {
        return Vec::new();
    };
    let product = cber::for_query(cx, query);
    let deadline = lookup_deadline(cx);
    let Ok(search) = DrugSearch::named(query.input().clone(), query.source(), 50) else {
        return vec![input_usage()];
    };
    let search = match mode {
        Discovery::Exact => search.with_exact_name(query.input().clone()),
        Discovery::Normal | Discovery::Direct => search,
    };
    let (mut discovery, mut candidates, mychem) =
        discover(cx, (query, queries), &search, product, unsettled);
    if matches!(mode, Discovery::Normal)
        && let Some(names) = &mychem
    {
        *read = NameRead::of(names, query.input().as_str());
    }
    let names = mychem
        .as_ref()
        .filter(|_| matches!(mode, Discovery::Normal));
    if let Some(outs) =
        super::products::as_ingredient_parts(cx, queries, names, &candidates, unsettled)
    {
        return outs;
    }
    if crate::drug::ema::scope_only(&discovery) {
        return vec![crate::drug::ema::scope_get(query, discovery)];
    }
    if unanswered(&discovery, candidates.is_empty()) {
        return queries
            .iter()
            .map(|query| failed_name(&discovery, query))
            .collect();
    }
    let recovered = if query.source() == DrugSource::OpenfdaLabel {
        label_choice::choose(cx, &deadline, queries, &mut candidates, &mut discovery)
    } else {
        None
    };
    distinct(&mut candidates);
    let Some((_, selected)) = candidates.first() else {
        return vec![no_candidate(cx, query, product, discovery)];
    };
    let wait = candidates.len() > 1 && label_elsewhere::asks(queries);
    let (mut parts, skipped, wait) = match recovered.map_or_else(
        || {
            let read =
                |id: &DrugId| selected_as(&within(cx, deadline.remaining()), queries, id, !wait);
            let primary = read(&selected.id)?;
            let (parts, skipped) = recover_mychem(query, &candidates, primary, read)?;
            Ok::<_, biomcp_types::QueryInvalid>((parts, skipped, wait))
        },
        |(parts, wait)| Ok((parts, 0, wait)),
    ) {
        Ok(read) => read,
        Err(_) => return vec![rejected_input(query.source(), "input", discovery)],
    };
    let choice = mychem.as_ref().and_then(|names| names.choice(skipped));
    *unsettled |= choice.as_ref().is_some_and(|choice| choice.unsettled);
    let candidates = choice.as_ref().map_or_else(
        || candidates.get(skipped..).unwrap_or(&candidates),
        |choice| choice.distinct.as_slice(),
    );
    let mut elsewhere =
        label_elsewhere::open(cx, &deadline, queries, candidates, &mut parts, wait).into_iter();
    let chosen = Chosen {
        candidates,
        discovery: &discovery,
        choice: choice.as_ref(),
        product,
        skipped,
        unsettled: *unsettled,
    };
    parts
        .into_iter()
        .zip(queries)
        .map(|(out, query)| chosen.part(cx, query, elsewhere.next().flatten().as_ref(), out))
        .collect()
}

/// The records a name matched, in order, and what choosing among them found.
struct Chosen<'a> {
    candidates: &'a [(Rank, DrugHeader)],
    discovery: &'a Outcome,
    choice: Option<&'a name_pages::Choice>,
    product: Option<CberProduct>,
    skipped: usize,
    unsettled: bool,
}

impl Chosen<'_> {
    /// Say on one read how the name chose its record.
    fn part(
        &self,
        cx: &Ctx<'_>,
        query: &DrugGet,
        elsewhere: Option<&label_elsewhere::Elsewhere>,
        out: Outcome,
    ) -> Outcome {
        let ordered = elsewhere.map(|elsewhere| elsewhere.ordered(self.candidates));
        let named = ordered.as_deref().unwrap_or(self.candidates);
        let mut out = settled(
            chosen_name(query, named, self.discovery, out, self.choice),
            self.unsettled,
        );
        if self.skipped > 0 {
            disclose_missing_candidates(&mut out, self.skipped);
        }
        if query.source() == DrugSource::Civic {
            crate::drug::civic::matched_therapies(query, self.candidates, cx.fresh, &mut out);
        }
        disclose_name_source(cx, query, self.product, &mut out);
        if query.source() == DrugSource::OpenfdaLabel {
            label_elsewhere::settle(cx, query, self.candidates, elsewhere, &mut out);
        }
        out
    }
}

fn no_candidate(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: Option<CberProduct>,
    discovery: Outcome,
) -> Outcome {
    match product {
        Some(product) if query.source() == DrugSource::Drugsfda => {
            cber::unresolved(cx, query, product, discovery)
        }
        _ => unresolved(query, discovery),
    }
}

/// Each candidate record once, in first-seen order.
fn distinct(candidates: &mut Vec<(Rank, DrugHeader)>) {
    let mut seen = std::collections::BTreeSet::new();
    candidates.retain(|(_, header)| seen.insert(header.id.to_string()));
}

fn input_usage() -> Outcome {
    status::empty(ReplyData::Usage(UsageError::argument("input".into())))
}

fn disclose_name_source(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: Option<CberProduct>,
    out: &mut Outcome,
) {
    if query.source() == DrugSource::OpenfdaLabel
        && let Some(product) = product
    {
        cber::disclose(cx, product, out.status() != Status::Complete, out);
    }
    if query.source() == DrugSource::Chembl
        && out.sources.iter().any(|s| s.state == SourceState::Stale)
    {
        recovery(out, Request::GetDrug(query.clone()));
    }
}

fn discover(
    cx: &Ctx<'_>,
    (query, queries): (&DrugGet, &[DrugGet]),
    search: &DrugSearch,
    product: Option<CberProduct>,
    unsettled: &mut bool,
) -> (
    Outcome,
    Vec<(Rank, DrugHeader)>,
    Option<name_pages::MychemNames>,
) {
    let approvals = queries
        .iter()
        .any(|part| part.sections().contains(&DrugSection::Approvals));
    let (out, mut candidates) = match query.source() {
        DrugSource::Drugsfda => name_pages::fda(cx, query.input(), search, approvals),
        DrugSource::OpenfdaLabel => name_pages::label(cx, query, search, product),
        DrugSource::Mychem => {
            let (out, names) = name_pages::mychem(cx, query, search);
            *unsettled = names.unfinished;
            return (out, names.candidates(), Some(names));
        }
        DrugSource::Chembl => name_pages::chembl(cx, query, search),
        DrugSource::Ema => name_pages::ema(cx, query, search),
        _ => name_pages::discover(cx, search),
    };
    if query.source() == DrugSource::Drugsfda {
        candidates.sort_by(|(a, _), (b, _)| fda_rank_order(a).cmp(&fda_rank_order(b)));
    } else {
        candidates.sort_by(|a, b| a.0.cmp(&b.0));
    }
    (out, candidates, None)
}

/// Product matches come before openFDA fallback matches; salt and ester forms retain the
/// generic tier in the existing FDA application order.
fn fda_rank_order(rank: &Rank) -> (u8, u8, u8, &str) {
    (rank.2, u8::from(rank.0 != 0), rank.1, &rank.4)
}

/// Whether MyChem answered every attempted native read with a definite miss.
pub(in crate::drug) fn mychem_not_found(parts: &[Outcome]) -> bool {
    !parts.is_empty()
        && parts.iter().all(|part| {
            part.sources.first().is_some_and(|source| {
                source.source == Source::Mychem && source.reason == Some(Reason::NotFound)
            })
        })
}

/// MyChem's search index can name records its exact endpoint no longer serves.
fn recover_mychem(
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    primary: Vec<Outcome>,
    read: impl Fn(&DrugId) -> Result<Vec<Outcome>, biomcp_types::QueryInvalid>,
) -> Result<(Vec<Outcome>, usize), biomcp_types::QueryInvalid> {
    if query.source() == DrugSource::Mychem && mychem_not_found(&primary) {
        for (index, (_, candidate)) in candidates.iter().enumerate().skip(1) {
            let parts = read(&candidate.id)?;
            if !mychem_not_found(&parts) {
                return Ok((parts, index));
            }
        }
    }
    Ok((primary, 0))
}

fn disclose_missing_candidates(out: &mut Outcome, count: usize) {
    if let Some(source) = out.sources.first_mut() {
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                retry_after_seconds: None,
                message: format!("MyChem.info could not serve {count} higher-ranked name matches.")
                    .into(),
            });
    }
}

fn unresolved(query: &DrugGet, mut discovery: Outcome) -> Outcome {
    discovery.body = ReplyData::Usage(UsageError::Arguments(UsageArguments {
        argument: Some("input".into()),
        next: vec![Step {
            kind: StepKind::Disambiguate,
            args: vec![
                "search".into(),
                "drug".into(),
                query.input().to_string().into(),
                "--source".into(),
                query.source().as_str().into(),
            ]
            .into(),
            options: Default::default(),
        }],
        ..Default::default()
    }));
    discovery
}

/// Read the current applications for a name. An exact brand takes precedence over generic matches.
pub(in crate::drug) fn applications(
    cx: &Ctx<'_>,
    name: &Text,
    query: &DrugSearch,
    brand_only: bool,
) -> (Outcome, Option<Vec<DrugId>>) {
    let (out, candidates) = name_pages::fda(cx, name, query, false);
    let current = !unanswered(&out, true) && out.local.is_none();
    let ids = current.then(|| {
        let best = if brand_only {
            Some(0)
        } else {
            candidates.iter().map(|(rank, _)| rank.0).min()
        };
        let mut seen = std::collections::BTreeSet::new();
        candidates
            .into_iter()
            .filter(|(rank, header)| Some(rank.0) == best && seen.insert(header.id.to_string()))
            .map(|(_, header)| header.identity.id)
            .collect()
    });
    (out, ids)
}

/// A failed discovery keeps the caller's requested section and paging.
fn failed_name(discovery: &Outcome, query: &DrugGet) -> Outcome {
    let mut out = fork(discovery, DrugCard::into_reply(query.clone(), None));
    status::item(&mut out, false, true, false);
    recovery(&mut out, Request::GetDrug(query.clone()));
    out
}

/// Whether the name lookup did not answer. Stale rows answer only with a candidate, whose read
/// says they are stale; with none, the name may be missing only from the stale copy (1081).
fn unanswered(discovery: &Outcome, none: bool) -> bool {
    let unread = |s: &biomcp_types::SourceOutcome| {
        s.state != SourceState::Ok && (none || s.state != SourceState::Stale)
    };
    discovery.dropped || discovery.sources.iter().any(unread)
}

/// A provisional ranking or a record chosen from stale rows is partial.
fn settled(mut out: Outcome, unsettled: bool) -> Outcome {
    let stale = out.sources.iter().any(|s| s.state == SourceState::Stale);
    if (unsettled || stale) && out.status() == Status::Complete {
        status::item(&mut out, true, false, true);
    }
    out
}

fn chosen_name(
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    discovery: &Outcome,
    mut out: Outcome,
    mychem: Option<&name_pages::Choice>,
) -> Outcome {
    let ranking = if let Some(choice) = mychem {
        choice.ranking
    } else if query.source() == DrugSource::Drugsfda {
        "exact brand before generic; NDA/BLA before ANDA, then earliest approval"
    } else if query.source() == DrugSource::OpenfdaLabel {
        label_choice::RANKING
    } else if query.source() == DrugSource::Ema {
        "exact brand before generic, then earliest marketing authorisation; source search order among equals"
    } else {
        "exact brand before generic; source search order among equals"
    };
    let resolution = DrugNameResolution {
        input: query.input().clone(),
        basis: if candidates.first().is_some_and(|(rank, _)| {
            rank.0 == 0
                || (query.source() == DrugSource::OpenfdaLabel && rank.0 == label_choice::PREFIX)
        }) {
            DrugNameMatch::Brand
        } else {
            DrugNameMatch::Generic
        },
        ranking: ranking.into(),
        total: candidates.len() as u64,
        reason: mychem.map_or_else(
            || match query.source() {
                DrugSource::Drugsfda
                    if candidates
                        .first()
                        .is_some_and(|(rank, _)| rank.0 == SALT_OR_ESTER_RANK) =>
                {
                    Some(
                        "The selected application matched through a salt or ester form \
                         of the requested generic name."
                            .into(),
                    )
                }
                DrugSource::OpenfdaLabel => label_choice::reason(candidates),
                _ => None,
            },
            |choice| choice.reason.clone(),
        ),
        alternatives: candidates
            .iter()
            .skip(1)
            .take(5)
            .map(|(_, h)| Step {
                kind: StepKind::Disambiguate,
                args: vec![
                    "get".into(),
                    "drug".into(),
                    h.id.to_string().into(),
                    "--source".into(),
                    query.source().as_str().into(),
                ]
                .into(),
                options: Default::default(),
            })
            .collect(),
    };
    if annotate(&mut out.body, resolution)
        && mychem.is_some_and(|choice| choice.unsettled && choice.reason.is_some())
    {
        let at = if matches!(out.body, ReplyData::DrugCard { .. }) {
            biodata::text!("/result/header/name_resolution/reason")
        } else {
            biodata::text!("/result/identity/name_resolution/reason")
        };
        status::missing(&mut out, at, Source::Mychem, None);
    }
    carry(discovery, &mut out);
    out
}

/// Keep the lookup's problems and source reads on the record it chose.
pub(in crate::drug) fn carry(discovery: &Outcome, out: &mut Outcome) {
    out.drug_names.extend(discovery.drug_names.iter().cloned());
    out.problems.extend(discovery.problems.iter().cloned());
    for source in &discovery.sources {
        if let Some(existing) = out.sources.iter_mut().find(|s| s.source == source.source) {
            status::retain_source_state(existing, source);
            if existing.state == SourceState::Ok && source.source == Source::Mychem {
                existing.count = source.count.or(existing.count);
                existing.retrieved_count = source.retrieved_count.or(existing.retrieved_count);
            }
        } else {
            out.sources.push(source.clone());
        }
    }
}

/// Say partial, pointing at the name resolution's reason, when the opened record is not the
/// one the name asked for and no other record settles it.
pub(super) fn unsettled_reason(out: &mut Outcome) {
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    let at = if matches!(out.body, ReplyData::DrugCard { .. }) {
        biodata::text!("/result/header/name_resolution/reason")
    } else {
        biodata::text!("/result/identity/name_resolution/reason")
    };
    status::missing(out, at, Source::Mychem, None);
}

pub(in crate::drug) fn within<'a>(cx: &Ctx<'a>, budget: std::time::Duration) -> Ctx<'a> {
    cx.within(budget)
}

/// Track the time spent by nested source commands, which advance their own replay clocks.
#[expect(
    clippy::disallowed_methods,
    reason = "Times nested commands, which charge their own command clocks; it opens no leg (1038)"
)]
pub(in crate::drug) fn lookup_deadline<'a>(cx: &Ctx<'a>) -> biomcp_fetch::Deadline<'a> {
    cx.fetch.deadline(cx.budget)
}
