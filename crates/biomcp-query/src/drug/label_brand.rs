//! A brand no openFDA label carries, by name or by its own application, such as Glucophage,
//! reads the label chosen for the ingredient its Drugs@FDA application lists, and says so; it
//! is not absent.
use super::name_evidence::Evidence;
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::drugsfda;
use biomcp_types::{DrugGet, DrugNameMatch, DrugSection, DrugSource, ReplyData, Source, Status};

/// Outcome of reading a Drugs@FDA application's single active ingredient for an unlabelled brand.
pub(super) enum BrandRead {
    /// Opened the ingredient's openFDA label.
    Found(Vec<Outcome>),
    /// No openFDA label answered; carries the single active ingredient when Drugs@FDA states one.
    Absent { ingredient: Option<Text> },
}

/// Read the ingredient's label for a brand whose one Drugs@FDA application has no openFDA
/// label; label reads only. Only the application's products that carry the brand count, and
/// only when they agree on one single ingredient; a combination or anything else gives no
/// fallback. A failed application read is kept as evidence, so the reply says the lookup is
/// unfinished.
pub(super) fn read(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    application: &DrugId,
    evidence: &mut Evidence,
) -> BrandRead {
    let Some(query) = queries.first() else {
        return BrandRead::Absent { ingredient: None };
    };
    let typed = query.input();
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&drugsfda::SPEC, command.deadline())
        .fresh(cx.fresh);
    let page = drugsfda::get(&leg, application);
    let remaining = leg.command_remaining();
    let attempt = status::source(Source::Drugsfda, leg.finish(), page.as_ref().err().copied());
    command.finish(remaining);
    evidence.observe_sources([attempt], DrugSource::Drugsfda, false);
    let records = match page {
        Ok(page) => page.records,
        Err(error) => {
            evidence.local = evidence.local.or(status::local(error));
            return BrandRead::Absent { ingredient: None };
        }
    };
    let Some(ingredient) = single_ingredient(&records, typed) else {
        return BrandRead::Absent { ingredient: None };
    };
    if !query.sections().contains(&DrugSection::Label) {
        return BrandRead::Absent {
            ingredient: Some(ingredient),
        };
    }
    let Some(renamed) = queries
        .iter()
        .map(|q| {
            crate::next::checked(
                q.with_name(ingredient.clone()),
                Source::OpenfdaLabel,
                &mut evidence.problems,
            )
        })
        .collect::<Option<Vec<DrugGet>>>()
    else {
        return BrandRead::Absent {
            ingredient: Some(ingredient),
        };
    };
    let found = crate::drug::resolve::get_parts(cx, &renamed);
    if found.is_empty()
        || !found
            .iter()
            .all(|out| matches!(out.body, ReplyData::DrugLabel { body: Some(_), .. }))
    {
        for part in &found {
            evidence.observe(part, DrugSource::OpenfdaLabel, false);
        }
        return BrandRead::Absent {
            ingredient: Some(ingredient),
        };
    }
    let reason = format!(
        "No openFDA label carries the name {typed}, and none carries its Drugs@FDA application \
         {application}. That application lists {typed} with the ingredient {ingredient}, so this \
         is the label chosen for that ingredient, as `get drug \"{ingredient}\" label` gives; it \
         is not {typed}'s own label.",
    );
    BrandRead::Found(
        found
            .into_iter()
            .map(|out| explain(query, &reason, out))
            .collect(),
    )
}

/// The one ingredient every product carrying the brand lists, unless it is the brand itself.
fn single_ingredient(records: &[drugsfda::Application], typed: &Text) -> Option<Text> {
    let mut found: Option<Text> = None;
    for record in records {
        for product in record.products().iter() {
            if !product
                .brand_name
                .as_ref()
                .is_some_and(|brand| DrugNameMatch::same_identity(brand.as_str(), typed.as_str()))
            {
                continue;
            }
            let [ingredient] = product.active_ingredients.as_ref() else {
                return None;
            };
            let name = ingredient.name.clone()?;
            match &found {
                Some(seen) if !DrugNameMatch::same_identity(seen.as_str(), name.as_str()) => {
                    return None;
                }
                Some(_) => {}
                None => found = Some(name),
            }
        }
    }
    found.filter(|name| !DrugNameMatch::same_identity(name.as_str(), typed.as_str()))
}

/// Name the typed brand on the ingredient's label, say why it opened, and mark the reply
/// partial: the brand's own label is not in openFDA.
fn explain(query: &DrugGet, reason: &str, mut out: Outcome) -> Outcome {
    if let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
        && let Some(resolution) = body.identity.name_resolution.as_mut()
    {
        resolution.input = query.input().clone();
        resolution.basis = DrugNameMatch::Brand;
        resolution.reason = Some(match resolution.reason.take() {
            Some(chosen) => format!("{reason} Among its labels: {chosen}").into(),
            None => reason.into(),
        });
    }
    if out.status() == Status::Complete {
        status::item(&mut out, true, false, true);
    }
    status::missing(
        &mut out,
        biodata::text!("/result/identity/name_resolution/reason"),
        Source::Drugsfda,
        None,
    );
    out
}
