//! Labels under one name that carry a section: the search for them, their order and how a
//! sentence describes them.
use super::label_choice;
use super::resolve::Rank;
use crate::{Ctx, status};
use biomcp_adapters::{NamePageError, Refusal, openfda_label as source};
use biomcp_types::{DrugGet, DrugHeader, Source, SourceNotice};

/// How many of the labels that carry the section are offered as next reads.
const OFFERED: usize = 5;
/// How many routes the carrying labels are counted by.
const ROUTES: usize = 5;

/// The labels under the name, matched as the lookup matched them, that carry the heading;
/// none when the search failed or refused a label. With the notices of the search.
pub(super) fn search(
    cx: &Ctx<'_>,
    query: &DrugGet,
    heading: &str,
    prefix: bool,
) -> (Option<Vec<(Rank, DrugHeader)>>, Vec<SourceNotice>) {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let input = query.input();
    let mut found = Vec::new();
    let read = source::search_names_carrying(&leg, input, heading).and_then(|pages| {
        let mut whole = true;
        for page in pages {
            whole &= page.window.refusals() == Refusal::None;
            for row in &page.window.rows {
                found.push(match row.exact_name_match(input) {
                    Some(matched) if !prefix => label_choice::candidate(matched, row)?,
                    None if prefix && row.brand_prefix(input) => {
                        label_choice::prefix_candidate(row)?
                    }
                    _ => continue,
                });
            }
        }
        Ok(whole)
    });
    let remaining = leg.command_remaining();
    let error = match &read {
        Err(NamePageError::Request(error)) => Some(*error),
        _ => None,
    };
    let attempt = status::source(Source::OpenfdaLabel, leg.finish(), error);
    command.finish(remaining);
    (matches!(read, Ok(true)).then_some(found), attempt.notices)
}

/// Put carrying named products first, then other carrying labels, up to `OFFERED` unique sets.
pub(super) fn ordered_headers<'a>(
    carrying_products: &[&'a DrugHeader],
    found: &'a [(Rank, DrugHeader)],
) -> Vec<&'a DrugHeader> {
    let mut ordered = Vec::with_capacity(OFFERED);
    let mut offered_ids = std::collections::BTreeSet::new();
    for &header in carrying_products {
        if ordered.len() >= OFFERED {
            break;
        }
        if offered_ids.insert(header.id.to_string()) {
            ordered.push(header);
        }
    }
    for (_, header) in found {
        if ordered.len() >= OFFERED {
            break;
        }
        if offered_ids.insert(header.id.to_string()) {
            ordered.push(header);
        }
    }
    ordered
}

/// Format one carrying product with its name, route (when stated) and set ID.
pub(super) fn product_summary(header: &DrugHeader) -> String {
    let name = header.name.as_ref().map_or("unnamed", |n| n.as_str());
    let routes: Vec<&str> = header.route.iter().map(|r| r.as_str()).collect();
    if routes.is_empty() {
        format!("{name} (set {})", header.id)
    } else {
        format!("{name} ({}, set {})", routes.join("/"), header.id)
    }
}

/// How many labels state each route, most first.
pub(super) fn routes(found: &[(Rank, DrugHeader)]) -> String {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for (_, header) in found {
        let stated: Vec<&str> = header.route.iter().map(|r| r.as_str()).collect();
        let route = if stated.is_empty() {
            "not stated".to_owned()
        } else {
            stated.join("/")
        };
        *counts.entry(route).or_default() += 1;
    }
    let mut counts: Vec<(String, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let more: usize = counts.iter().skip(ROUTES).map(|(_, count)| count).sum();
    let mut listed: Vec<String> = counts
        .into_iter()
        .take(ROUTES)
        .map(|(route, count)| format!("{route} {count}"))
        .collect();
    if more > 0 {
        listed.push(format!("other {more}"));
    }
    listed.join(", ")
}

/// Two labels of one application, such as a holder's and a repackager's copy, can differ because
/// one is older, so the reader gets both dates.
pub(super) fn same_application(
    usual: &(Rank, DrugHeader),
    this: &(Rank, DrugHeader),
) -> Option<String> {
    let number = this
        .1
        .application_numbers
        .iter()
        .find(|number| usual.1.application_numbers.contains(number))?;
    let date = |label: &(Rank, DrugHeader)| match label.0.3.0 {
        0 => "undated".to_owned(),
        date => format!("effective {}", super::label_reason::day(date)),
    };
    Some(format!(
        "Both are filed under {number}: this one is {}, the usual one {}.",
        date(this),
        date(usual)
    ))
}
