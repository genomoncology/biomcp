//! Read product evidence once. A retry carries that evidence even when no
//! ingredient opened a record. Only the caller decides what the reply may say.
use super::super::{
    alias_lookup::{self, Retry, Stated},
    name_evidence::Evidence,
};
use super::{Basis, Name};
use crate::drug::{
    resolve::{self, lookup_deadline, within},
    search_names::salt_base,
};
use crate::{Ctx, status};
use biodata::Text;
use biomcp_adapters::{ddinter, ndc};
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

/// DDInter's word search is broader than identity. Only use a shorter
/// spelling when a drug actually bears it, including on later pages.
fn ddinter_name(cx: &Ctx<'_>, text: &str) -> bool {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&ddinter::SPEC, command.deadline());
    let result = ddinter::search(&leg, text);
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    result.is_ok_and(|rows| {
        rows.value.iter().any(|r| {
            r.name
                .as_ref()
                .is_some_and(|n| n.as_str().eq_ignore_ascii_case(text))
        })
    })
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
    let (original, stated, mut evidence) =
        alias_lookup::stated_aliases(cx, input, selected, retry, &mut attempt);
    let cx = &within(cx, deadline.remaining());
    let substance = evidence.substance && !evidence.product_line && evidence.components.len() < 2;
    let mut name = Name::settle(input, substance, original.is_some(), || {
        product(cx, input, &mut evidence)
    });
    if original.is_some() || name.basis == Basis::Own {
        plain_names(cx, selected, &mut name);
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
    let found = ingredient(cx, input, selected, &mut name, &mut evidence, &mut attempt);
    plain_names(cx, selected, &mut name);
    name.failed = evidence.lookup_failed();
    evidence.name = Some(name);
    (found, None, evidence)
}

pub(super) fn identify(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    evidence: &mut Evidence,
) -> Name {
    if selected == DrugSource::Ddinter && ddinter_name(cx, input.as_str()) {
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
    plain_names(cx, selected, &mut name);
    name
}

fn plain_names(cx: &Ctx<'_>, selected: DrugSource, name: &mut Name) {
    if selected == DrugSource::Ddinter && name.ingredients.len() > 1 && name.basis != Basis::Line {
        for part in &mut name.ingredients {
            let compact = part.replace(' ', "");
            if compact != *part && ddinter_name(cx, &compact) {
                *part = compact;
            } else if let Some(base) = salt_base(part)
                && !ddinter_name(cx, part)
                && ddinter_name(cx, base)
            {
                *part = base.to_owned();
            }
        }
        name.ingredients.dedup();
    }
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
        found = ask(&full, evidence);
        if found.is_none()
            && selected == DrugSource::Ddinter
            && let Some(base) = salt_base(&full)
        {
            if ddinter_name(cx, base) {
                found = ask(base, evidence);
            } else if let Some(base_text) = crate::next::checked(
                Text::new(&base.to_uppercase()),
                selected.source(),
                &mut evidence.problems,
            ) && let Some(copy) =
                alias_lookup::chembl(cx, &base_text, evidence).filter(|c| {
                    !c.ambiguous
                        && c.names()
                            .iter()
                            .any(|n| n.as_str().eq_ignore_ascii_case(base))
                })
                && let Some(other) = copy.own.iter().find(|n| ddinter_name(cx, n))
            {
                found = ask(other, evidence);
            }
        }
        if found.is_none()
            && selected == DrugSource::Ddinter
            && name.basis == Basis::Missing
            && name.ingredients.len() == 1
            && salt_base(&full).is_none()
            && !cx.fetch.disabled(Source::Mychem)
            && let Some(term) =
                crate::next::checked(Text::new(&full), Source::Mychem, &mut evidence.problems)
            && let Some(record) = alias_lookup::mychem_card(cx, &term, evidence)
            && !record.ambiguous
            && record.literal(&term)
            && let Some(other) = record.names().iter().find(|n| ddinter_name(cx, n.as_str()))
        {
            found = ask(&other.as_str().to_lowercase(), evidence);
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
