//! Search a widened label name group at the first step its names find a label.
use crate::{Ctx, Outcome, drug::search_names, drug::widen};
use biomcp_adapters::openfda_label::{NameGroup, NameStep, Search};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::DrugSearch;

pub(super) type Saved = widen::Saved<NameStep>;

/// How the names were searched, for the one notice.
const SEARCHED: &str = "one label query, exact names first";

pub(super) fn prepare<'a>(
    cx: &Ctx<'a>,
    query: &DrugSearch,
    deadline: &mut Deadline<'a>,
) -> Result<Option<Saved>, RequestError> {
    widen::prepare(cx, query, deadline, |names| groups(names, query).is_some())
}

/// These names narrowed by the search's label-field and application scope, plus the companion
/// untagged group when `--application-type` is active.
fn groups(
    names: &[biomcp_types::SearchName],
    query: &DrugSearch,
) -> Option<(NameGroup, Option<NameGroup>)> {
    let confirmed = NameGroup::new(
        names,
        biomcp_adapters::openfda_label::scope(query).as_deref(),
    )?;
    let untagged = match biomcp_adapters::openfda_label::untagged_scope(query) {
        Some(scope) => Some(NameGroup::new(names, Some(scope.as_str()))?),
        None => None,
    };
    Some((confirmed, untagged))
}

/// The typed name's own group, which the search falls back to and steps by.
pub(super) fn typed(query: &DrugSearch) -> Option<(NameGroup, Option<NameGroup>)> {
    let input = search_names::as_typed(query.query()?);
    groups(std::slice::from_ref(&input), query)
}

pub(super) fn search(leg: &biomcp_fetch::Leg<'_>, query: &DrugSearch, saved: &mut Saved) -> Search {
    let page = (query.limit(), query.offset());
    let (Some((typed, typed_untagged)), Some((group, untagged))) =
        (typed(query), groups(&saved.names, query))
    else {
        // Both were checked before the search, so only a damaged snapshot reaches this.
        return Search {
            page: Err(biomcp_fetch::CacheError::Snapshot.into()),
            free_text: None,
            confirmed_rows: 0,
            application_types: None,
        };
    };
    // The record's names decide every step, so each name of one drug finds the same labels;
    // the typed name alone does not choose the step (1420).
    let (result, step) = biomcp_adapters::openfda_label::search_expanded(
        leg,
        &group,
        untagged.as_ref(),
        page,
        saved.step,
    );
    saved.step = Some(step);
    if saved.names.len() < 2 || !search_names::rejected(result.page.as_ref().err()) {
        return result;
    }
    // The typed name alone is searched and kept for later pages, in place of the refused group.
    saved.reject(query);
    let (result, step) = biomcp_adapters::openfda_label::search_expanded(
        leg,
        &typed,
        typed_untagged.as_ref(),
        page,
        None,
    );
    saved.step = Some(step);
    result
}

/// Show the name selector searched and the one notice naming the names.
pub(super) fn finish(query: &DrugSearch, saved: Option<Saved>, out: &mut Outcome) {
    let Some(saved) = saved else { return };
    if saved.step == Some(NameStep::Names)
        && let Some((named, _)) = groups(&saved.names, query)
        && let Some(source) = out.sources.first_mut()
    {
        source.term = match named.term(NameStep::Names).parse() {
            Ok(term) => Some(term),
            // The selector was built from checked names, so only a local fault reaches this.
            Err(_) => {
                out.local = Some(biomcp_fetch::CacheError::Snapshot.into());
                None
            }
        };
    }
    widen::finish(query, saved, SEARCHED, out);
}
