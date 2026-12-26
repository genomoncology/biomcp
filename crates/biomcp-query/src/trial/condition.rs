//! Trial-owned use of the accepted exact annotation resolver and shared source policy.
use crate::{Ctx, Outcome, status};
use biodata::{Curie, Text};
use biomcp_adapters::mydisease;
use biomcp_fetch::Deadline;
use biomcp_types::{
    ReplyData, Request, Source, StepKind, TrialConditionResolution, TrialSearch, TrialSource,
};

pub(super) fn resolve<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> Option<Option<Text>> {
    let Some(input) = query.condition_id() else {
        return Some(None);
    };
    let target = if query.source() == TrialSource::Nci {
        Source::Nci
    } else {
        Source::ClinicalTrialsGov
    };
    // The target's ordinary transport admission returns its skipped outcome. Never resolve first.
    if cx.fetch.disabled(target)
        || (target == Source::Nci && !cx.fetch.has_key(biomcp_fetch::SecretName::NciApiKey))
    {
        return Some(None);
    }
    let mut resolution = TrialConditionResolution {
        input: input.clone(),
        resolver: None,
        concept: None,
        alias: None,
        ncit_candidates: Box::default(),
        selected_ncit: None,
        attribution: None,
        components: Box::default(),
    };
    if let Some(code) = ncit_code(input) {
        let value = Text::new(&code).ok()?;
        resolution.selected_ncit = Some(input.clone());
        assign(out, resolution);
        return Some(Some(value));
    }
    resolution.resolver = Some(Source::MyDisease);
    let leg = cx.fetch.leg(&mydisease::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let reply = mydisease::annotation(&leg, input);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let error = reply.as_ref().err().copied();
    out.sources
        .push(status::source(Source::MyDisease, leg.finish(), error));
    out.local = error.and_then(status::local);
    let value = match reply {
        Ok(mapped) => {
            out.include_refusals(mapped.refusals);
            out.problems.extend(mapped.problems);
            if let Some(stated) = crate::disease::mydisease::obsolete(&mapped.value.card) {
                obsolete(query, out, &mapped.value.card, &stated);
                identify(mapped.value, &mut resolution);
                assign(out, resolution);
                return None;
            }
            resolved(query.source(), mapped.value, &mut resolution)
        }
        Err(_) => None,
    };
    if value.is_none() && resolution.concept.is_some() && query.source() == TrialSource::Nci {
        out.problems.push(biomcp_types::Problem {
            source: Source::MyDisease,
            record: Text::new(&input.to_string()).ok(),
            field: "ncit_mapping".into(),
            code: biomcp_types::ProblemCode::ValueUnknown,
        });
    }
    assign(out, resolution);
    value.map(Some)
}
fn resolved(
    source: TrialSource,
    annotation: mydisease::Annotation,
    resolution: &mut TrialConditionResolution,
) -> Option<Text> {
    identify(annotation, resolution);
    if source == TrialSource::Ctgov {
        return resolution.concept.as_ref()?.label.clone();
    }
    let choices: std::collections::BTreeSet<_> = resolution
        .ncit_candidates
        .iter()
        .map(|row| row.object.id.to_string())
        .collect();
    let unique = (choices.len() == 1)
        .then(|| choices.into_iter().next())
        .flatten()?;
    let unique: Curie = unique.parse().ok()?;
    let code = ncit_code(&unique)?;
    let value = Text::new(&code).ok()?;
    resolution.selected_ncit = Some(unique);
    Some(value)
}
fn identify(annotation: mydisease::Annotation, resolution: &mut TrialConditionResolution) {
    let card = annotation.card;
    resolution.concept = Some(card.disease.concept);
    resolution.alias = card.alias;
    resolution.attribution = Some(card.disease.attribution);
    resolution.components = card.components;
    resolution.ncit_candidates = annotation
        .xrefs
        .into_iter()
        .filter(|row| row.object.id.to_string().starts_with("NCIT:"))
        .collect();
}

fn obsolete(
    query: &TrialSearch,
    out: &mut Outcome,
    card: &biomcp_types::DiseaseCard,
    stated: &str,
) {
    let replacements = card.disease.replaced_by.as_deref().unwrap_or_default();
    let id = &card.returned_id;
    let message = format!("{stated} The trial registry was not searched.");
    let mut steps = Vec::new();
    for id in replacements
        .iter()
        .filter(|target| *target != id && *target != &card.requested_id)
    {
        if let Some(request) = crate::next::checked(
            query.with_replacement_condition(id.clone()),
            Source::MyDisease,
            &mut out.problems,
        ) {
            steps.push(crate::next::Step::new(
                StepKind::Disambiguate,
                &[Source::MyDisease, query.source().source()],
                crate::next::run(Request::SearchTrial(request)),
            ));
        }
    }
    crate::obsolete::reply(out, Source::MyDisease, message, steps);
}

fn ncit_code(id: &Curie) -> Option<String> {
    let value = id.to_string();
    let (namespace, local) = value.split_once(':')?;
    (namespace == "NCIT"
        && local
            .strip_prefix('C')
            .is_some_and(|v| !v.is_empty() && v.bytes().all(|v| v.is_ascii_digit())))
    .then(|| local.to_owned())
}
fn assign(out: &mut Outcome, resolution: TrialConditionResolution) {
    match &mut out.body {
        ReplyData::TrialPage {
            body: Some(page), ..
        } => page.condition_resolution = Some(resolution),
        ReplyData::NciTrialPage {
            body: Some(page), ..
        } => page.condition_resolution = Some(resolution),
        _ => (),
    }
}

/// Free-text condition matching depends on the spelling; a condition ID searches one concept.
pub(super) fn text_notice(query: &TrialSearch, source: &mut biomcp_types::SourceOutcome) {
    if query.condition_id().is_none() && !query.condition().is_empty() {
        source.guide(
            "--condition is matched as registry text, so another spelling of a disease can \
             return other trials; --condition-id with a MONDO or DOID ID searches one concept.",
        );
    }
}

/// A lexical mismatch does not establish why the registry matched a record.
pub(super) fn word_notice(
    query: &TrialSearch,
    page: &biomcp_adapters::ctgov::SearchPage,
    fresh: bool,
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut super::Outcome,
) {
    source.notices.push(biomcp_types::SourceNotice::ConditionWordMismatch {
        message: concat!(
            "Some returned trials do not contain all searched words in their registered conditions. ",
            "ClinicalTrials.gov condition search also covers titles, keywords and indexed terms ",
            "and may expand synonyms."
        ).into(),
    });
    if !query.count_only()
        && let Some(registered) = registered_spellings(query.condition(), page)
        && let Some(query) = query.exact_condition_search(registered)
    {
        outcome.next.push(crate::next::Step::new(
            biomcp_types::StepKind::Disambiguate,
            &[query.source().source()],
            super::Action::Run {
                request: biomcp_types::Request::SearchTrial(query),
                fresh,
            },
        ));
    }
}

/// The registered spelling of each searched condition, from the first returned row that registers it.
///
/// The registry's default condition match ignores letter case while its exact operator does not, so
/// only a registered condition equal to the searched text apart from case names the same condition.
fn registered_spellings(
    searched: &[Text],
    page: &biomcp_adapters::ctgov::SearchPage,
) -> Option<Box<[Text]>> {
    searched
        .iter()
        .map(|condition| {
            let wanted = condition.as_str().to_lowercase();
            page.items
                .iter()
                .flat_map(|row| &row.conditions.items)
                .find(|registered| registered.as_str().to_lowercase() == wanted)
                .cloned()
        })
        .collect()
}

/// The registry's exact operator matches letter case, while its broad condition search does
/// not, so the same condition typed in two cases found different trials. On a first exact page
/// the exact search also covers the typed text in lower, title and sentence case, and each other
/// case of it that trials on one broad page register, so either case finds the same trials (1416).
pub(super) struct Registered {
    /// The typed spellings and their other letter cases, when there are others.
    pub(super) spellings: Option<Box<[Text]>>,
    /// What the reply says about the spellings searched.
    pub(super) notice: Option<biomcp_types::SourceNotice>,
    /// The broad page failed, so cases only trials register were not searched: partial.
    pub(super) unread: bool,
}

pub(super) fn registered_case(
    leg: &biomcp_fetch::Leg<'_>,
    query: &biomcp_types::ResolvedSearch<TrialSearch>,
    (gene, conditions): (Option<&str>, &[Text]),
) -> Registered {
    let Some(probe) = query.condition_case_probe() else {
        return Registered {
            spellings: None,
            notice: None,
            unread: false,
        };
    };
    let (page, _) = biomcp_adapters::ctgov::search_query(leg, &probe, gene, conditions);
    let typed = query.condition();
    let registered = page.as_ref().map_or(&[][..], |page| page.items.as_slice());
    let (spellings, capped) = case_spellings(typed, registered);
    let added: Vec<_> = spellings
        .get(typed.len()..)
        .unwrap_or_default()
        .iter()
        .map(|spelling| format!("{:?}", spelling.as_str()))
        .collect();
    let unread = page.is_err();
    let mut message = if added.is_empty() {
        CASE.to_owned()
    } else {
        format!("{CASE} BioMCP also searched {}.", added.join(", "))
    };
    if capped {
        message.push_str(&format!(
            " One search takes at most {CONDITION_ALTERNATIVES} conditions, so other letter \
             cases of the typed conditions were not searched."
        ));
    }
    if unread {
        // A site count names the input it could not finish; the list keeps its wording.
        let input = if query.site_count() {
            let typed: Vec<_> = typed.iter().map(|t| format!("{:?}", t.as_str())).collect();
            format!(" for {}", typed.join(", "))
        } else {
            String::new()
        };
        message.push_str(&format!(
            " The broader condition search that shows the spellings trials register failed{input}, \
             so a letter case only trials use may be missing."
        ));
    }
    Registered {
        notice: (!added.is_empty() || unread || capped).then(|| guidance(message)),
        spellings: (!added.is_empty()).then_some(spellings),
        unread,
    }
}

const CASE: &str = "--exact-condition matches the registered condition in its letter case.";

/// An exact search that found nothing says why, so its zero is never silent (1416).
pub(super) fn empty_exact(
    query: &TrialSearch,
    total: Option<u64>,
    source: &mut biomcp_types::SourceOutcome,
) {
    if query.exact_condition() && query.next_page().is_none() && total == Some(0) {
        source.guide(format!(
            "{CASE} No trial registers the condition in the typed letter case or in another \
             that trials found by the broader condition search register. Search without \
             --exact-condition to use the registry's broader match."
        ));
    }
}

fn guidance(message: String) -> biomcp_types::SourceNotice {
    biomcp_types::SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    }
}

/// The typed conditions, then their lower, title and sentence case, then each other letter case
/// of them that a returned row registers, up to the number of conditions one search takes, and
/// whether that limit left a spelling out (1416 review).
pub(super) fn case_spellings(
    typed: &[Text],
    rows: &[biomcp_types::TrialHeader],
) -> (Box<[Text]>, bool) {
    let wanted: Vec<_> = typed.iter().map(|t| t.as_str().to_lowercase()).collect();
    let forms = typed.iter().flat_map(|text| letter_cases(text.as_str()));
    let registered = rows
        .iter()
        .flat_map(|row| &row.conditions.items)
        .filter(|registered| wanted.contains(&registered.as_str().to_lowercase()))
        .cloned();
    let mut spellings = typed.to_vec();
    let mut capped = false;
    for spelling in forms.chain(registered) {
        if spellings.contains(&spelling) {
            continue;
        }
        if spellings.len() >= CONDITION_ALTERNATIVES {
            capped = true;
            break;
        }
        spellings.push(spelling);
    }
    (spellings.into(), capped)
}

/// The text in lower case, in title case and in sentence case. A word typed in capitals, such
/// as ALL, AS or AIDS, keeps them: its lower case is another phrase ("as", "hearing aids"), and
/// the registry's phrase match would read it so (1416 review).
fn letter_cases(text: &str) -> impl Iterator<Item = Text> {
    [Case::Lower, Case::Title, Case::Sentence]
        .into_iter()
        .filter_map(move |case| Text::new(&recased(text, case)).ok())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Lower,
    Title,
    Sentence,
}

fn recased(text: &str, case: Case) -> String {
    let mut out = String::with_capacity(text.len());
    for (index, word) in text.split_inclusive(char::is_whitespace).enumerate() {
        if capitals(word) {
            out.push_str(word);
            continue;
        }
        let lower = word.to_lowercase();
        let mut chars = lower.chars();
        let upper = case == Case::Title || (case == Case::Sentence && index == 0);
        match chars.next() {
            Some(c) if upper => {
                out.extend(c.to_uppercase());
                out.extend(chars);
            }
            _ => out.push_str(&lower),
        }
    }
    out
}

/// Whether a word is typed in capitals, with at least two letters.
fn capitals(word: &str) -> bool {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() > 1 && letters.iter().all(|c| c.is_uppercase())
}

/// The most conditions one search takes.
const CONDITION_ALTERNATIVES: usize = 5;
