//! Verify a label against the brand or the drug named by a source-stated research code,
//! stopping as soon as FDA application or molecule identity settles an absent label.
use super::{
    alias_lookup::{Stated, mychem_card},
    label_brand::BrandRead,
    name_evidence::Evidence,
    named_get::{answered_alias, notice, retry_name},
};
use crate::drug::{
    label_application,
    resolve::{self, lookup_deadline, within},
};
use crate::{Ctx, Outcome};
use biodata::{DrugId, Text};
use biomcp_fetch::Deadline;
use biomcp_types::{
    DrugGet, DrugNameMatch, DrugSearch, DrugSource, Reason, Request, Source, SourceState,
    SourceStatus, StepKind,
};

/// Result of resolving an unlabelled drug name for `openfda-label`.
pub(super) struct LabelResolution {
    pub(super) found: Option<Vec<Outcome>>,
    pub(super) stated: Option<Stated>,
    pub(super) generic: Option<Text>,
    pub(super) evidence: Evidence,
}

impl LabelResolution {
    fn absent(stated: Option<Stated>, generic: Option<Text>, evidence: Evidence) -> Self {
        Self {
            found: None,
            stated,
            generic,
            evidence,
        }
    }

    fn found(found: Vec<Outcome>, evidence: Evidence) -> Self {
        Self {
            found: Some(found),
            stated: None,
            generic: None,
            evidence,
        }
    }
}

/// Resolve an `openfda-label` miss directly: Drugs@FDA application and single-ingredient label
/// first, then ChEMBL's MyChem copy once for withdrawn brands without a Drugs@FDA application or
/// for research codes, falling back to MyChem's full card only when ChEMBL gives no exact match.
pub(super) fn resolve(cx: &Ctx<'_>, queries: &[DrugGet]) -> LabelResolution {
    let mut evidence = Evidence::default();
    let Some(input) = queries.first().map(DrugGet::input) else {
        return LabelResolution::absent(None, None, evidence);
    };
    let deadline = lookup_deadline(cx);

    if let Some(found) = biologic_suffix_fallback(
        &within(cx, deadline.remaining()),
        queries,
        input,
        &mut evidence,
    ) {
        return LabelResolution::found(found, evidence);
    }

    let original = applications(
        &within(cx, deadline.remaining()),
        input,
        true,
        &mut evidence,
    );
    if original.is_none() && evidence.lookup_failed() {
        return LabelResolution::absent(None, None, evidence);
    }

    if let Some([application]) = original.as_deref() {
        if let Some(found) = read_brand(
            &within(cx, deadline.remaining()),
            queries,
            input,
            application,
            &mut evidence,
        ) {
            return LabelResolution::found(found, evidence);
        }
        return match super::label_brand::read(
            &within(cx, deadline.remaining()),
            queries,
            application,
            &mut evidence,
        ) {
            BrandRead::Found(found) => LabelResolution::found(found, evidence),
            BrandRead::Absent { ingredient } => {
                let generic = ingredient.as_ref().and_then(|name| {
                    generic_search_name(input, name, Source::Drugsfda, &mut evidence)
                });
                let mut names = Vec::new();
                if let Some(ingredient) = ingredient {
                    names.push(ingredient);
                }
                names.push(input.clone());
                let stated = Stated::new(DrugSource::Drugsfda, application.clone(), names, false);
                LabelResolution::absent(Some(stated), generic, evidence)
            }
        };
    }

    let original_empty = matches!(original.as_deref(), Some([]));
    resolve_identity(cx, &deadline, queries, input, original_empty, evidence)
}

/// Outcome of checking MyChem's copy of ChEMBL for a name.
enum ChemblLookup {
    /// Stopped because MyChem is disabled, timed out, failed, or resolved an exact non-code match.
    Settled {
        stated: Option<Stated>,
        generic: Option<Text>,
    },
    /// Continue with a direct MyChem card lookup (for research codes or when ChEMBL gave no exact match).
    Continue {
        stated: Option<Stated>,
        research_names: Option<Vec<Text>>,
    },
}

/// Resolve molecule identity when Drugs@FDA has no single exact-brand application.
fn resolve_identity(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    input: &Text,
    original_empty: bool,
    mut evidence: Evidence,
) -> LabelResolution {
    let (chembl_stated, research_names) =
        match chembl_lookup(cx, deadline, input, original_empty, &mut evidence) {
            ChemblLookup::Settled { stated, generic } => {
                return LabelResolution::absent(stated, generic, evidence);
            }
            ChemblLookup::Continue {
                stated,
                research_names,
            } => (stated, research_names),
        };

    let mychem_stated = mychem_lookup(cx, deadline, input, &mut evidence);
    let mychem_exact = mychem_stated
        .as_ref()
        .is_some_and(|stated| !stated.ambiguous && stated.literal(input));
    evidence.veterinary |= mychem_exact && mychem_stated.as_ref().is_some_and(Stated::veterinary);

    if let Some(proved) = research_names.as_deref()
        && let Some(found) = research_code_recover(
            cx,
            deadline,
            queries,
            proved,
            [
                mychem_stated.as_ref().filter(|_| mychem_exact),
                chembl_stated.as_ref(),
            ],
            &mut evidence,
        )
    {
        return LabelResolution::found(found, evidence);
    }

    let stated = match (mychem_stated, chembl_stated) {
        (Some(mychem), _) if mychem_exact => Some(mychem),
        (_, Some(chembl)) if !chembl.ambiguous && chembl.literal(input) => Some(chembl),
        (Some(mychem), _) => Some(mychem),
        (None, chembl) => chembl,
    };
    let generic = stated
        .as_ref()
        .and_then(|stated| resolved_generic(stated, input, &mut evidence));
    LabelResolution::absent(stated, generic, evidence)
}

fn chembl_lookup(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    input: &Text,
    original_empty: bool,
    evidence: &mut Evidence,
) -> ChemblLookup {
    if cx.fetch.disabled(Source::Chembl) {
        evidence.sources.push(biomcp_adapters::registry::outcome(
            Source::Chembl,
            SourceStatus::Skipped(Some(Reason::Disabled)),
        ));
        return ChemblLookup::Continue {
            stated: None,
            research_names: None,
        };
    }
    if cx.fetch.disabled(Source::Mychem) {
        evidence.sources.push(biomcp_adapters::registry::outcome(
            Source::Mychem,
            SourceStatus::Skipped(Some(Reason::Disabled)),
        ));
        return ChemblLookup::Settled {
            stated: None,
            generic: None,
        };
    }
    if deadline.remaining().is_zero() {
        evidence.deadline(Source::Mychem);
        return ChemblLookup::Settled {
            stated: None,
            generic: None,
        };
    }
    let copy = crate::drug::search_names::chembl_copy(&within(cx, deadline.remaining()), input);
    let current = copy
        .evidence
        .iter()
        .any(|source| source.source == Source::Mychem && source.state == SourceState::Ok);
    evidence.observe_sources(copy.evidence, DrugSource::Mychem, copy.molecules.is_none());
    crate::status::append(&mut evidence.problems, copy.problems);
    evidence.local = evidence.local.or(copy.error.and_then(crate::status::local));
    let Some(molecules) = copy.molecules else {
        return ChemblLookup::Settled {
            stated: None,
            generic: None,
        };
    };
    let Some(molecule) = molecules.first() else {
        return ChemblLookup::Continue {
            stated: None,
            research_names: None,
        };
    };
    let stated = stated_from_chembl(molecule, molecules.len() > 1, evidence);
    let exact = stated
        .as_ref()
        .is_some_and(|stated| !stated.ambiguous && stated.literal(input));
    if !exact {
        return ChemblLookup::Continue {
            stated,
            research_names: None,
        };
    }
    evidence.veterinary |= stated.as_ref().is_some_and(Stated::veterinary);
    if original_empty && current && molecule.research_code() {
        return ChemblLookup::Continue {
            stated,
            research_names: Some(molecule.names().to_vec()),
        };
    }
    let generic = stated
        .as_ref()
        .and_then(|stated| resolved_generic(stated, input, evidence));
    ChemblLookup::Settled { stated, generic }
}

fn mychem_lookup(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    input: &Text,
    evidence: &mut Evidence,
) -> Option<Stated> {
    if cx.fetch.disabled(Source::Mychem) {
        evidence.sources.push(biomcp_adapters::registry::outcome(
            Source::Mychem,
            SourceStatus::Skipped(Some(Reason::Disabled)),
        ));
        return None;
    }
    if deadline.remaining().is_zero() {
        evidence.deadline(Source::Mychem);
        return None;
    }
    mychem_card(&within(cx, deadline.remaining()), input, evidence)
}

fn research_code_recover(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    proved: &[Text],
    candidates: [Option<&Stated>; 2],
    evidence: &mut Evidence,
) -> Option<Vec<Outcome>> {
    let input = queries.first()?.input();
    let mut tried = std::collections::BTreeSet::from([input.as_str().to_lowercase()]);
    for stated in candidates.into_iter().flatten() {
        if stated.ambiguous || !stated.literal(input) {
            continue;
        }
        for name in stated.names() {
            if !tried.insert(name.as_str().to_lowercase()) {
                continue;
            }
            if !proved
                .iter()
                .any(|known| DrugNameMatch::same_identity(known.as_str(), name.as_str()))
            {
                continue;
            }
            if deadline.remaining().is_zero() {
                evidence.deadline(Source::OpenfdaLabel);
                return None;
            }
            let Some(apps) = applications(&within(cx, deadline.remaining()), name, false, evidence)
            else {
                continue;
            };
            if apps.is_empty() {
                continue;
            }
            let Some(found) = retry_name(
                &within(cx, deadline.remaining()),
                queries,
                stated,
                name,
                evidence,
            ) else {
                continue;
            };
            observe(&found, evidence);
            let apps: Vec<String> = apps.iter().map(ToString::to_string).collect();
            if found.iter().all(|out| {
                apps.iter()
                    .any(|app| label_application::verified_label(out, app))
            }) {
                return Some(found);
            }
        }
    }
    None
}

pub(super) fn offer_candidate(
    out: &mut Outcome,
    input: &Text,
    generic: Option<&Text>,
    fresh: bool,
) {
    let generic =
        generic.filter(|name| !DrugNameMatch::same_identity(name.as_str(), input.as_str()));
    let (target, message) = match generic {
        Some(name) => (
            name.clone(),
            format!(
                "openFDA could not verify a label for {:?}. Search openFDA labels for the \
                 resolved generic name {:?} to find candidates, including possible combination \
                 products.",
                input.as_str(),
                name.as_str(),
            ),
        ),
        None => (
            input.clone(),
            format!(
                "openFDA could not verify a label for {:?}. Search openFDA labels for that name \
                 to find candidates, including possible combination products.",
                input.as_str(),
            ),
        ),
    };
    notice(out, DrugSource::OpenfdaLabel, message);
    if let Some(search) = crate::next::checked(
        DrugSearch::named(target, DrugSource::OpenfdaLabel, 10),
        Source::OpenfdaLabel,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[DrugSource::OpenfdaLabel.source()],
            Request::SearchDrug(search),
            fresh,
        ));
    }
}

fn resolved_generic(stated: &Stated, input: &Text, evidence: &mut Evidence) -> Option<Text> {
    if stated.ambiguous || !stated.literal(input) {
        return None;
    }
    generic_search_name(input, stated.preferred()?, stated.source.source(), evidence)
}

fn generic_search_name(
    input: &Text,
    raw: &Text,
    source: Source,
    evidence: &mut Evidence,
) -> Option<Text> {
    let trimmed = raw.as_str().trim();
    let base = crate::drug::search_names::salt_base(trimmed).unwrap_or(trimmed);
    if DrugNameMatch::same_identity(base, input.as_str()) {
        return None;
    }
    let normalized =
        if base.chars().any(char::is_uppercase) && !base.chars().any(char::is_lowercase) {
            base.to_lowercase()
        } else {
            base.to_owned()
        };
    crate::next::checked(Text::new(&normalized), source, &mut evidence.problems)
}

fn stated_from_chembl(
    molecule: &biomcp_adapters::mychem::ChemblRecord,
    ambiguous: bool,
    evidence: &mut Evidence,
) -> Option<Stated> {
    let id = crate::next::checked(
        molecule.id().parse::<DrugId>(),
        DrugSource::Chembl.source(),
        &mut evidence.problems,
    )?;
    Some(Stated::new(
        DrugSource::Chembl,
        id,
        molecule.names().to_vec(),
        ambiguous,
    ))
}

fn applications(
    cx: &Ctx<'_>,
    name: &Text,
    brand_only: bool,
    evidence: &mut Evidence,
) -> Option<Vec<DrugId>> {
    let search = crate::next::checked(
        DrugSearch::named(name.clone(), DrugSource::Drugsfda, 50),
        Source::Drugsfda,
        &mut evidence.problems,
    )?;
    let (lookup, ids) = resolve::applications(cx, name, &search, brand_only);
    evidence.observe(&lookup, DrugSource::Drugsfda, false);
    ids
}

fn read_brand(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    input: &Text,
    application: &DrugId,
    evidence: &mut Evidence,
) -> Option<Vec<Outcome>> {
    let (mut found, verified) =
        label_application::fallback(cx, queries, application, &mut evidence.problems)?;
    let source = DrugSource::OpenfdaLabel;
    if !verified {
        observe(&found, evidence);
        return None;
    }
    if !answered_alias(&found, source, evidence) {
        return None;
    }
    observe(&found, evidence);
    for out in &mut found {
        notice(
            out,
            source,
            format!(
                "openFDA did not resolve {input:?} by name. Drugs@FDA lists that brand under {application}; looked for its openFDA label by application.",
                input = input.as_str(),
            ),
        );
    }
    Some(found)
}

fn observe(found: &[Outcome], evidence: &mut Evidence) {
    for part in found {
        evidence.observe(part, DrugSource::OpenfdaLabel, false);
    }
}

/// Strip a trailing FDA 4-letter lowercase biologic suffix (`-[a-z]{4}`), e.g.
/// `sacituzumab govitecan-hziy` -> `sacituzumab govitecan`.
fn biologic_suffix_base(name: &str) -> Option<&str> {
    let (base, suffix) = name.trim().rsplit_once('-')?;
    let valid_suffix = suffix.len() == 4 && suffix.bytes().all(|b| b.is_ascii_lowercase());
    let base = base.trim_end();
    (valid_suffix && base.len() >= 5 && !base.ends_with('-')).then_some(base)
}

fn biologic_suffix_fallback(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    input: &Text,
    evidence: &mut Evidence,
) -> Option<Vec<Outcome>> {
    let base = biologic_suffix_base(input.as_str())?;
    let base = crate::next::checked(
        Text::new(base),
        Source::OpenfdaLabel,
        &mut evidence.problems,
    )?;
    let retries = queries
        .iter()
        .map(|query| {
            crate::next::checked(
                query.with_name(base.clone()),
                Source::OpenfdaLabel,
                &mut evidence.problems,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    let mut found = resolve::get_parts(cx, &retries);
    if !answered_alias(&found, DrugSource::OpenfdaLabel, evidence) {
        return None;
    }
    let explanation = format!(
        "Stripped FDA 4-letter biologic suffix from {} to resolve {};",
        input.as_str(),
        base.as_str(),
    );
    for out in &mut found {
        if let Some(resolution) = resolve::header_name_resolution(out) {
            resolution.input = input.clone();
            resolution.reason = Some(match resolution.reason.take() {
                Some(earlier) => format!("{explanation} {earlier}").into(),
                None => format!(
                    "Stripped FDA 4-letter biologic suffix from {} to resolve {}.",
                    input.as_str(),
                    base.as_str(),
                )
                .into(),
            });
        }
        notice(
            out,
            DrugSource::OpenfdaLabel,
            format!(
                "openFDA did not resolve {:?} with its FDA 4-letter biologic suffix; \
                 resolved the base nonproprietary name {:?}.",
                input.as_str(),
                base.as_str(),
            ),
        );
    }
    Some(found)
}
