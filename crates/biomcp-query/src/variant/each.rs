//! The asked sections for each of a few candidates (1665). A gene and protein change that two or
//! three DNA changes make, such as MEFV M694V, gets the section for each, as an rsID with several
//! alleles does, so nobody has to choose one before seeing what differs. More are only listed.
use super::{identity, population, sections};
use crate::{Ctx, Outcome, status};
use biodata::VariantId;
use biomcp_fetch::Deadline;
use biomcp_types::{Reason, Source, VariantGet, VariantHeader, VariantSection};

/// The most candidates whose sections one reply reads.
const MOST: usize = 3;

/// Whether the reply holds every candidate, and few enough to read the asked sections of each.
pub(super) fn few(query: &VariantGet, shown: usize, total: u64) -> bool {
    !query.sections().is_empty() && (2..=MOST).contains(&shown) && total == shown as u64
}

/// Read the sections of each candidate, under its own exact query when it has one. Returns
/// whether some section could not be read. A candidate costs one request a section, and one more
/// when a section joins on what the ClinGen Allele Registry holds.
pub(super) fn read<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    rows: &mut [VariantHeader],
    exact: impl Fn(&VariantHeader) -> Option<VariantGet>,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> bool {
    let mut incomplete = false;
    let gnomad = identity::requested(query) && !cx.fetch.disabled(Source::Gnomad);
    for row in rows {
        let exact = exact(row);
        if joins_registry(query, gnomad, row)
            && !cx.fetch.disabled(Source::AlleleRegistry)
            && let Some(named) = exact.clone().or_else(|| by_clinvar(query, row))
        {
            incomplete |= register(cx, &named, row, deadline, out);
        }
        // An insertion or deletion needs further lookups; its own get, in next, makes them.
        let blocked = (gnomad && population::join(std::slice::from_ref(row)).is_none())
            .then_some(Reason::NoJoinId);
        let query = exact.as_ref().unwrap_or(query);
        let (sources, problems, local, short) =
            sections::apply(cx, query, std::slice::from_mut(row), deadline, blocked);
        out.sources.extend(sources);
        status::append(&mut out.problems, problems);
        out.local = out.local.or(local);
        incomplete |= short;
    }
    incomplete
}

/// Whether a section joins on the registry's allele ID or GRCh38 allele, which this row lacks.
fn joins_registry(query: &VariantGet, gnomad: bool, row: &VariantHeader) -> bool {
    let by_id = sections::selected(query)
        .any(|section| matches!(section, VariantSection::Civic | VariantSection::Erepo));
    let registered = row
        .identity
        .ids
        .iter()
        .any(|id| matches!(id, VariantId::Ca(_)));
    (by_id && !registered) || (gnomad && population::join(std::slice::from_ref(row)).is_none())
}

/// The lookup by the ClinVar variation the source states for a row with no exact query.
fn by_clinvar(query: &VariantGet, row: &VariantHeader) -> Option<VariantGet> {
    let id = row
        .identity
        .ids
        .iter()
        .find(|id| matches!(id, VariantId::ClinVarVariation(_)))?;
    super::names::rerun(query, id.clone(), Source::ClinVar, &mut Vec::new())
}

/// Add the allele ID and alleles the registry holds for this exact variant, with one request.
fn register<'a>(
    cx: &Ctx<'a>,
    named: &VariantGet,
    row: &mut VariantHeader,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> bool {
    let mut found = identity::Identity::default();
    identity::registry_alias(cx, named, *deadline, &mut found);
    *deadline = deadline.after_stage(found.elapsed);
    out.sources.append(&mut found.sources);
    status::append(&mut out.problems, found.problems);
    out.local = out.local.or(found.local);
    // Two alleles for one variant would be a guess.
    if let [allele] = found.rows.as_slice() {
        let mut ids = row.identity.ids.to_vec();
        for id in &allele.identity.ids {
            if matches!(id, VariantId::Ca(_)) && !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        row.identity.ids = ids.into();
        let mut representations = row.identity.representations.to_vec();
        representations.extend(allele.identity.representations.iter().cloned());
        row.identity.representations = representations.into();
    }
    found.dropped || found.reason.is_some()
}
