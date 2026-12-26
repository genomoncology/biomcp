//! Page-local exact sample observations with explicit cohort and source provenance.
use biomcp_types::ReplyBody;
mod matching;
use crate::{Ctx, Outcome, status};

use biomcp_adapters::cbioportal;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    Reason, Request, Source, SourceNotice, StepKind, VariantRecurrence, VariantRecurrenceQuery,
};
/// Read one native page without inventing an assayed denominator or selecting an ambiguous allele.
pub(crate) fn run(cx: &Ctx<'_>, query: &VariantRecurrenceQuery) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut out = crate::status::empty((empty()).with_query(query.clone()));
    if let Err(error) = execute(cx, query, deadline, &mut out) {
        out.local = status::local(error);
    }
    command.finish(deadline.remaining());
    out
}
fn empty() -> VariantRecurrence {
    VariantRecurrence {
        identity: None,
        matching_granularity: biomcp_types::RecurrenceGranularity::ExactGenomicAllele,
        entrez_gene_id: None,
        study: None,
        selected_sample_count: None,
        observed_sample_count: None,
        examined_rows: 0,
        all_pages_read: false,
        more: false,
        terms: biomcp_types::RecurrenceTerms {
            unverified: false,
            notice: cbioportal::SPEC.terms.name.into(),
            url: cbioportal::SPEC.terms.url.into(),
        },
    }
}
fn execute<'a>(
    cx: &Ctx<'a>,
    query: &VariantRecurrenceQuery,
    deadline: Deadline<'a>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    if crate::study::blocked(cx, query.study().as_str(), out) {
        return Ok(());
    }
    if cx.fetch.disabled(Source::Cbioportal) {
        let leg = cx.fetch.leg(&cbioportal::SPEC, deadline);
        let error = rejected(Source::Cbioportal, Reason::Disabled);
        out.sources.push(status::source(
            Source::Cbioportal,
            leg.finish(),
            Some(error),
        ));
        return Err(error);
    }
    if matching::pure_indel(query.input()) {
        outside_scope(out);
        return Ok(());
    }
    let Some(identity) = identity(cx, query, deadline, out)? else {
        outside_scope(out);
        return Ok(());
    };
    let Some(gene) = gene(cx, query, deadline, out)? else {
        return Ok(());
    };
    let leg = cx.fetch.leg(&cbioportal::SPEC, deadline).fresh(cx.fresh);
    let result = cbioportal::cohort(&leg, query)
        .and_then(|cohort| cbioportal::mutations(&leg, query, gene).map(|rows| (cohort, rows)));
    out.sources.push(status::source(
        Source::Cbioportal,
        leg.finish(),
        result.as_ref().err().copied(),
    ));
    let (cohort, rows) = result?;
    out.problems.extend(rows.problems);
    let window = rows.window;
    out.include_refusals(window.refusals());
    metadata(query, &cohort, out);
    let (count, uncomparable) = matching::count(&identity, &window.rows);
    if uncomparable > 0 {
        out.problems.push(matching::problem(
            Source::Cbioportal,
            query.study().as_str(),
            "mutation.exact_allele",
        ));
    }
    let uncomparable = uncomparable + (window.received() as usize - window.rows.len());
    notice_uncomparable(out, uncomparable);
    let more = window.has_more();
    let mut body = empty();
    body.identity = Some(identity);
    body.entrez_gene_id = Some(gene);
    body.study = Some(cohort.study);
    body.selected_sample_count = cohort.selected_sample_count;
    body.observed_sample_count = Some(count);
    body.examined_rows = window.received();
    body.all_pages_read = query.page() == 0 && !more;
    body.more = more;
    out.body = body.with_query(query.clone());
    let unavailable = uncomparable > 0
        || out
            .sources
            .iter()
            .any(|s| s.state != biomcp_types::SourceState::Ok);
    status::item(out, true, false, unavailable);
    if more && let Some(next) = query.next_page() {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::Cbioportal],
            Request::VariantRecurrence(next),
            false,
        ));
    }
    Ok(())
}

fn notice_uncomparable(out: &mut Outcome, count: usize) {
    if count > 0
        && let Some(source) = out
            .sources
            .iter_mut()
            .find(|s| s.source == Source::Cbioportal)
    {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: format!("Could not compare {count} mutation rows with the requested allele.")
                .into(),
            retry_after_seconds: None,
        });
    }
}

fn outside_scope(out: &mut Outcome) {
    out.sources.push(super::scope::outcome(
        Source::Cbioportal,
        &format!(
            "BioMCP's cBioPortal recurrence count requires {}.",
            VariantRecurrenceQuery::INPUT_REQUIREMENT
        ),
    ));
}

fn metadata(query: &VariantRecurrenceQuery, cohort: &cbioportal::Cohort, out: &mut Outcome) {
    out.problems.extend(cohort.problems.iter().cloned());
    out.include_refusals(cohort.refusals);
    if cohort.selected_sample_count.is_none() {
        out.problems.push(matching::problem(
            Source::Cbioportal,
            query.sample_set().as_str(),
            "sample_set.selected_sample_count",
        ));
    }
}

fn identity(
    cx: &Ctx<'_>,
    query: &VariantRecurrenceQuery,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<Option<biodata::Variant>, RequestError> {
    let q = biomcp_types::VariantGet::new(
        query.input().clone(),
        biomcp_types::VariantResolver::Car,
        query.build(),
    )
    .map_err(|_| rejected(Source::AlleleRegistry, Reason::Rejected))?;
    let spec = super::source(&q);
    let found = super::identity::read(cx, &q, deadline);
    out.sources.extend(found.sources);
    out.problems.extend(found.problems);
    out.dropped |= found.dropped;
    out.local = out.local.or(found.local);
    if let Some(error) = found.error {
        return Err(error);
    }
    let mut candidates = found.rows;
    let rejection = found.rejection;
    if let [candidate] = candidates.as_slice()
        && rejection.is_none()
    {
        let forms = &candidate.identity.representations;
        if forms.iter().any(matching::supported) {
            return Ok(Some(candidates.remove(0).identity));
        }
        if forms.iter().any(matching::pure_indel_form) {
            return Ok(None);
        }
    }
    out.problems
        .push(super::identity::missing(Source::Cbioportal));
    out.problems.push(matching::problem(
        spec.source,
        query.input().as_str(),
        "identity.exact_allele",
    ));
    if let Some(source) = out.sources.last_mut() {
        source.set_status(biomcp_types::SourceStatus::Failed(Some(Reason::Rejected)));
    }
    Err(rejected(spec.source, Reason::Rejected))
}
/// The cohort's gene by the one HGNC rule (1421): an alias reads its one approved gene; an alias
/// of several genes reads none and offers each; a failed lookup or unknown name is refused.
fn gene<'a>(
    cx: &Ctx<'a>,
    query: &VariantRecurrenceQuery,
    mut deadline: Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<biodata::NcbiGeneId>, RequestError> {
    let mut problems = Vec::new();
    let named = crate::gene::gene_name(cx, query.gene(), &mut deadline, &mut problems);
    status::append(&mut out.problems, problems);
    let found = match &named.name {
        crate::gene::GeneName::One(gene) => gene.entrez_id,
        crate::gene::GeneName::Several(genes) => {
            for gene in genes {
                out.next.push(crate::next::Step::run(
                    StepKind::Disambiguate,
                    &[Source::Cbioportal],
                    Request::VariantRecurrence(query.with_gene(gene.clone())),
                    cx.fresh,
                ));
            }
            // No cohort was read: the answer is the candidates, not a failure.
            status::item(out, true, false, true);
            named.settle(out, biodata::text!("/query/gene"));
            return Ok(None);
        }
        // No cohort is read for a gene name UniProt left unsettled either.
        crate::gene::GeneName::Failed if named.gap.is_some() => {
            status::item(out, true, false, true);
            named.settle(out, biodata::text!("/query/gene"));
            return Ok(None);
        }
        _ => None,
    };
    if let Some((source, reason)) = named.gap {
        status::missing(out, biodata::text!("/query/gene"), source, reason);
    }
    let failed = matches!(named.name, crate::gene::GeneName::Failed);
    let skipped = matches!(named.name, crate::gene::GeneName::Skipped);
    let mut source = named.source.unwrap_or_else(|| {
        biomcp_adapters::registry::outcome(
            Source::Hgnc,
            biomcp_types::SourceStatus::Skipped(Some(Reason::Disabled)),
        )
    });
    if let Some(unchecked) = named.unchecked {
        source.guide(unchecked);
    }
    out.sources.push(source);
    out.sources.extend(named.synonyms);
    if let Some(id) = found {
        return Ok(Some(id));
    }
    let reason = if skipped {
        Reason::Disabled
    } else if failed {
        out.sources
            .iter()
            .find(|s| s.source == Source::Hgnc)
            .and_then(|s| s.reason)
            .unwrap_or(Reason::Unavailable)
    } else {
        out.problems.push(matching::problem(
            Source::Hgnc,
            query.gene().as_str(),
            "gene.entrez_id",
        ));
        Reason::Rejected
    };
    Err(rejected(Source::Hgnc, reason))
}
fn rejected(source: Source, reason: Reason) -> RequestError {
    biomcp_fetch::SourceError {
        source,
        reason,
        status: None,
        tls_cause: None,
        retry_after: None,
    }
    .into()
}
