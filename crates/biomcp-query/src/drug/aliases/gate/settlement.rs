//! Read product evidence once. A retry carries that evidence even when no
//! ingredient opened a record. Only the caller decides what the reply may say.
use super::super::{
    alias_lookup::{self, Retry, Stated},
    name_evidence::Evidence,
};
use super::{
    Basis, Name,
    identity::{self, Identity},
};
use crate::drug::{
    resolve::{self, lookup_deadline, within},
    search_names::salt_base,
};
use crate::{Ctx, status};
use biodata::Text;
use biomcp_adapters::ndc;
use biomcp_types::{DrugSource, Source, SourceState};

fn directory(cx: &Ctx<'_>, input: &Text, evidence: &mut Evidence) -> Name {
    let mut name = Name {
        basis: Basis::Unavailable,
        ..Name::own(input)
    };
    if cx.fetch.disabled(Source::Ndc)
        || (cx.fetch.disabled(Source::Mychem) && cx.fetch.disabled(Source::OpenfdaLabel))
    {
        return name;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&ndc::SPEC, command.deadline()).fresh(cx.fresh);
    let result = ndc::listing(&leg, input);
    let remaining = leg.command_remaining();
    let error = result.as_ref().err().copied();
    let row = status::source(Source::Ndc, leg.finish(), error);
    let current = row.state == SourceState::Ok;
    evidence.sources.push(row);

    command.finish(remaining);
    let listing = match result {
        Ok(listing) => listing,
        Err(err) => {
            evidence.local = evidence.local.or(status::local(err));
            return name;
        }
    };
    if !current {
        return name;
    }
    // Compare formulations by substance. Keep the full name of the
    // first formulation for the lookup, including its salt.
    let mut unique = std::collections::BTreeSet::new();
    let mut sets = listing.ingredient_sets();
    identity::align_names(&mut sets);
    sets.retain_mut(|set| {
        let mut seen = std::collections::BTreeSet::new();
        set.retain(|part| seen.insert(salt_base(part).unwrap_or(part).to_owned()));
        unique.insert(resolve::molecules(set.iter().cloned()))
    });
    if listing.vaccine() {
        name.basis = Basis::Description;
        name.ingredients.extend(listing.description());
    } else if sets.len() > 1 {
        name.basis = Basis::Line;
        name.ingredients = resolve::molecules(sets.into_iter().flatten());
    } else if !listing.matched() && !sets.is_empty() {
        name.basis = Basis::Missing;
        name.ingredients = sets.pop().unwrap_or_default();
    } else if listing.truncated || listing.matched() && sets.is_empty() {
        name.basis = Basis::Incomplete;
        name.ingredients = sets.pop().unwrap_or_default();
        if name.ingredients.is_empty() {
            name.ingredients = std::mem::take(&mut evidence.components);
        }
        if name.ingredients.is_empty() {
            name.ingredients.extend(listing.description());
        }
    } else if let Some(names) = sets.pop() {
        name.basis = Basis::Current;
        name.ingredients = names;
    } else {
        name.basis = Basis::Missing;
    }
    name
}

/// An approval or synonym can suggest what to ask. Neither establishes
/// that this is the current product. Never replace a product line by one row.
fn product(cx: &Ctx<'_>, input: &Text, evidence: &mut Evidence) -> Name {
    let mut name = directory(cx, input, evidence);
    if !name.ingredients.is_empty()
        || (cx.fetch.disabled(Source::Mychem) && cx.fetch.disabled(Source::OpenfdaLabel))
    {
        return name;
    }
    if name.basis == Basis::Unavailable && !evidence.components.is_empty() {
        name.ingredients = std::mem::take(&mut evidence.components);
        return name;
    }
    if !cx.fetch.disabled(Source::Drugsfda) {
        let (parts, row) = evidence
            .approval
            .take()
            .unwrap_or_else(|| resolve::brand(cx, input));
        evidence.sources.push(row);
        if let Some(parts) = parts {
            name.ingredients = parts.into_iter().map(|n| n.to_lowercase()).collect();
            return name;
        }
    }
    name.ingredients = std::mem::take(&mut evidence.components);
    name
}

/// Ask exactly as for an existing record first. Only an unanswered name
/// can trigger a new lookup under an ingredient.
pub(in crate::drug::aliases) fn retry<T>(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    retry: Retry<'_>,
    mut attempt: impl FnMut(Option<&Stated>, &Text, &mut Evidence) -> Option<T>,
) -> (Option<T>, Option<Stated>, Evidence) {
    let deadline = lookup_deadline(cx);
    // When DDInter has a family, a direct form takes precedence over a
    // vocabulary synonym of its parent. Otherwise retain the original hit.
    let mut local = if matches!(retry, Retry::Interaction) {
        identity::local(cx, input.as_str(), &[])
    } else {
        Identity::Missing
    };
    let family = match &local {
        Identity::Found(record) => record.name.contains('(') || !record.others.is_empty(),
        Identity::Choices(_) => true,
        _ => false,
    };
    let (original, stated, mut evidence) = if family {
        (None, None, Evidence::default())
    } else {
        alias_lookup::stated_aliases(cx, input, selected, retry, &mut attempt)
    };
    let cx = &within(cx, deadline.remaining());
    if original.is_none() && matches!(retry, Retry::Interaction) && !evidence.lookup_failed() {
        if matches!(local, Identity::Missing) && !evidence.vocabulary.is_empty() {
            local = identity::local(cx, input.as_str(), &evidence.vocabulary);
        }
        let part = input.to_string();
        let mut name = Name::new(input, Basis::Current, vec![part.clone()]);
        match local {
            Identity::Choices(rows) => {
                name.choices.insert(part, rows);
                evidence.name = Some(name);
                return (None, None, evidence);
            }
            Identity::Found(record) if !record.name.eq_ignore_ascii_case(input.as_str()) => {
                if let Some(term) = crate::next::checked(
                    Text::new(&record.name),
                    selected.source(),
                    &mut evidence.problems,
                ) && let Some(found) = attempt(None, &term, &mut evidence)
                {
                    name.resolved.insert(part, record);
                    name.asked = Some(term);
                    evidence.name = Some(name);
                    return (Some(found), None, evidence);
                }
            }
            _ => (),
        }
    }
    let substance = evidence.substance && !evidence.product_line && evidence.components.len() < 2;
    let mut name = Name::settle(input, substance, original.is_some(), || {
        product(cx, input, &mut evidence)
    });
    if original.is_some() || name.basis == Basis::Own {
        name.resolve_parts(cx, selected, &evidence.vocabulary);
        evidence.name = Some(name);
        return (original, stated, evidence);
    }
    if name.ingredients.is_empty()
        && let Some(stated) = stated.as_ref().filter(|r| !r.ambiguous && r.literal(input))
    {
        name.ingredients
            .extend(stated.own.first().map(|s| s.to_lowercase()));
    }
    if name.unknown() && stated.is_some() {
        // Keep the original source's candidate notice and search.
        evidence.name = Some(Name::own(input));
        return (original, stated, evidence);
    }
    name.resolve_parts(cx, selected, &evidence.vocabulary);
    let found = ingredient(cx, input, selected, &mut name, &mut evidence, &mut attempt);
    name.failed |= evidence.lookup_failed();
    evidence.name = Some(name);
    (found, None, evidence)
}

pub(super) fn identify(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    evidence: &mut Evidence,
) -> Name {
    if selected == DrugSource::Ddinter
        && let Identity::Found(record) = identity::local(cx, input.as_str(), &[])
        && record.name.eq_ignore_ascii_case(input.as_str())
    {
        return Name::own(input);
    }
    // A hidden eEML match bypasses the ordinary alias lookup. It supplies no
    // visible heading, so check the vocabulary before considering products.
    if selected == DrugSource::WhoEml && !cx.fetch.disabled(Source::Mychem) {
        let read = crate::drug::resolver::phrase_read(cx, input);
        evidence.sources.push(read.parent);
        match read.result {
            Ok(page) if page.value.named() => return Name::own(input),
            Ok(page) => evidence.problems.extend(page.problems),
            Err(error) => evidence.local = status::local(error),
        }
    }
    // The ordinary MyChem get has already checked products and approvals.
    let mut name = if selected == DrugSource::Mychem {
        directory(cx, input, evidence)
    } else {
        product(cx, input, evidence)
    };
    name.resolve_parts(cx, selected, &evidence.vocabulary);
    name
}

fn ingredient<T>(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    name: &mut Name,
    evidence: &mut Evidence,
    attempt: &mut impl FnMut(Option<&Stated>, &Text, &mut Evidence) -> Option<T>,
) -> Option<T> {
    let mut found = None;
    if name.basis != Basis::Line
        && let Some(full) = name.ingredients.first().cloned()
        && !name.choices.contains_key(&full)
    {
        let mut ask = |text: &str, evidence: &mut Evidence| {
            let term =
                crate::next::checked(Text::new(text), selected.source(), &mut evidence.problems)?;
            name.asked = Some(term.clone());
            if term.as_str().eq_ignore_ascii_case(input.as_str()) {
                return None;
            }
            attempt(None, &term, evidence)
        };
        let resolved = name.resolved.get(&full);
        let term = resolved.map_or_else(|| full.clone(), |r| r.name.to_lowercase());
        found = ask(&term, evidence);
        if found.is_none() && selected == DrugSource::Ddinter && resolved.is_none() {
            let alias = if let Some(base) = salt_base(&full) {
                let base = crate::next::checked(
                    Text::new(&base.to_uppercase()),
                    selected.source(),
                    &mut evidence.problems,
                )?;
                alias_lookup::chembl(cx, &base, evidence).filter(|r| r.literal(&base))
            } else if name.basis == Basis::Missing
                && name.ingredients.len() == 1
                && !cx.fetch.disabled(Source::Mychem)
            {
                let text =
                    crate::next::checked(Text::new(&full), Source::Mychem, &mut evidence.problems)?;
                alias_lookup::mychem_card(cx, &text, evidence).filter(|r| r.literal(&text))
            } else {
                None
            };
            if let Some(mut alias) = alias.filter(|r| !r.ambiguous) {
                // The literal match above can be a synonym, absent from the
                // preferred and official names (alendronate, alendronic acid).
                alias.own.push(full.clone());
                if let Identity::Found(record) = identity::local(cx, &full, &[alias.own]) {
                    found = ask(&record.name.to_lowercase(), evidence);
                    name.resolved.insert(full.clone(), record);
                }
            }
        }
        if found.is_none()
            && selected == DrugSource::WhoEml
            && let Some(base) = salt_base(&full)
            && let Some(term) =
                crate::next::checked(Text::new(base), selected.source(), &mut evidence.problems)
            && let Some(listed) = attempt(None, &term, evidence)
        {
            name.asked = Some(term);
            found = Some(listed);
        }
    }
    found
}
