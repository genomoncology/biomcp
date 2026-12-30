//! Source assertions with independent row paging and exact record selection.
use crate::{Ctx, Outcome, status};
use biodata::{AssertionDetail, AssertionKind, ClinVarVariationId, ClinvarIncluded, VariantId};
use biomcp_fetch::Deadline;
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    AssertionSource, PageInfo, Reason, Request, Section, StepKind, VariantAssertion,
    VariantAssertions, VariantAssertionsGet, VariantGet, VariantHeader,
};
use std::collections::BTreeSet;
pub(crate) fn get(cx: &Ctx<'_>, query: &VariantAssertionsGet) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let result = resolved(cx, query, deadline);
    command.finish(deadline.remaining());
    let (section, sources, mut problems, local, dropped) = match result {
        Ok(value) => value,
        Err(AmbiguousClinvar(ids)) => return ambiguous_request(query, ids),
    };
    let conversion = matches!(
        section,
        Section::Unavailable {
            reason: Reason::NoJoinId,
            ..
        }
    )
    .then(|| conversion(query, &mut problems))
    .flatten();
    let (status, body) = match section {
        Section::Data { data, .. } => (crate::status::item_status(true, false, dropped), data),
        Section::Empty { .. } => (
            crate::status::item_status(dropped, false, dropped),
            empty(query),
        ),
        _ => (crate::status::item_status(false, true, false), empty(query)),
    };
    let next = body
        .next
        .clone()
        .map(|q| {
            crate::next::Step::run(
                StepKind::Page,
                &[q.source().source()],
                Request::VariantAssertions(q),
                false,
            )
        })
        .into_iter()
        .chain(conversion)
        .collect();
    crate::status::finish(
        [status],
        crate::status::Parts {
            dropped,
            body: body.with_query(query.clone()),
            page: None,
            sources,
            problems,
            next,
            local,
        },
    )
}
fn ambiguous_request(query: &VariantAssertionsGet, ids: BTreeSet<ClinVarVariationId>) -> Outcome {
    let source = query.source().source();
    let mut problems = Vec::new();
    let mut next = Vec::new();
    let mut values = Vec::new();
    for id in ids {
        if let Some(input) = crate::next::checked(
            biomcp_types::VariantInput::from_identity(VariantId::ClinVarVariation(id)),
            source,
            &mut problems,
        ) {
            values.push(input.text().clone());
            next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[source],
                Request::VariantAssertions(query.with_input(input)),
                false,
            ));
        }
    }
    if values.is_empty() {
        values = vec![
            biodata::text!("clinvar:<Variation ID>"),
            biodata::text!("VCV accession"),
        ];
        next.extend(conversion(query, &mut problems));
    }
    let error = biomcp_types::UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some("input".into()),
        message: Some(biomcp_types::ErrorMessage::ClinvarAssertionsAmbiguous),
        valid_values: Some(values.into()),
        next: Vec::new(),
    });
    let mut out = status::ready(biomcp_types::ReplyData::Usage(error));
    out.next = next;
    out.problems = problems;
    out
}

/// The caller's unchanged input is the one a variant lookup can turn into a source key.
fn conversion(
    query: &VariantAssertionsGet,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<crate::next::Step> {
    let lookup = crate::next::checked(
        VariantGet::new(
            query.input().clone(),
            biomcp_types::VariantResolver::Car,
            query.build(),
        ),
        query.source().source(),
        problems,
    )?;
    let source = super::source(&lookup).source;
    Some(crate::next::Step::run(
        StepKind::Configure,
        &[source],
        Request::GetVariant(lookup),
        false,
    ))
}
/// Section hooks receive one candidate; source input IDs can be checked caller selectors.
pub(super) fn section(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidates: &[VariantHeader],
    deadline: Deadline<'_>,
    source: AssertionSource,
) -> super::sections::Result<VariantAssertions> {
    let id = if let [candidate] = candidates {
        if let Some(requested) = candidate
            .requested
            .as_ref()
            .filter(|id| native_id(source, id))
        {
            Some(requested)
        } else if source == AssertionSource::Erepo {
            candidate
                .identity
                .ids
                .iter()
                .find(|id| native_id(source, id))
        } else {
            match select(source, candidates) {
                Selection::Found(id) => Some(id),
                Selection::Missing => None,
                Selection::Ambiguous => return ambiguous_clinvar(),
            }
        }
    } else {
        None
    };
    let Some(id) = id else {
        return (
            Section::unavailable(source.source(), Reason::NoJoinId),
            Vec::new(),
            Vec::new(),
            None,
            false,
        );
    };
    let q = match VariantAssertionsGet::from_identity(
        id.clone(),
        query.assertion_limit(source),
        query.section_offset(),
        query.clinvar_kind(),
    ) {
        Ok(query) => query,
        Err(_) => {
            return (
                Section::unavailable(source.source(), Reason::NoJoinId),
                Vec::new(),
                Vec::new(),
                None,
                false,
            );
        }
    };
    read(cx, &q, deadline)
}
struct AmbiguousClinvar(BTreeSet<ClinVarVariationId>);

fn ambiguous_ids(rows: &[VariantHeader]) -> AmbiguousClinvar {
    let ids = rows
        .iter()
        .flat_map(|row| row.identity.ids.iter())
        .filter_map(|id| match id {
            VariantId::ClinVarVariation(id) => Some(*id),
            _ => None,
        })
        .collect();
    AmbiguousClinvar(ids)
}

fn resolved(
    cx: &Ctx<'_>,
    query: &VariantAssertionsGet,
    deadline: Deadline<'_>,
) -> Result<super::sections::Result<VariantAssertions>, AmbiguousClinvar> {
    let native = query
        .input()
        .identity()
        .is_some_and(|id| native_id(query.source(), id));
    if native {
        return Ok(read(cx, query, deadline));
    }
    let identity = match VariantGet::new(
        query.input().clone(),
        biomcp_types::VariantResolver::Car,
        query.build(),
    ) {
        Ok(identity) => identity,
        Err(_) => return Ok(missing(query, Vec::new(), Vec::new(), None, false)),
    };
    let mut found = super::identity::read(cx, &identity, deadline);
    // A selected VCV is the caller's own archive. A known CAid can answer independently.
    let selected = matches!(query.assertion(), Some(biomcp_types::AssertionId::Vcv(_)));
    let independent = query.source() == AssertionSource::Erepo
        && matches!(select(query.source(), &found.rows), Selection::Found(_));
    if !selected && !independent {
        let failure = super::stated::join(cx, &identity, Some(query), deadline, &mut found);
        if query.source() == AssertionSource::Clinvar
            && let Some(section) = checked_section(query, &mut found, failure)
        {
            return Ok((
                section,
                found.sources,
                found.problems,
                found.local,
                found.dropped,
            ));
        }
    }
    let id = match select(query.source(), &found.rows) {
        Selection::Found(id) => id,
        Selection::Ambiguous if query.source() == AssertionSource::Clinvar => {
            return Err(ambiguous_ids(&found.rows));
        }
        Selection::Missing | Selection::Ambiguous => {
            return Ok(missing(
                query,
                found.sources,
                found.problems,
                found.local,
                found.dropped,
            ));
        }
    };
    let input = match biomcp_types::VariantInput::from_identity(id.clone()) {
        Ok(input) => input,
        Err(_) => return Ok(unreadable_selector(query.source(), found)),
    };
    let converted = query.with_input(input);
    let stage = deadline.after_stage(found.elapsed);
    let (section, sources, problems, local, dropped) = if independent {
        let mut result = missing(query, Vec::new(), Vec::new(), None, false);
        super::stated::alongside(cx, &identity, Some(query), deadline, &mut found, || {
            result = read(cx, &converted, stage);
        });
        result
    } else {
        read(cx, &converted, stage)
    };
    found.sources.extend(sources);
    found.problems.extend(problems);
    Ok((
        section,
        found.sources,
        found.problems,
        found.local.or(local),
        found.dropped || dropped,
    ))
}

fn checked_section(
    query: &VariantAssertionsGet,
    found: &mut super::identity::Identity,
    failure: Option<Reason>,
) -> Option<Section<VariantAssertions>> {
    if let [row] = found.rows.as_mut_slice()
        && let Some(section) = row.sections.as_mut().and_then(|s| s.clinvar.take())
    {
        return Some(section);
    }
    // A usage error cannot carry source outcomes. Disclose a failed refresh instead.
    failure.map(|reason| Section::unavailable(query.source().source(), reason))
}

fn native_id(source: AssertionSource, id: &VariantId) -> bool {
    matches!(
        (source, id),
        (
            AssertionSource::Clinvar,
            VariantId::ClinVarVariation(_) | VariantId::Vcv(_)
        ) | (AssertionSource::Erepo, VariantId::Ca(_))
    )
}

enum Selection<'a> {
    Found(&'a VariantId),
    Missing,
    Ambiguous,
}

fn select(source: AssertionSource, candidates: &[VariantHeader]) -> Selection<'_> {
    if candidates.len() > 1 {
        return Selection::Ambiguous;
    }
    let [row] = candidates else {
        return Selection::Missing;
    };
    let ids = row
        .identity
        .ids
        .iter()
        .filter(|id| native_id(source, id))
        .filter(|id| !restated(id, &row.identity.ids))
        .collect::<BTreeSet<_>>();
    if ids.len() > 1 {
        return Selection::Ambiguous;
    }
    ids.into_iter()
        .next()
        .map_or(Selection::Missing, Selection::Found)
}

/// Whether a VCV accession only restates a ClinVar variation the row also has: ClinVar numbers
/// both alike, so clinvar:7211 and VCV000007211 are one record.
fn restated(id: &VariantId, ids: &[VariantId]) -> bool {
    let VariantId::Vcv(vcv) = id else {
        return false;
    };
    let number = vcv.get().to_string();
    ids.iter()
        .any(|id| matches!(id, VariantId::ClinVarVariation(id) if id.get().to_string() == number))
}

fn unreadable_selector(
    source: AssertionSource,
    mut found: super::identity::Identity,
) -> super::sections::Result<VariantAssertions> {
    let provider = found
        .sources
        .first_mut()
        .map_or(source.source(), |outcome| {
            outcome.set_status(biomcp_types::SourceStatus::Failed(Some(Reason::BadReply)));
            outcome.source
        });
    found.problems.push(biomcp_types::Problem {
        source: provider,
        record: None,
        field: "identity.assertions_selector".into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    });
    (
        Section::unavailable(source.source(), Reason::BadReply),
        found.sources,
        found.problems,
        found.local,
        true,
    )
}

fn ambiguous_clinvar() -> super::sections::Result<VariantAssertions> {
    super::scope::section(
        AssertionSource::Clinvar.source(),
        "ClinVar assertions require one allele and one ClinVar Variation ID or VCV accession. This input produced multiple candidates.",
    )
}
fn missing(
    query: &VariantAssertionsGet,
    sources: Vec<biomcp_types::SourceOutcome>,
    mut problems: Vec<biomcp_types::Problem>,
    local: Option<biomcp_fetch::RequestError>,
    dropped: bool,
) -> super::sections::Result<VariantAssertions> {
    problems.push(super::identity::missing(query.source().source()));
    (
        Section::unavailable(query.source().source(), Reason::NoJoinId),
        sources,
        problems,
        local,
        dropped,
    )
}
pub(super) fn archive_section(
    query: &VariantAssertionsGet,
    archive: biomcp_adapters::clinvar::Assertions,
) -> Section<VariantAssertions> {
    let record = match archive.archive {
        Ok(Some(vcv)) => archived(vcv),
        Ok(None) => None,
        // An archive ClinVar served unreadably still names the asked record.
        Err(_) => biomcp_types::SourceRecord::asked(None, query.input().source_id().as_ref()),
    };
    let data = page(query, archive.rows, archive.included_only, archive.label);
    section_data(query, data, record)
}

fn section_data(
    query: &VariantAssertionsGet,
    data: VariantAssertions,
    record: Option<biomcp_types::SourceRecord>,
) -> Section<VariantAssertions> {
    let source = query.source().source();
    if data.page.total == 0 && data.included_only.is_none() {
        Section::Empty { source, record }
    } else {
        Section::Data { source, data }
    }
}

fn fetch_source(
    leg: &biomcp_fetch::Leg<'_>,
    query: &VariantAssertionsGet,
) -> Result<biomcp_adapters::Mapped<Section<VariantAssertions>>, biomcp_fetch::RequestError> {
    let native = query.input().source_id();
    let input = native.as_ref();
    let selection = query
        .assertion()
        .map(|id| (id, query.version().map(|v| v.as_str())));
    match query.source() {
        AssertionSource::Clinvar => biomcp_adapters::clinvar::assertions(
            leg,
            input.strip_prefix("clinvar:").unwrap_or(input),
            query.input().versioned_vcv(),
            selection,
        )
        .map(|mapped| biomcp_adapters::Mapped {
            value: archive_section(query, mapped.value),
            problems: mapped.problems,
            refusals: mapped.refusals,
        }),
        AssertionSource::Erepo => {
            biomcp_adapters::erepo::assertions(leg, input, selection).map(|mapped| {
                let data = page(query, mapped.value, None, Default::default());
                biomcp_adapters::Mapped {
                    value: section_data(query, data, None),
                    problems: mapped.problems,
                    refusals: mapped.refusals,
                }
            })
        }
    }
}

fn read(
    cx: &Ctx<'_>,
    query: &VariantAssertionsGet,
    deadline: Deadline<'_>,
) -> super::sections::Result<VariantAssertions> {
    let spec = match query.source() {
        AssertionSource::Clinvar => &biomcp_adapters::clinvar::SPEC,
        AssertionSource::Erepo => &biomcp_adapters::erepo::SPEC,
    };
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let result = fetch_source(&leg, query);
    let error = result.as_ref().err().copied();
    let mut outcome = status::source(spec.source, leg.finish(), error);
    if spec.source == biomcp_types::Source::Erepo {
        outcome.guide("Excludes assertions without a CAid.");
    }
    let mut dropped = false;
    let mut problems = Vec::new();
    let section = match result {
        Ok(mapped) => {
            dropped = mapped.refusals == biomcp_adapters::Refusal::Refused;
            problems = mapped.problems;
            mapped.value
        }
        Err(error) => Section::unavailable(
            spec.source,
            crate::status::reason(error).unwrap_or(biomcp_types::Reason::Unavailable),
        ),
    };
    (
        section,
        vec![outcome],
        problems,
        error.and_then(status::local),
        dropped,
    )
}
/// The Variation ID record of the archive ClinVar served.
fn archived(vcv: biodata::VcvId) -> Option<biomcp_types::SourceRecord> {
    biomcp_types::SourceRecord::asked(None, format_args!("clinvar:{}", vcv.get()))
}

/// A ClinVar Variation ID whose ClinVar section found no archive names no variation, so the
/// reply is absent, as the same ID without a section is (1416).
pub(super) fn absent_variation(query: &VariantGet, candidates: &[VariantHeader]) -> bool {
    matches!(
        query.input().namespace(),
        biomcp_types::VariantNamespace::ClinVar
    ) && matches!(
        candidates
            .first()
            .and_then(|candidate| candidate.sections.as_ref())
            .and_then(|sections| sections.clinvar.as_ref()),
        Some(Section::Empty { record: None, .. })
    )
}

pub(super) fn page(
    query: &VariantAssertionsGet,
    mut rows: Vec<VariantAssertion>,
    included_only: Option<ClinvarIncluded>,
    label: biodata::ClinvarVariationTitle,
) -> VariantAssertions {
    if let Some(id) = query.assertion() {
        let id = id.to_string();
        rows.retain(|r| {
            r.assertion.attribution().is_some_and(|a| {
                a.record.as_ref().map(|record| record.as_str()) == Some(id.as_str())
                    && query
                        .version()
                        .is_none_or(|v| a.version.as_ref() == Some(v))
            })
        });
    }
    if let Some(kind) = query.kind() {
        rows.retain(|r| r.assertion.kind == kind.assertion_kind());
    }
    let total = rows.len() as u64;
    let mut rows = rows
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect::<Vec<_>>();
    if query.assertion().is_none() {
        for row in &mut rows {
            let row = &mut row.assertion;
            if let Some(statement) = &mut row.statement {
                row.detail = row
                    .detail
                    .take()
                    .filter(|detail| {
                        row.kind == AssertionKind::Rcv
                            && (statement.condition.is_none()
                                || detail.conditions.iter().any(|condition| {
                                    condition.id.is_none() && condition.accession.is_some()
                                }))
                    })
                    .map(|detail| {
                        let mut record = AssertionDetail::default();
                        record.conditions = detail.conditions;
                        record.conditions_missing = detail.conditions_missing;
                        record
                    });
                statement.citations = Box::default();
                // A summary without a document ID has no detail view for its criteria.
                if row.kind != AssertionKind::Erepo || row.record.is_some() {
                    statement.criteria = Box::default();
                }
            }
        }
    }
    let returned = rows.len() as u32;
    VariantAssertions {
        total,
        label: Box::new(label),
        assertions: rows.into(),
        included_only,
        page: PageInfo {
            offset: query.offset(),
            returned,
            total,
            pool: None,
            truncated: None,
        },
        next: ((query.offset() as u64 + returned as u64) < total)
            .then(|| query.at_offset(query.offset() + returned)),
    }
}
fn empty(query: &VariantAssertionsGet) -> VariantAssertions {
    VariantAssertions {
        total: 0,
        label: Box::default(),
        assertions: Box::default(),
        included_only: None,
        page: PageInfo {
            offset: query.offset(),
            returned: 0,
            total: 0,
            pool: None,
            truncated: None,
        },
        next: None,
    }
}
