//! Resolve the source's own candidate-to-CA cross-reference before the checked GRCh38 join.
//! No expression edit, assembly conversion, padding or candidate selection occurs here.
use crate::{Ctx, status};
use biodata::{Build, VariantId};
use biomcp_adapters::allele_registry;
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{
    Problem, Reason, Source, SourceOutcome, VariantGet, VariantHeader, VariantNamespace,
};

#[derive(Default)]
pub(super) struct Identity {
    pub dropped: bool,
    pub rows: Vec<VariantHeader>,
    /// MyVariant records whose proposed ClinVar number was disproved.
    pub rejected: Vec<biodata::Text>,
    pub sources: Vec<SourceOutcome>,
    pub problems: Vec<Problem>,
    pub local: Option<RequestError>,
    pub reason: Option<Reason>,
    pub rejection: Option<biodata::Text>,
    pub error: Option<RequestError>,
    pub elapsed: std::time::Duration,
    /// Source whose rows were kept, when it differs from the input's own resolver.
    pub resolver: Option<Source>,
    /// MyVariant index used for the lookup, even when the record's coordinates are unqualified.
    pub myvariant_build: Option<Build>,
}

pub(super) fn for_get(cx: &Ctx<'_>, query: &VariantGet, deadline: Deadline<'_>) -> Identity {
    if requested(query) && !cx.fetch.disabled(Source::Gnomad) {
        super::population_identity::resolve(cx, query, deadline)
    } else {
        read(cx, query, deadline)
    }
}

pub(super) fn read(cx: &Ctx<'_>, query: &VariantGet, deadline: Deadline<'_>) -> Identity {
    let mut found = Identity::default();
    let spec = super::source(query);
    found.myvariant_build = (spec.source == Source::MyVariant).then(|| query.myvariant_build());
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let mut result = super::resolve(query, &leg, &mut found.problems, &mut found.dropped);
    // ClinVar records can carry only the older source assembly. Retry the same
    // record on that assembly; never relabel those coordinates as GRCh38.
    if query.input().namespace() == biomcp_types::VariantNamespace::ClinVar
        && query.myvariant_build() == biodata::Build::GRCh38
        && result.as_ref().is_ok_and(|(rows, _)| {
            rows.iter().all(|row| {
                !row.identity
                    .representations
                    .iter()
                    .any(|r| r.build() == Some(biodata::Build::GRCh38))
            })
        })
    {
        let fallback = match query.with_build(biodata::Build::GRCh37) {
            Ok(fallback) => fallback,
            Err(_) => return found,
        };
        found.myvariant_build = Some(fallback.myvariant_build());
        result =
            super::myvariant_identity(&fallback, &leg, &mut found.problems, &mut found.dropped);
        if result.as_ref().is_ok_and(|(rows, _)| !rows.is_empty()) {
            found.problems.push(fallback_problem(&result));
        }
    }
    found.elapsed = started.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    found.error = error;
    let mut source = status::source(spec.source, leg.finish(), error);
    if matches!(spec.source, Source::AlleleRegistry | Source::MyVariant)
        && source.reason == Some(Reason::OutOfScope)
    {
        source.set_status(biomcp_types::SourceStatus::Skipped(Some(
            Reason::OutOfScope,
        )));
    }
    found.sources.push(source);
    found.local = error.and_then(status::local);
    found.reason = error.and_then(status::reason);
    match result {
        Ok((rows, rejection)) => {
            admit_resolution(query, spec.source, rows, rejection, &mut found);
        }
        // The source error and its outcome were retained above.
        Err(_) => {
            if spec.source == Source::MyVariant && found.reason == Some(Reason::OutOfScope) {
                clinvar_registry(cx, query, deadline.after_stage(found.elapsed), &mut found);
            }
            return found;
        }
    }
    if !clinvar_registry(cx, query, deadline.after_stage(found.elapsed), &mut found)
        && found.rows.len() == 1
        && spec.source == Source::MyVariant
    {
        canonical(cx, deadline.after_stage(found.elapsed), &mut found);
    }
    found
}

fn admit_resolution(
    query: &VariantGet,
    source_kind: Source,
    rows: Vec<VariantHeader>,
    rejection: Option<biodata::Text>,
    found: &mut Identity,
) {
    found.rows = rows;
    if rejection.is_some() {
        found.reason = Some(Reason::Rejected);
        if let Some(source) = found.sources.first_mut() {
            source.set_status(biomcp_types::SourceStatus::Failed(Some(Reason::Rejected)));
        }
    }
    if let Some(rejection) = &rejection
        && query
            .input()
            .coordinate_validation(query.myvariant_build())
            .is_some()
    {
        found.problems.push(Problem {
            source: source_kind,
            record: None,
            field: format!("input: {rejection}").into(),
            code: biomcp_types::ProblemCode::ValueUnknown,
        });
    }
    found.rejection = rejection;
}

fn fallback_problem<T, E>(result: &Result<(Vec<VariantHeader>, T), E>) -> Problem {
    let qualified = result.as_ref().is_ok_and(|(rows, _)| {
        rows.iter()
            .flat_map(|row| row.identity.representations.iter())
            .any(|representation| representation.build() == Some(Build::GRCh37))
    });
    let field = if qualified {
        "assembly: no GRCh38 allele; used source GRCh37 allele"
    } else {
        "assembly: no GRCh38 allele; retried GRCh37 source index; allele assembly unknown"
    };
    Problem {
        source: Source::MyVariant,
        record: None,
        field: field.into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    }
}
/// A ClinVar variation that MyVariant has not indexed yet can still name its allele
/// through the registry's own ClinVar cross-reference; no allele is inferred locally.
/// Returns whether the registry was consulted.
fn clinvar_registry(
    cx: &Ctx<'_>,
    query: &VariantGet,
    deadline: Deadline<'_>,
    found: &mut Identity,
) -> bool {
    if !found.rows.is_empty()
        || found.rejection.is_some()
        || query.input().namespace() != biomcp_types::VariantNamespace::ClinVar
    {
        return false;
    }
    registry_alias(cx, query, deadline, found);
    true
}

pub(super) fn registry_alias(
    cx: &Ctx<'_>,
    query: &VariantGet,
    deadline: Deadline<'_>,
    found: &mut Identity,
) {
    let leg = cx
        .fetch
        .leg(&allele_registry::SPEC, deadline)
        .fresh(cx.fresh);
    let started = leg.remaining();
    let result = registry_lookup(&leg, query);
    found.elapsed += started.saturating_sub(leg.remaining());
    let report = leg.finish();
    let rows = match result {
        Ok(rows) => {
            found
                .sources
                .push(status::source(Source::AlleleRegistry, report, None));
            rows
        }
        Err(error) => {
            found
                .sources
                .push(status::source(Source::AlleleRegistry, report, Some(error)));
            found.local = found.local.or(status::local(error));
            found.reason = found.reason.or(status::reason(error));
            return;
        }
    };
    let mut aliases = Vec::new();
    let mut refused = false;
    for row in rows {
        match row {
            allele_registry::Resolution::Found(mapped) => {
                refused |= mapped.refusals == biomcp_adapters::Refusal::Refused;
                found.problems.extend(mapped.problems);
                aliases.push(mapped.value);
            }
            allele_registry::Resolution::Rejected(_) => {}
            allele_registry::Resolution::Refused(problems) => {
                refused = true;
                found.problems.extend(problems);
            }
        }
    }
    found.dropped |= refused;
    if !aliases.is_empty() && !refused {
        found.rows = aliases;
        found.resolver = Some(Source::AlleleRegistry);
        found.reason = None;
        found.error = None;
    }
}

fn registry_lookup(
    leg: &Leg<'_>,
    query: &VariantGet,
) -> Result<Vec<allele_registry::Resolution>, RequestError> {
    let native = query.input().source_id();
    let number = |prefix| {
        let bad_id = || biomcp_fetch::bad_reply(Source::AlleleRegistry, None);
        native
            .strip_prefix(prefix)
            .ok_or_else(bad_id)?
            .parse::<u64>()
            .map_err(|_| bad_id())
    };
    match query.input().namespace() {
        VariantNamespace::ClinVar => allele_registry::by_clinvar(leg, number("clinvar:")?),
        VariantNamespace::Rs => allele_registry::by_rsid(leg, number("rs")?),
        VariantNamespace::Chromosome => {
            allele_registry::chromosome_hgvs(leg, &native, query.myvariant_build())
                .map(|row| vec![row])
        }
        _ => Ok(Vec::new()),
    }
}
fn canonical(cx: &Ctx<'_>, deadline: Deadline<'_>, found: &mut Identity) {
    let [row] = found.rows.as_mut_slice() else {
        return;
    };
    let ids: Vec<_> = row
        .identity
        .ids
        .iter()
        .filter(|id| matches!(id, VariantId::Ca(_)))
        .collect();
    let [id] = ids.as_slice() else {
        return;
    };
    let leg = cx
        .fetch
        .leg(&allele_registry::SPEC, deadline)
        .fresh(cx.fresh);
    let started = leg.remaining();
    let result = allele_registry::by_id(&leg, &id.to_string());
    found.elapsed += started.saturating_sub(leg.remaining());
    let error = result.as_ref().err().copied();
    found
        .sources
        .push(status::source(Source::AlleleRegistry, leg.finish(), error));
    found.local = found.local.or(error.and_then(status::local));
    found.reason = error.and_then(status::reason);
    match result {
        Ok(allele_registry::Resolution::Found(mapped)) => {
            found.dropped |= mapped.refusals == biomcp_adapters::Refusal::Refused;
            found.problems.extend(mapped.problems);
            let identity = mapped.value.identity;
            let mut representations = row.identity.representations.to_vec();
            representations.extend(identity.representations);
            row.identity.representations = representations.into();
            let mut unchecked = row.identity.unchecked_representations.to_vec();
            unchecked.extend(identity.unchecked_representations);
            row.identity.unchecked_representations = unchecked.into();
        }
        Ok(allele_registry::Resolution::Rejected(_)) => found.reason = Some(Reason::Rejected),
        Ok(allele_registry::Resolution::Refused(problems)) => found.problems.extend(problems),
        Err(_) => (),
    }
}

/// Recover one candidate using its own source build or its single validated CAid.
pub(super) fn choice(
    row: &VariantHeader,
    myvariant_build: Option<Build>,
    problems: &mut Vec<Problem>,
) -> Option<(biomcp_types::Request, Source)> {
    use biomcp_types::{Request, VariantResolver, VariantSearch};
    let build = native_build(row);
    let mut input =
        crate::next::checked(row.record.entry.id.as_str().parse(), row.source, problems)?;
    if build.is_none() {
        let ids: Vec<_> = row
            .identity
            .ids
            .iter()
            .filter(|id| matches!(id, VariantId::Ca(_)))
            .collect();
        if let [id] = ids.as_slice() {
            input = crate::next::checked(
                biomcp_types::VariantInput::from_identity((*id).clone()),
                row.source,
                problems,
            )?;
        } else {
            let build = myvariant_build.filter(|_| row.source == Source::MyVariant);
            let query = crate::next::checked(
                VariantSearch::source_record(&input, build),
                row.source,
                problems,
            )?;
            return Some((Request::SearchVariant(query), Source::MyVariant));
        }
    }
    let query = crate::next::checked(
        VariantGet::new(input, VariantResolver::Car, build),
        row.source,
        problems,
    )?;
    let source = super::source(&query).source;
    Some((Request::GetVariant(query), source))
}

pub(super) fn requested(query: &VariantGet) -> bool {
    query.sections().iter().any(|section| {
        matches!(
            section,
            biomcp_types::VariantSection::Population | biomcp_types::VariantSection::All
        )
    })
}

/// Explain the exact source key and the shared conversion command when no join exists.
pub(super) fn missing(source: Source) -> Problem {
    let forms = match source {
        Source::ClinVar => "one clinvar:N or VCV accession",
        Source::Erepo | Source::Civic => "one CAid",
        Source::Gwas => "one rsID",
        Source::Cbioportal => biomcp_types::VariantRecurrenceQuery::INPUT_REQUIREMENT,
        Source::Gnomad => {
            return Problem {
                source,
                record: None,
                field: concat!(
                    "input: no unique source-qualified GRCh38 allele or registry ",
                    "gnomAD v4 cross-reference; population lookup cannot proceed for this allele"
                )
                .into(),
                code: biomcp_types::ProblemCode::ValueUnknown,
            };
        }
        _ => {
            "one exact source-qualified allele (CAid or reference-qualified genomic HGVS) with the source's required annotations"
        }
    };
    Problem {
        source,
        record: None,
        field: format!(
            "input: requires {forms}; convert with get variant <ID> and select an exact candidate"
        )
        .into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    }
}

/// An assembly belongs to its source expression, never to the whole candidate.
pub(super) fn native_build(row: &VariantHeader) -> Option<biodata::Build> {
    row.identity
        .representations
        .iter()
        .find_map(|representation| {
            (representation.source == row.source.text()
                && representation.expression.value().as_str() == row.record.entry.id.as_str())
            .then_some(representation.build())
            .flatten()
        })
}
