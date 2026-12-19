//! A widened name group searched at the step its typed name selects, with exact-name hits in
//! any letter case first and the step kept on later pages.
use super::{ScopedPage, Search, candidates, names, split_page, with_untagged};
use crate::openfda_label::literal;
use biomcp_fetch::{Leg, RequestError};
use serde::{Deserialize, Serialize};

/// BioMCP's own bound on one native label request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Which discovery step a widened search pages, chosen on its first page as the typed name's
/// literal search would choose it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NameStep {
    /// Brand and generic names: exact hits in any letter case, then word hits.
    Names,
    /// The label's Indications and Usage text.
    Indication,
    /// Any label text.
    Text,
}

/// The native selectors for one group of names, each name a literal term.
#[derive(Debug)]
pub struct NameGroup {
    exact: String,
    words: String,
    indication: String,
    text: String,
}

impl NameGroup {
    /// The selectors for these names, narrowed by a search's scope; `None` when the longest
    /// request would pass the bound. One name gives the same requests as its literal search.
    pub fn new(names: &[biomcp_types::SearchName], scope: Option<&str>) -> Option<Self> {
        if names.is_empty() {
            return None;
        }
        let scoped = |selector: String| match scope {
            Some(scope) => format!("({selector}) AND {scope}"),
            None => selector,
        };
        let join = |each: fn(&str) -> String| {
            names
                .iter()
                .map(|name| each(name.as_str()))
                .collect::<Vec<_>>()
                .join(" OR ")
        };
        let group = Self {
            exact: scoped(join(names::exact)),
            words: scoped(join(words)),
            indication: scoped(join(|name| {
                format!("indications_and_usage:{}", literal(name))
            })),
            text: scoped(join(literal)),
        };
        // The word-only request holds both name selectors, so it is the longest one sent.
        let longest = group.exact.len() + group.words.len() + "() AND NOT ()".len();
        (longest <= NAME_QUERY_MAX_BYTES).then_some(group)
    }

    /// The selector a reply shows for the step searched.
    pub fn term(&self, step: NameStep) -> &str {
        match step {
            NameStep::Names => &self.words,
            NameStep::Indication => &self.indication,
            NameStep::Text => &self.text,
        }
    }

    fn page(
        &self,
        leg: &Leg<'_>,
        step: NameStep,
        limit: u32,
        offset: u32,
    ) -> Result<super::Page, RequestError> {
        match step {
            NameStep::Names => names::union(leg, &self.exact, &self.words, limit, offset),
            NameStep::Indication => candidates(leg, &self.indication, limit, offset),
            NameStep::Text => candidates(leg, &self.text, limit, offset),
        }
    }
}

fn words(name: &str) -> String {
    let name = literal(name);
    format!("openfda.brand_name:{name} OR openfda.generic_name:{name}")
}

/// Search one bounded name group in one native request per step; never combine per-name totals.
/// The first page takes the first step at which the group finds a label: its names, then
/// indication text, then any label text. The group is one drug's names, so no one name of it
/// decides the step (1420).
pub fn search_expanded(
    leg: &Leg<'_>,
    group: &NameGroup,
    untagged: Option<&NameGroup>,
    (limit, offset): (u32, u32),
    selected: Option<NameStep>,
) -> (Search, NameStep) {
    let step_page = |step: NameStep| match untagged {
        Some(untagged) => with_untagged(
            limit,
            offset,
            |l, o| group.page(leg, step, l, o),
            |l, o| untagged.page(leg, step, l, o),
        ),
        None => group
            .page(leg, step, limit, offset)
            .map(ScopedPage::confirmed),
    };
    let found = |step: NameStep, found: Result<ScopedPage, RequestError>| {
        let (page, confirmed_rows, application_types) = split_page(leg, found);
        if step == NameStep::Names {
            return (
                Search {
                    page,
                    free_text: None,
                    confirmed_rows,
                    application_types,
                },
                step,
            );
        }
        let search = match group.term(step).parse() {
            Ok(term) => Search {
                page,
                free_text: Some(term),
                confirmed_rows,
                application_types,
            },
            Err(_) => Search {
                page: Err(biomcp_fetch::bad_reply(
                    biomcp_types::Source::OpenfdaLabel,
                    Some(200),
                )),
                free_text: None,
                confirmed_rows: 0,
                application_types: None,
            },
        };
        (search, step)
    };
    if let Some(step) = selected {
        return found(step, step_page(step));
    }
    let page = step_page(NameStep::Names);
    let names_found = match &page {
        Err(_) => return found(NameStep::Names, page),
        Ok(found) => found.page.window.total().is_some_and(|total| total > 0),
    };
    if names_found {
        return found(NameStep::Names, page);
    }
    let page = step_page(NameStep::Indication);
    let settled = match &page {
        Err(_) => true,
        Ok(found) => found.page.window.total().is_some_and(|total| total > 0),
    };
    if settled {
        return found(NameStep::Indication, page);
    }
    found(NameStep::Text, step_page(NameStep::Text))
}
