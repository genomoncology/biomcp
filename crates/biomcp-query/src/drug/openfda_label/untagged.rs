//! Find the original packager's label when openFDA left its name tags empty (1568).
//!
//! Such a label has no brand, manufacturer or application number in openFDA, so neither a name
//! nor an application search finds it. Its own product data names the brand. That alone never
//! says whose label it is: DailyMed must list the set under the copies' application and publish
//! the brand there under the labeler code of the original packager that openFDA names on the
//! copies.
use super::{SOURCE, currency};
use crate::drug::label_choice::{candidate, disclose};
use crate::drug::resolve::{Rank, within};
use crate::drug::selected_as;
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_adapters::openfda_label as source;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch};

/// How many of the newest untagged sets DailyMed lists under the application are checked.
const CHECKED: usize = 3;

/// What the repackaged copies of one application state.
pub(in crate::drug) struct Copies<'a> {
    /// The brand as the copies publish it.
    pub(in crate::drug) brand: &'a Text,
    pub(in crate::drug) application: &'a Text,
    /// The original packager's product NDCs the copies name.
    pub(in crate::drug) makers: &'a [String],
    /// The newest copy's effective date, as a rank holds it.
    pub(in crate::drug) effective: u32,
}

/// The original packager's label with its read, or the untagged labels newer than the copy.
#[derive(Default)]
pub(in crate::drug) struct Untagged {
    pub(in crate::drug) confirmed: Option<((Rank, DrugHeader), Vec<Outcome>)>,
    pub(in crate::drug) newer: Vec<(Rank, DrugHeader)>,
}

pub(in crate::drug) fn find(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    copies: &Copies<'_>,
    discovery: &mut Outcome,
) -> Untagged {
    let brand = copies.brand;
    let labels = match untagged(&within(cx, deadline.remaining()), brand, discovery) {
        Ok(labels) => labels,
        Err(error) => {
            disclose(
                discovery,
                format!("Could not search openFDA's labels without name tags: {error}."),
            );
            return Untagged::default();
        }
    };
    if labels.is_empty() {
        return Untagged::default();
    }
    let confirmed = confirm(
        &within(cx, deadline.remaining()),
        &labels,
        copies,
        discovery,
    )
    .and_then(|(listed, at, products)| {
        let mut label = labels.get(at)?.clone();
        // Confirmed as the original packager's, under the copies' application.
        label.0.2 = 0;
        let matched = products
            .iter()
            .find(|name| DrugNameMatch::same_identity(name.as_str(), brand.as_str()));
        label.1.name = Some(matched.cloned().unwrap_or_else(|| brand.clone()));
        label.1.application_numbers = vec![copies.application.clone()].into();
        let read = read(
            &within(cx, deadline.remaining()),
            queries,
            &label.1,
            &products,
            listed.get(label.1.id.to_string().as_str()).copied()?,
            discovery,
        )?;
        let others: Vec<_> = labels
            .iter()
            .filter(|(_, header)| !listed.contains_key(&header.id.to_string()))
            .cloned()
            .collect();
        disclose(
            discovery,
            format!(
                "The brand search found repackaged copies. openFDA left the original packager's label without name tags; DailyMed lists set {} under {} and publishes its products under the original packager's labeler code that openFDA gives on the copies.",
                label.1.id, copies.application
            ),
        );
        if !others.is_empty() {
            disclose(
                discovery,
                format!(
                    "openFDA also holds labels without name tags that name this brand but that DailyMed does not list under {}, such as another product's or an archived label: {}.",
                    copies.application,
                    crate::drug::label_reason::sets(&others)
                ),
            );
        }
        Some((label, read))
    });
    let newer = if confirmed.is_some() {
        Vec::new()
    } else {
        labels
            .into_iter()
            .filter(|(rank, _)| rank.3.0 > copies.effective)
            .collect()
    };
    Untagged { confirmed, newer }
}

/// The untagged labels whose product data begins with the brand, newest first.
fn untagged(
    cx: &Ctx<'_>,
    brand: &Text,
    discovery: &mut Outcome,
) -> Result<Vec<(Rank, DrugHeader)>, RequestError> {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = source::search_untagged(&leg, brand);
    let remaining = leg.command_remaining();
    let attempt = status::source(SOURCE, leg.finish(), found.as_ref().err().copied());
    command.finish(remaining);
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.extend(attempt.notices);
    }
    let page = found?;
    discovery.problems.extend(page.problems);
    page.window
        .rows
        .iter()
        .map(|row| candidate(DrugNameMatch::Brand, row))
        .collect()
}

type Listed = std::collections::BTreeMap<String, u32>;

/// The application's current sets with their versions, the place of the newest untagged label
/// DailyMed confirms as the original packager's, and the product names DailyMed lists for it.
fn confirm(
    cx: &Ctx<'_>,
    labels: &[(Rank, DrugHeader)],
    copies: &Copies<'_>,
    discovery: &mut Outcome,
) -> Option<(Listed, usize, Vec<Text>)> {
    if copies.makers.is_empty() {
        return None;
    }
    let application = crate::next::checked(
        copies.application.as_str().parse::<DrugId>(),
        SOURCE,
        &mut discovery.problems,
    )?;
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&dailymed::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = (|| {
        let Some(rows) = currency::current(&leg, Filter::Application(&application))? else {
            return Ok(None);
        };
        let listed: Listed = rows
            .iter()
            .map(|row: &CurrentLabel| (row.setid().to_string(), row.spl_version()))
            .collect();
        let sets = labels
            .iter()
            .enumerate()
            .filter(|(_, (_, header))| listed.contains_key(&header.id.to_string()))
            .take(CHECKED);
        for (at, (_, header)) in sets {
            let packaged = dailymed::packaged_by(&leg, &header.id, copies.brand, copies.makers)?;
            if leg.take_report().stale {
                return Ok(None);
            }
            if let Some(products) = packaged {
                return Ok(Some((listed, Some((at, products)))));
            }
        }
        Ok::<_, RequestError>(Some((listed, None)))
    })();
    let remaining = leg.command_remaining();
    drop(leg.finish());
    command.finish(remaining);
    match found {
        Ok(Some((listed, found))) => found.map(|(at, products)| (listed, at, products)),
        Ok(None) | Err(_) => {
            disclose(
                discovery,
                "DailyMed could not be read to confirm the original packager.".to_owned(),
            );
            None
        }
    }
}

/// Read the confirmed set, giving its identity the name and application openFDA left out.
fn read(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    label: &DrugHeader,
    products: &[Text],
    version: u32,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let mut parts = crate::next::checked(
        selected_as(cx, queries, &label.id, false),
        SOURCE,
        &mut discovery.problems,
    )?;
    for part in &mut parts {
        let header = currency::identity(&mut part.body)?;
        header.application_numbers = label.application_numbers.clone();
        let notice = super::recovery::apply_products(
            header,
            label.name.as_ref(),
            Some(products),
            None,
            &mut part.problems,
        );
        if header.name.is_none() {
            header.name = label.name.clone();
        }
        if let Some(notice) = notice {
            currency::guide(part, notice);
        }
        currency::disclose(part, currency::Listing::Active(version));
    }
    Some(parts)
}
