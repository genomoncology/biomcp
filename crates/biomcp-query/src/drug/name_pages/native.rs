//! Read the native name selectors and gather candidates for drug identity resolution.
use crate::drug::resolve::{Rank, carry, lookup_deadline, within};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::{NamePageError, purple_book::CberProduct};
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSearch, DrugSection, Reason, ReplyBody, SourceState,
    SourceStatus,
};
use std::cmp::Reverse;

/// The rank of a source without label packagers or effective dates.
pub(super) fn plain(name: u8, tier: u8, key: String) -> Rank {
    (name, tier, 0, Reverse(0), key)
}
pub(super) struct NativePage<C> {
    pub(super) candidates: Vec<C>,
    pub(super) next_offset: Option<u32>,
    pub(super) problems: Vec<biomcp_types::Problem>,
    pub(super) refusals: biomcp_adapters::Refusal,
}
pub(super) fn native_names<C>(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    spec: &'static biomcp_fetch::SourceSpec,
    mut read: impl FnMut(&biomcp_fetch::Leg<'_>, u32) -> Result<NativePage<C>, NamePageError>,
) -> (Outcome, Vec<C>) {
    let mut out = status::empty(biomcp_types::DrugPage::into_reply(query.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let mut candidates = Vec::new();
    let mut offset = 0;
    let failure = loop {
        match read(&leg, offset) {
            Ok(page) => {
                out.include_refusals(page.refusals);
                out.problems.extend(page.problems);
                candidates.extend(page.candidates);
                let Some(next) = page.next_offset else {
                    break None;
                };
                if next <= offset {
                    break Some(NamePageError::Request(
                        biomcp_fetch::InputError::Serialization.into(),
                    ));
                }
                offset = next;
            }
            Err(failure) => break Some(failure),
        }
    };
    let error = match failure {
        Some(NamePageError::Request(error)) => Some(error),
        _ => None,
    };
    out.local = error.and_then(status::local);
    let remaining = leg.command_remaining();
    let mut source = status::source(query.source().source(), leg.finish(), error);
    if let Some(NamePageError::Gap(message)) = failure {
        source.set_status(SourceStatus::Failed(Some(Reason::Unavailable)));
        source.guide(message);
    }
    out.sources.push(source);
    status::search(&mut out);
    command.finish(remaining);
    (out, candidates)
}
/// Drugs@FDA and openFDA label name lookups read every page on purpose, unlike MyChem's
/// 250-row cap: the ranking (NDA/BLA before ANDA, then earliest approval; labels by the label
/// rule) needs the whole set, so a lookup answers whole or fails, never partly. Product
/// matches are read first; openFDA's own brand and generic fields are read only when products
/// yield no match.
pub(in crate::drug::resolve) fn fda(
    cx: &Ctx<'_>,
    name: &Text,
    query: &DrugSearch,
    approvals: bool,
) -> (Outcome, Vec<(Rank, DrugHeader)>) {
    native_names(cx, query, &biomcp_adapters::drugsfda::SPEC, |leg, _| {
        let mut first = fda_pass(leg, name, approvals, false)?;
        if !first.candidates.is_empty() {
            return Ok(first);
        }
        let fallback = fda_pass(leg, name, approvals, true)?;
        first.refusals.include(fallback.refusals);
        first.problems.extend(fallback.problems);
        first.candidates = fallback.candidates;
        Ok(first)
    })
}

fn fda_pass(
    leg: &biomcp_fetch::Leg<'_>,
    name: &Text,
    approvals: bool,
    openfda: bool,
) -> Result<NativePage<(Rank, DrugHeader)>, NamePageError> {
    let mut pages = biomcp_adapters::drugsfda::NamePages::default();
    let mut out = NativePage {
        candidates: Vec::new(),
        next_offset: None,
        problems: Vec::new(),
        refusals: biomcp_adapters::Refusal::None,
    };
    let mut offset = 0u32;
    loop {
        let page = if openfda {
            biomcp_adapters::drugsfda::search_openfda_names(leg, name, 50, offset)?
        } else {
            biomcp_adapters::drugsfda::search_names(leg, name, 50, offset)?
        };
        if let Some(message) = pages.agree(&page) {
            return Err(NamePageError::Gap(message));
        }
        out.refusals.include(page.refusals);
        out.problems.extend(page.problems);
        out.candidates.extend(page.records.iter().filter_map(|row| {
            let (rank, app, from_openfda, date) = if approvals {
                row.approval_name_rank(name.as_str())
            } else {
                row.name_rank(name.as_str())
            }?;
            if !openfda && from_openfda != 0 {
                return None;
            }
            let date = date.unwrap_or_else(|| "9999".into());
            Some(((rank, app, from_openfda, Reverse(0), date), row.header()))
        }));
        let next = offset + page.records.len() as u32;
        if next <= offset || u64::from(next) >= page.total {
            break;
        }
        offset = next;
    }
    Ok(out)
}
pub(in crate::drug::resolve) fn label(
    cx: &Ctx<'_>,
    get: &DrugGet,
    query: &DrugSearch,
    product: Option<CberProduct>,
) -> (Outcome, Vec<(Rank, DrugHeader)>) {
    let (out, mut candidates) = native_names(
        cx,
        query,
        &biomcp_adapters::openfda_label::SPEC,
        |leg, _| {
            let mut out = NativePage {
                candidates: Vec::new(),
                next_offset: None,
                problems: Vec::new(),
                refusals: biomcp_adapters::Refusal::None,
            };
            // Only a label read falls back to brand prefixes; a name lookup for other
            // sources' evidence keeps whole names.
            let label_read = get.sections().contains(&DrugSection::Label);
            let mut prefixed = Vec::new();
            for page in biomcp_adapters::openfda_label::search_names(leg, get.input())? {
                out.refusals.include(page.window.refusals());
                out.problems.extend(page.problems);
                for row in &page.window.rows {
                    if let Some(matched) = row.exact_name_match(get.input()) {
                        out.candidates
                            .push(crate::drug::label_choice::candidate(matched, row)?);
                    } else if label_read && row.brand_prefix(get.input()) {
                        prefixed.push(crate::drug::label_choice::prefix_candidate(row)?);
                    }
                }
            }
            if out.candidates.is_empty()
                && out.refusals == biomcp_adapters::Refusal::None
                && let Some(product) =
                    product.filter(|p| !p.brand().is_empty() && !p.proper().is_empty())
            {
                let page = biomcp_adapters::openfda_label::search_product(
                    leg,
                    product.brand(),
                    product.proper(),
                )?;
                out.refusals.include(page.window.refusals());
                out.problems.extend(page.problems);
                let matched = if DrugNameMatch::same_identity(product.brand(), get.input().as_str())
                {
                    DrugNameMatch::Brand
                } else {
                    DrugNameMatch::Generic
                };
                for row in &page.window.rows {
                    out.candidates
                        .push(crate::drug::label_choice::candidate(matched, row)?);
                }
            }
            // A brand no label carries whole, such as Wellbutrin, falls back to the brands
            // that begin with it (WELLBUTRIN XL, WELLBUTRIN SR); the reply says so.
            if out.candidates.is_empty() {
                out.candidates = prefixed;
            }
            Ok(out)
        },
    );
    crate::drug::label_choice::generic_name(&mut candidates);
    (out, candidates)
}

pub(in crate::drug::resolve) fn chembl(
    cx: &Ctx<'_>,
    get: &DrugGet,
    query: &DrugSearch,
) -> (Outcome, Vec<(Rank, DrugHeader)>) {
    let deadline = lookup_deadline(cx);
    let mut all = Vec::new();
    let mut outcome = status::empty(biomcp_types::DrugPage::into_reply(query.clone(), None));
    for selector in [
        biomcp_types::DrugNameSelector::Preferred,
        biomcp_types::DrugNameSelector::Synonym,
    ] {
        let mut refused_identity = false;
        let mut substance = false;
        let (mut out, candidates) = native_names(
            &within(cx, deadline.remaining()),
            query,
            &biomcp_adapters::chembl::SPEC,
            |leg, offset| {
                let (page, _) = biomcp_adapters::chembl::search(
                    leg,
                    get.input().as_str(),
                    selector,
                    50,
                    offset,
                )?;
                let next_offset = page.window.next_offset();
                let refusals = page.window.refusals();
                // A missing molecule makes the candidate set incomplete. Child field refusals
                // leave the molecule in the page and are already reported as problems.
                refused_identity |= page.window.rows.len() < page.window.received() as usize;
                let mut problems = page.problems;
                let mut candidates = Vec::new();
                for row in &page.window.rows {
                    substance |= row.substance_synonym(get.input().as_str());
                    if let Some(matched) = row.name_match(get.input().as_str()) {
                        let header =
                            biomcp_adapters::chembl::molecule_header(row).map_err(|_| {
                                biomcp_fetch::RequestError::from(
                                    biomcp_fetch::InputError::Serialization,
                                )
                            })?;
                        problems.extend(header.problems);
                        substance |= header.value.name.as_ref().is_some_and(|name| {
                            DrugNameMatch::same_identity(name.as_str(), get.input().as_str())
                        });
                        let rank = u8::from(matched == DrugNameMatch::Generic);
                        candidates.push((plain(rank, 0, String::new()), header.value));
                    }
                }
                Ok(NativePage {
                    candidates,
                    next_offset,
                    problems,
                    refusals,
                })
            },
        );
        if refused_identity
            && let Some(source) = out.sources.first_mut()
            && matches!(source.state, SourceState::Ok | SourceState::Stale)
        {
            source.set_status(SourceStatus::Failed(Some(Reason::BadReply)));
        }
        let failed = out
            .sources
            .iter()
            .any(|s| !matches!(s.state, SourceState::Ok | SourceState::Stale));
        let dropped = out.dropped;
        outcome.dropped |= dropped;
        outcome.local = outcome.local.or(out.local);
        carry(&out, &mut outcome);
        if dropped || failed {
            return (outcome, Vec::new());
        }
        if substance && candidates.len() == 1 {
            outcome.drug_names.push(crate::drug::Name::own(get.input()));
        }
        all.extend(candidates);
        // An ingredient retry has one preferred name. Only the typed name also
        // needs ChEMBL's synonym selector.
        if query.exact_term() {
            break;
        }
    }
    (outcome, all)
}
