//! Recover the current set from DailyMed after an openFDA index miss.
use super::{SOURCE, currency};
use crate::drug::{resolve::within, selected_as};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_adapters::dailymed::{self, Filter};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch};

/// Maximum number of other brand names listed in a shared-label notice.
const OTHER_BRANDS: usize = 10;

pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let listing = currency::current(&leg, filter);
    let rows = match listing {
        Ok(Some(rows)) => rows,
        Ok(None) | Err(_) => {
            let remaining = leg.command_remaining();
            drop(leg.finish());
            command.finish(remaining);
            currency::guide(discovery, currency::UNCHECKED);
            return None;
        }
    };
    let [current] = rows.as_slice() else {
        let remaining = leg.command_remaining();
        drop(leg.finish());
        command.finish(remaining);
        return None;
    };
    let (products, product_notice) = match dailymed::product_names(&leg, current.setid()) {
        Ok(names) if !leg.take_report().stale => (Some(names), None),
        Ok(_) | Err(_) => (
            None,
            Some("DailyMed product names could not be read for this set."),
        ),
    };
    let remaining = leg.command_remaining();
    drop(leg.finish());
    command.finish(remaining);
    let mut parts = match selected_as(&within(cx, remaining), queries, current.setid(), false) {
        Ok(parts) => parts,
        Err(error) => {
            currency::guide(
                discovery,
                format!("Could not read DailyMed's current set ({error})."),
            );
            return None;
        }
    };
    let asked = match filter {
        Filter::Name(name) => Some(name),
        Filter::Application(_) | Filter::Set(_) => None,
    };
    for part in &mut parts {
        let Some(header) = currency::identity(&mut part.body) else {
            currency::guide(
                discovery,
                format!(
                    "DailyMed lists current set {}, but openFDA did not supply its label.",
                    current.setid()
                ),
            );
            return None;
        };
        if let Filter::Application(id) = filter {
            let application =
                crate::next::checked(Text::new(&id.to_string()), SOURCE, &mut part.problems)?;
            header.application_numbers = vec![application].into();
        }
        let notice = apply_products(
            header,
            asked,
            products.as_deref(),
            Some(current.title()),
            &mut part.problems,
        );
        currency::guide(part, "DailyMed identifies this as the current label set.");
        if let Some(notice) = notice {
            currency::guide(part, notice);
        }
        if let Some(notice) = product_notice {
            currency::guide(part, notice);
        }
        currency::disclose(part, currency::Listing::Active(current.spl_version()));
    }
    Some(parts)
}

/// Name the label from DailyMed's published product names for the set, preferring the brand asked
/// for when the set publishes it, and return a notice naming any other brands the set covers.
pub(super) fn apply_products(
    header: &mut DrugHeader,
    asked: Option<&Text>,
    products: Option<&[Text]>,
    title: Option<&Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<String> {
    if let Some(products) = products.filter(|list| !list.is_empty()) {
        if let Some(matched) = asked.and_then(|asked| {
            products
                .iter()
                .find(|name| DrugNameMatch::same_identity(name.as_str(), asked.as_str()))
        }) {
            header.name = Some(matched.clone());
        } else if header.name.is_none() {
            header.name = products.first().cloned();
        }
        let others: Vec<&str> = products
            .iter()
            .filter(|name| {
                header.name.as_ref().is_none_or(|shown| {
                    !DrugNameMatch::same_identity(name.as_str(), shown.as_str())
                })
            })
            .map(Text::as_str)
            .collect();
        return shared_notice(&others);
    }
    if header.name.is_none()
        && let Some((name, _)) = title.and_then(|title| title.as_str().split_once(" ("))
    {
        header.name = crate::next::checked(Text::new(name), SOURCE, problems);
    }
    None
}

fn shared_notice(others: &[&str]) -> Option<String> {
    if others.is_empty() {
        return None;
    }
    let listed = others
        .iter()
        .take(OTHER_BRANDS)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    let names = match others.len().saturating_sub(OTHER_BRANDS) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    };
    Some(format!(
        "This label also covers {names}, which DailyMed lists under this set."
    ))
}
