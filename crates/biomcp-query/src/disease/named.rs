//! Open a disease by name (1665): the name must be the label of exactly one MONDO disease, and no
//! other's label or exact synonym (1669). Any other name comes back with its candidates, unchosen,
//! and with MONDO's word for a name that is only broader, narrower or related.
use super::page::{empty, run};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::ols::{self, NameScope, NamedDisease};
use biomcp_types::{
    DiseaseCard, DiseaseGet, DiseaseSearch, DiseaseSection, Reason, ReplyBody, Request, Source,
    SourceOutcome, Status, StepKind,
};

/// How many candidates a reply offers.
const OFFERED: usize = 10;

pub(super) fn get(cx: &Ctx<'_>, query: &DiseaseGet, name: &Text) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&ols::SPEC, deadline).fresh(cx.fresh);
    let reply = ols::diseases_named(&leg, name);
    let error = reply.as_ref().err().copied();
    let source = status::source(Source::Ols, leg.finish(), error);
    let left = deadline.remaining();
    command.finish(left);
    let mut out = empty(DiseaseCard::into_reply(query.clone(), None));
    out.local = error.and_then(status::local);
    match reply {
        Ok(found) => match ols::opened_by_name(&found) {
            Some(one) => {
                let target = crate::next::checked(
                    query.named_as(one.id.clone()),
                    Source::Ols,
                    &mut out.problems,
                );
                if let Some(target) = target {
                    return opened(&cx.within(left), &target, name, one, &found, source);
                }
                out.sources.push(source);
                status::item(&mut out, false, true, false);
            }
            None => candidates(&mut out, query, name, &found, source),
        },
        Err(_) => {
            out.sources.push(source);
            status::item(&mut out, false, true, false);
        }
    }
    out
}

/// Read the one disease, with the name's lookup first among the sources.
fn opened(
    cx: &Ctx<'_>,
    query: &DiseaseGet,
    name: &Text,
    disease: &NamedDisease,
    found: &[NamedDisease],
    mut source: SourceOutcome,
) -> Outcome {
    let mut out = super::get(cx, query);
    let others: Vec<_> = found
        .iter()
        .filter(|disease| !disease.scope.is_own())
        .take(OFFERED)
        .collect();
    let mut said = format!(
        "Opened {}: it is the one MONDO disease labelled \"{name}\"",
        titled(disease)
    );
    if others.is_empty() {
        said.push_str(", and no other MONDO disease has that name.");
    } else {
        said.push_str(&format!(". {}", looser(&others)));
        if let Some(section) = nothing_in(&out, query) {
            said.push_str(&format!(
                " BioMCP found no {} for {}; {}.",
                section.as_str(),
                disease.id,
                if others.len() == 1 {
                    "the other disease may have it, and next reads it"
                } else {
                    "the other diseases may have it, and next reads each"
                }
            ));
        }
    }
    source.guide(said);
    offer(&mut out, query, &others);
    if let Some(at) = out.sources.iter().position(|row| row.source == Source::Ols) {
        let read = out.sources.remove(at);
        status::retain_source_state(&mut source, &read);
        source.count = read.count;
        source.retrieved_count = read.retrieved_count;
    }
    out.sources.insert(0, source);
    out
}

/// The section asked for, when every source answered and the disease has nothing in it.
fn nothing_in(out: &Outcome, query: &DiseaseGet) -> Option<DiseaseSection> {
    let unlinked = out
        .sources
        .iter()
        .any(|source| source.reason == Some(Reason::NoJoinId));
    let empty = out.page.as_ref().is_some_and(|page| page.total == 0)
        && matches!(out.status(), Status::Complete | Status::Absent);
    query.section().filter(|_| unlinked || empty)
}

/// Offer each disease's own read of what was asked.
fn offer(out: &mut Outcome, query: &DiseaseGet, diseases: &[&NamedDisease]) {
    for disease in diseases {
        if let Some(query) = crate::next::checked(
            query.with_replacement_id(disease.id.clone()),
            Source::Ols,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::new(
                StepKind::Disambiguate,
                &[query.source().source()],
                run(Request::GetDisease(query)),
            ));
        }
    }
}

/// Name every disease that carries the name, each with a command that keeps the section. The
/// diseases whose own name it is come first.
fn candidates(
    out: &mut Outcome,
    query: &DiseaseGet,
    name: &Text,
    found: &[NamedDisease],
    mut source: SourceOutcome,
) {
    let (own, others): (Vec<_>, Vec<_>) = found.iter().partition(|disease| disease.scope.is_own());
    let shown_own: Vec<_> = own.iter().copied().take(OFFERED).collect();
    let shown_others: Vec<_> = others
        .iter()
        .copied()
        .take(OFFERED - shown_own.len())
        .collect();
    let mut said = match own.len() {
        0 if others.is_empty() => format!(
            "No MONDO disease is named \"{name}\". Search disease finds names that contain it."
        ),
        0 => format!("No MONDO disease has the label \"{name}\"."),
        1 => format!(
            "No MONDO disease has the label \"{name}\". One gives it as another name: {}.",
            list(&shown_own)
        ),
        count => format!(
            "\"{name}\" is a name of {count} MONDO diseases: {}.",
            list(&shown_own)
        ),
    };
    if !shown_others.is_empty() {
        said.push(' ');
        said.push_str(&looser(&shown_others));
    }
    let shown = shown_own.len() + shown_others.len();
    if found.len() > shown {
        said.push_str(&format!(" {} more have it too.", found.len() - shown));
    }
    said.push_str(match found.len() {
        0 => "",
        1 => " BioMCP did not choose it; next reads it",
        _ => " BioMCP does not choose between them; next reads each",
    });
    if !found.is_empty() {
        said.push_str(if own.is_empty() {
            ", and searches for the name."
        } else {
            "."
        });
    }
    source.guide(said);
    out.sources.push(source);
    offer(out, query, &shown_own);
    offer(out, query, &shown_others);
    if own.is_empty()
        && let Some(search) = crate::next::checked(
            DiseaseSearch::ols_named(name.as_str()),
            Source::Ols,
            &mut out.problems,
        )
    {
        out.next.push(crate::next::Step::new(
            StepKind::Disambiguate,
            &[Source::Ols],
            run(Request::SearchDisease(search)),
        ));
    }
    if found.is_empty() {
        status::item(out, false, false, false);
        return;
    }
    status::item(out, true, false, true);
    // The reply has no result; the OLS notice names the candidates.
    status::missing(out, biodata::text!("/sources/0"), Source::Ols, None);
}

/// What the name is to the diseases that have it, but not as their own name: one sentence for each
/// of MONDO's words, and no claim where OLS states none.
fn looser(diseases: &[&NamedDisease]) -> String {
    [
        (NameScope::Broad, "MONDO gives it as a broader name for"),
        (NameScope::Narrow, "MONDO gives it as a narrower name for"),
        (NameScope::Related, "MONDO gives it as a related name for"),
        (
            NameScope::Unstated,
            "OLS does not say what kind of name it is for",
        ),
    ]
    .into_iter()
    .filter_map(|(scope, says)| {
        let these: Vec<_> = diseases
            .iter()
            .copied()
            .filter(|disease| disease.scope == scope)
            .collect();
        (!these.is_empty()).then(|| format!("{says} {}.", list(&these)))
    })
    .collect::<Vec<_>>()
    .join(" ")
}

fn list(diseases: &[&NamedDisease]) -> String {
    diseases
        .iter()
        .map(|disease| titled(disease))
        .collect::<Vec<_>>()
        .join("; ")
}

fn titled(disease: &NamedDisease) -> String {
    match &disease.concept.label {
        Some(label) => format!("{} ({label})", disease.id),
        None => disease.id.to_string(),
    }
}
