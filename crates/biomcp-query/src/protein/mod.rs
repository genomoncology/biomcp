//! Exact reviewed-human protein discovery and cards; no clinical interpretation.
mod get;
mod next;
mod relations;
mod search;
mod sections;
mod sequence;
use crate::Outcome;
pub(super) use crate::status::empty;
pub(crate) use get::get;
pub(crate) use search::search;

/// Page checked native feature rows on their own sequence identity.
pub(crate) fn features(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinFeaturesQuery) -> Outcome {
    relations::run(cx, relations::Selection::Features(q.clone()))
}
/// Page native alternative products without constructing their sequences.
pub(crate) fn isoforms(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinRelationQuery) -> Outcome {
    relations::run(cx, relations::Selection::Isoforms(q.clone()))
}
/// Page native structure references and source properties.
pub(crate) fn structures(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinRelationQuery) -> Outcome {
    relations::run(cx, relations::Selection::Structures(q.clone()))
}
/// Read a whole direct sequence under its exact source identity.
pub(crate) fn sequence(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinSequenceQuery) -> Outcome {
    sequence::run(cx, q)
}
mod source_relations;
mod source_sections;
/// Read complete native InterPro match rows without changing their entry types.
pub(crate) fn domains(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinDomainsQuery) -> Outcome {
    source_relations::run(cx, source_relations::Selection::Domains(q.clone()))
}
/// Read exact participant-admitted Complex Portal headers.
pub(crate) fn complexes(cx: &crate::Ctx<'_>, q: &biomcp_types::ProteinRelationQuery) -> Outcome {
    source_relations::run(cx, source_relations::Selection::Complexes(q.clone()))
}
/// Page original participants of one exact containing complex.
pub(crate) fn complex_members(
    cx: &crate::Ctx<'_>,
    q: &biomcp_types::ProteinComplexMembersQuery,
) -> Outcome {
    source_relations::run(cx, source_relations::Selection::Members(q.clone()))
}

fn reply_problem(
    out: &mut Outcome,
    source: biomcp_types::Source,
    id: &biodata::UniProtIsoform,
    error: biomcp_fetch::RequestError,
) {
    if matches!(error, biomcp_fetch::RequestError::Source(e) if matches!(e.reason, biomcp_types::Reason::Disabled | biomcp_types::Reason::NoKey))
    {
        return;
    }
    crate::status::append(
        &mut out.problems,
        [biomcp_types::Problem {
            source,
            record: biodata::Text::new(id.as_str()).ok(),
            field: "reply".into(),
            code: biomcp_types::ProblemCode::ValueUnknown,
        }],
    );
}

/// A gene symbol shaped like an accession, such as P2RY12, names the one protein HGNC links to
/// the gene when UniProt holds no active entry under it, by the one HGNC rule (1421). The reply
/// then carries HGNC's report and UniProt's read of that accession, with a notice.
fn symbol_entry(
    cx: &crate::Ctx<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    accession: &biodata::UniProtIsoform,
    out: &mut Outcome,
) -> Option<Result<biomcp_adapters::uniprot::Lookup, biomcp_fetch::RequestError>> {
    use biomcp_adapters::{hgnc, uniprot};
    use biomcp_types::Source;
    // An accession not shaped like a gene symbol is never read as one (1421).
    let symbol_shaped = accession.as_str().parse::<biodata::GeneSymbol>().is_ok();
    if cx.fetch.disabled(Source::Hgnc) || !symbol_shaped {
        return None;
    }
    let hgnc_leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let named = crate::gene::named_genes(&hgnc_leg, accession.as_str());
    let links = match &named {
        Ok(named) => match named.value.as_slice() {
            [(gene, _)] => gene.uniprot.clone(),
            _ => Box::default(),
        },
        // HGNC's failure is the answer's: whether the symbol names a gene is unknown.
        Err(error) => {
            out.sources.push(crate::status::source(
                Source::Hgnc,
                hgnc_leg.finish(),
                Some(*error),
            ));
            return Some(Err(*error));
        }
    };
    let [link] = links.as_ref() else {
        return None;
    };
    let id = biodata::UniProtIsoform::new(link.as_str())?;
    out.sources
        .push(crate::status::source(Source::Hgnc, hgnc_leg.finish(), None));
    let leg = cx.fetch.leg(&uniprot::SPEC, deadline).fresh(cx.fresh);
    let found = uniprot::lookup(&leg, &id);
    let mut source =
        crate::status::source(Source::UniProt, leg.finish(), found.as_ref().err().copied());
    source.guide(format!(
        "{accession} is an HGNC gene symbol, not a UniProt accession; this answer is for the \
         gene's protein {id}."
    ));
    out.sources
        .retain(|report| report.source != Source::UniProt);
    out.sources.push(source);
    Some(found)
}

fn merge_notice(
    asked: &biodata::UniProtIsoform,
    primary: &biodata::UniProtIsoform,
) -> Option<String> {
    (asked != primary)
        .then(|| format!("UniProt redirected secondary accession {asked} to {primary}."))
}

fn scope_message(
    scope: biomcp_adapters::uniprot::Scope,
) -> (biomcp_types::ErrorMessage, &'static str) {
    use biomcp_adapters::uniprot::Scope;
    use biomcp_types::ErrorMessage;
    match scope {
        Scope::NonHuman => (ErrorMessage::ProteinNonHuman, "is non-human"),
        Scope::Unreviewed => (ErrorMessage::ProteinAccessionUnreviewed, "is unreviewed"),
        Scope::Deleted => (ErrorMessage::ProteinDeleted, "was deleted"),
    }
}

fn refuse(out: &mut Outcome, argument: &str, message: biomcp_types::ErrorMessage) {
    use biomcp_types::{ReplyData, UsageArguments, UsageError};
    out.body = ReplyData::Usage(UsageError::Arguments(UsageArguments {
        argument: Some(argument.into()),
        message: Some(message),
        ..Default::default()
    }));
}
