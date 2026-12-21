//! Resolve once, retain evidence and keep native offset pages on the same spellings.
use crate::{
    Ctx, Outcome, drug::ingredients::IngredientScope, drug::search_names, source_snapshot, status,
};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    AdverseEventSearch, Paged, ReplyBody, ReplyData, Request, SearchName, Source, SourceNotice,
    StepKind,
};
use serde::{Deserialize, Serialize};

/// How every FAERS name search is sent and counted (1012).
pub(super) const COUNTS_ONCE: &str = "one FAERS query, so a report naming several counts once";
/// Disclosure for a single-ingredient FAERS search: openFDA phrase matching on generic_name
/// also matches combination products containing that ingredient.
const COUNTS_COMBINATIONS: &str = "counts combination products containing this ingredient";

#[derive(Serialize, Deserialize)]
struct Saved {
    names: Vec<SearchName>,
    sources: Vec<biomcp_types::SourceOutcome>,
    problems: Vec<biomcp_types::Problem>,
    /// Why a typed name stayed as typed, for the one notice on FAERS.
    #[serde(default)]
    unsettled: Vec<String>,
    /// Each stated name left out with its short reason, for the same notice.
    #[serde(default)]
    left_out: Vec<String>,
    /// FAERS refused the query holding the other names, so only the typed names were searched.
    #[serde(default)]
    rejected: bool,
    /// A name lookup failed and no later source gave names, so the count may miss records.
    #[serde(default)]
    unfinished: bool,
    /// What the name lookup established about the searched drug's active-ingredient set.
    #[serde(default)]
    scope: IngredientScope,
}

pub(super) fn search<'a>(
    cx: &Ctx<'a>,
    query: &AdverseEventSearch,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let mut out = status::empty(biomcp_types::AdverseEventPage::into_reply(
        query.with_reported_drug_role(),
        None,
    ));
    let result = prepare(cx, query, deadline, &mut out);
    match result {
        Ok(Some((mut saved, sent))) => match query.with_literal_drugs(&saved.names) {
            Ok(native) => {
                let mut result = super::search(cx, &native, &sent, *deadline);
                typed_only(cx, query, (&sent, *deadline), &mut saved, &mut result);
                status::search_for(&mut result, &[Source::Faers]);
                disclose(query, &saved, &mut result);
                result.sources.extend(saved.sources);
                result.problems.extend(saved.problems);
                result.publish_error = out.publish_error;
                out = result;
            }
            Err(_) => out.local = Some(biomcp_fetch::CacheError::Snapshot.into()),
        },
        Ok(None) => {
            out.body = ReplyData::PoolError { mismatch: false };
            restart(query, &mut out);
        }
        Err(error) => out.local = Some(error),
    }
    out
}

/// The caller's own names, which every FAERS search keeps.
fn typed(query: &AdverseEventSearch) -> Vec<SearchName> {
    query
        .text()
        .into_iter()
        .chain(query.drug())
        .map(search_names::as_typed)
        .collect()
}

/// When FAERS refuses the widened request, search the typed names alone and say so.
fn typed_only<'a>(
    cx: &Ctx<'a>,
    query: &AdverseEventSearch,
    (sent, deadline): (&AdverseEventSearch, Deadline<'a>),
    saved: &mut Saved,
    result: &mut Outcome,
) {
    let typed = typed(query);
    if saved.names.len() <= typed.len() || !search_names::refused(result, Source::Faers) {
        return;
    }
    let native = match query.with_literal_drugs(&typed) {
        Ok(native) => native,
        // The typed names alone formed the caller's valid query, so this is a local fault.
        Err(_) => {
            result.local = Some(biomcp_fetch::CacheError::Snapshot.into());
            return;
        }
    };
    *result = super::search(cx, &native, sent, deadline);
    saved.names = typed;
    saved.rejected = true;
}

fn prepare<'a>(
    cx: &Ctx<'a>,
    query: &AdverseEventSearch,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<(Saved, AdverseEventSearch)>, RequestError> {
    let key = source_snapshot::key("faers-drug-names", &query.restart())?;
    if let Some(token) = query.name_snapshot() {
        return Ok(source_snapshot::read(cx, &key, token.as_str(), *deadline)?
            .map(|saved| (saved, query.clone())));
    }
    let saved = resolve(cx, query, deadline);
    let admitted: Vec<_> = saved
        .sources
        .iter()
        .filter(|source| source.state != biomcp_types::SourceState::Skipped)
        .cloned()
        .collect();
    let token = crate::publish::keep(
        source_snapshot::write(cx, &key, &saved, &admitted, *deadline),
        out,
    )?;
    let sent = token.map_or_else(|| query.clone(), |token| query.with_name_snapshot(token));
    Ok(Some((saved, sent)))
}

fn resolve<'a>(cx: &Ctx<'a>, query: &AdverseEventSearch, deadline: &mut Deadline<'a>) -> Saved {
    let found = search_names::gather(
        cx,
        deadline,
        query.text().into_iter().chain(query.drug()),
        typed(query),
        |names| query.with_literal_drugs(names).is_ok(),
    );
    Saved {
        names: found.names,
        sources: found.sources,
        problems: found.problems,
        unsettled: found.unsettled,
        left_out: found.left_out,
        rejected: false,
        unfinished: found.failed,
        scope: found.scope,
    }
}

/// One notice on FAERS names every name searched and why any other was not.
fn disclose(query: &AdverseEventSearch, saved: &Saved, out: &mut Outcome) {
    let Some(input) = query.text().into_iter().chain(query.drug()).next() else {
        return;
    };
    let unfinished = saved.unfinished;
    let silent_scope = saved.scope == IngredientScope::Unknown;
    // The query and native expression already identify one unchanged name.
    if silent_scope
        && saved.names.len() == 1
        && !saved.rejected
        && !unfinished
        && saved.unsettled.is_empty()
        && saved.left_out.is_empty()
    {
        return;
    }
    let widened = saved.names.len() > typed(query).len();
    let mut message = disclosure_message(saved, widened);
    if saved.rejected && unfinished {
        message.push_str("; ");
        message.push_str(search_names::UNFINISHED);
    }
    if let Some((index, source)) = out
        .sources
        .iter_mut()
        .enumerate()
        .find(|(_, source)| source.source == Source::Faers)
    {
        let notice = source.notices.len();
        source.notices.push(SourceNotice::DrugNameSearch {
            input: input.clone(),
            names: SearchName::texts(&saved.names).into(),
            message: message.into(),
        });
        if unfinished {
            search_names::unfinished(out, Source::Faers, index, notice);
        }
    }
}

fn disclosure_message(saved: &Saved, widened: bool) -> String {
    match &saved.scope {
        IngredientScope::Combination(ingredients) => {
            let label = IngredientScope::combination_label(ingredients);
            if !widened && !saved.rejected && saved.unsettled.is_empty() {
                let mut parts = vec![format!("{label}; typed only")];
                parts.extend(saved.left_out.iter().cloned());
                parts.join("; ")
            } else {
                let searched = format!("{label}; {COUNTS_ONCE}");
                let compact = search_names::compact(
                    &searched,
                    (widened, saved.rejected),
                    &saved.unsettled,
                    &saved.left_out,
                );
                if saved.rejected {
                    format!("{label}; {compact}")
                } else {
                    compact
                }
            }
        }
        IngredientScope::Single => {
            let searched = format!("{COUNTS_ONCE}; {COUNTS_COMBINATIONS}");
            let mut body = search_names::compact(
                &searched,
                (widened, saved.rejected),
                &saved.unsettled,
                &saved.left_out,
            );
            if !body.contains(COUNTS_COMBINATIONS) {
                if !body.is_empty() {
                    body.push_str("; ");
                }
                body.push_str(COUNTS_COMBINATIONS);
            }
            body
        }
        IngredientScope::Unestablished => {
            let fallback = ["ingredient set not established".to_owned()];
            let unsettled = if saved.unsettled.is_empty() {
                fallback.as_slice()
            } else {
                saved.unsettled.as_slice()
            };
            search_names::compact(
                COUNTS_ONCE,
                (widened, saved.rejected),
                unsettled,
                &saved.left_out,
            )
        }
        IngredientScope::Unknown => search_names::compact(
            COUNTS_ONCE,
            (widened, saved.rejected),
            &saved.unsettled,
            &saved.left_out,
        ),
    }
}

fn restart(query: &AdverseEventSearch, out: &mut Outcome) {
    out.next.push(crate::next::Step::run(
        StepKind::Restart,
        &[Source::Faers],
        Request::SearchAdverseEvent(query.restart()),
        false,
    ));
}
