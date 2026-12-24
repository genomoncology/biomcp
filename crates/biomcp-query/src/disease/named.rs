//! Open a disease by name (1665): the name must be the label of exactly one MONDO disease, and no
//! other MONDO disease may carry it. Any other name comes back with its candidates, unchosen.
use super::page::{empty, run};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::ols::{self, NamedDisease};
use biomcp_types::{
    DiseaseCard, DiseaseGet, DiseaseSearch, ReplyBody, Request, Source, SourceOutcome, StepKind,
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
        Ok(found) => match found.as_slice() {
            [one] if one.labelled => {
                let target = crate::next::checked(
                    query.named_as(one.id.clone()),
                    Source::Ols,
                    &mut out.problems,
                );
                if let Some(target) = target {
                    return opened(&cx.within(left), &target, name, one, source);
                }
                out.sources.push(source);
                status::item(&mut out, false, true, false);
            }
            _ => candidates(&mut out, query, name, &found, source),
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
    mut source: SourceOutcome,
) -> Outcome {
    let mut out = super::get(cx, query);
    source.guide(format!(
        "Opened {}: it is the one MONDO disease labelled \"{name}\", and no other MONDO disease has that name.",
        titled(disease)
    ));
    if let Some(at) = out.sources.iter().position(|row| row.source == Source::Ols) {
        let read = out.sources.remove(at);
        status::retain_source_state(&mut source, &read);
        source.count = read.count;
        source.retrieved_count = read.retrieved_count;
    }
    out.sources.insert(0, source);
    out
}

/// Name every disease that carries the name, each with a command that keeps the section.
fn candidates(
    out: &mut Outcome,
    query: &DiseaseGet,
    name: &Text,
    found: &[NamedDisease],
    mut source: SourceOutcome,
) {
    let listed: Vec<String> = found.iter().take(OFFERED).map(titled).collect();
    let more = match found.len().saturating_sub(OFFERED) {
        0 => String::new(),
        more => format!("; and {more} more"),
    };
    let listed = format!("{}{more}", listed.join("; "));
    source.guide(match found {
        [] => format!(
            "No MONDO disease is named \"{name}\". Search disease finds names that contain it."
        ),
        [_] => format!(
            "No MONDO disease has the label \"{name}\". One gives it as another name: {listed}. BioMCP did not choose it; next reads it."
        ),
        _ => format!(
            "\"{name}\" is a name of {} MONDO diseases: {listed}. BioMCP does not choose between them; next reads each.",
            found.len()
        ),
    });
    out.sources.push(source);
    for disease in found.iter().take(OFFERED) {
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
    if found.is_empty() {
        if let Some(search) = crate::next::checked(
            DiseaseSearch::ols_named(name.as_str()),
            Source::Ols,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::new(
                StepKind::Disambiguate,
                &[Source::Ols],
                run(Request::SearchDisease(search)),
            ));
        }
        status::item(out, false, false, false);
        return;
    }
    status::item(out, true, false, true);
    // The reply has no result; the OLS notice names the candidates.
    status::missing(out, biodata::text!("/sources/0"), Source::Ols, None);
}

fn titled(disease: &NamedDisease) -> String {
    match &disease.concept.label {
        Some(label) => format!("{} ({label})", disease.id),
        None => disease.id.to_string(),
    }
}
