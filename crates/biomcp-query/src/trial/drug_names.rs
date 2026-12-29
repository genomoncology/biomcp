//! Substitute source-stated drug names without changing the caller's other filters.
use crate::{Ctx, Outcome, drug::search_names};
use biodata::Text;
use biomcp_types::{ResolvedSearch, SourceNotice, TrialSearch};

/// The registry request, and which typed terms it replaced.
pub(super) struct Expanded {
    pub query: ResolvedSearch<TrialSearch>,
    /// The typed terms, sent as typed after the registry refuses the resolver's names.
    pub typed: ResolvedSearch<TrialSearch>,
    pub inputs: Vec<Text>,
    pub failed: bool,
}

/// A page token already belongs to one registry query, so continuing never looks names up.
pub(super) fn expand<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    out: &mut Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Expanded {
    // An exact-term search, a page token's continuation and a disabled registry send the
    // terms as typed; every other request takes the resolver's terms below.
    let typed = search_names::typed_search(query.clone());
    let mut expanded = Expanded {
        query: typed.clone(),
        typed,
        inputs: Vec::new(),
        failed: false,
    };
    if query.exact_term()
        || query.next_page().is_some()
        || cx.fetch.disabled(query.source().source())
    {
        return expanded;
    }
    search_names::bounded(cx, deadline, |lookup| {
        let mut term = |input: &Text| {
            // The registry's own syntax holds no drug name, so nothing is looked up or left unread.
            if biomcp_types::is_registry_expression(input.as_str()) {
                return search_names::as_typed(input);
            }
            let resolved = search_names::resolve(
                cx,
                input,
                out,
                lookup,
                (fit, search_names::Corpus::Pubmed),
                search_names::Molecules::Added,
            );
            expanded.failed |= resolved.failed;
            if resolved.names.len() < 2 {
                return search_names::as_typed(input);
            }
            expanded.inputs.push(input.clone());
            search_names::alternatives(&resolved.names, input)
        };
        let text = query.query().map(&mut term);
        let interventions = query.intervention().iter().map(&mut term).collect();
        let keywords = query.keyword().iter().map(&mut term).collect();
        expanded.query = query.with_drug_terms(text, interventions, keywords);
    });
    expanded
}

/// ClinicalTrials.gov takes a bounded number of words per name.
fn fit(name: &str) -> Option<&'static str> {
    (!biomcp_adapters::ctgov::name_fits(name)).then_some("too long")
}

/// NCI search takes no name group, so its reply says the terms stayed as typed.
pub(super) fn literal_notices(query: &TrialSearch) -> Vec<SourceNotice> {
    if query.exact_term() {
        return Vec::new();
    }
    query
        .query()
        .into_iter()
        .chain(query.intervention())
        .chain(query.keyword())
        .map(|input| SourceNotice::DrugNameSearch {
            input: input.clone(),
            names: vec![input.clone()].into(),
            message: "NCI search does not expand drug names; searched the typed term.".into(),
        })
        .collect()
}
