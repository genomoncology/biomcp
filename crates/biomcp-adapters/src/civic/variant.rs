//! Molecular-profile lookups use source allele identities, never name-derived equivalence.
use super::variant_filter::evidence_filtered;
use super::variant_request::request;
use super::{GENES, Named, variant_map as map, variant_raw as raw};
use crate::Mapped;
use biodata::{Text, VariantId};
use biomcp_fetch::Input;

use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    CivicMembership, PageInfo, Reason, Source, VariantCivic, VariantGet, VariantHeader,
    VariantNamespace,
};

/// Read one bounded profile page or a selected native evidence/assertion cursor page.
///
/// When no CIViC profile carries the requested allele, CIViC variants that state the same
/// protein change on the same transcript are joined instead, marked by protein membership;
/// their continuations name CIViC's allele. An empty join carries a problem: field `hgvs_p`
/// when no protein change could be searched, `hgvs_p.civic_protein_search` when the search
/// found no CIViC variant.
pub fn variant(
    leg: &Leg<'_>,
    query: &VariantGet,
    candidate: &VariantHeader,
) -> Result<Mapped<VariantCivic>, RequestError> {
    if query.input().namespace() == VariantNamespace::CivicProfile {
        return match profile_id(leg, query)? {
            Named::Profile(id) if query.civic_profile().is_none_or(|profile| profile == id) => {
                profiles(leg, query, None, Some(id))
            }
            Named::Near { names, total } => Ok(map::near(query, &names, total)),
            Named::Profile(_) => Ok(map::empty()),
        };
    }
    let allele = allele(candidate).ok_or_else(|| failure(Reason::NoJoinId))?;
    let exact_query = query
        .for_candidate(allele.parse().map_err(|_| failure(Reason::BadReply))?)
        .map_err(|_| failure(Reason::BadReply))?;
    let exact = profiles(
        leg,
        &exact_query,
        Some(&allele),
        exact_query.civic_profile(),
    )?;
    if exact.value.page.total > 0 {
        return Ok(exact);
    }
    let (searched, others) = super::variant_protein::alleles(leg, candidate, &allele)?;
    for other in others {
        // Continuations name CIViC's own allele, whose exact join reaches the same profile.
        let other_query = query
            .for_candidate(other.parse().map_err(|_| failure(Reason::BadReply))?)
            .map_err(|_| failure(Reason::BadReply))?;
        let mut found = profiles(leg, &other_query, Some(&other), other_query.civic_profile())?;
        if found.value.page.total > 0 {
            for profile in found.value.profiles.iter_mut() {
                if matches!(profile.membership, CivicMembership::Exact) {
                    profile.membership = CivicMembership::Protein;
                }
            }
            return Ok(found);
        }
    }
    // An empty page alone would read as no CIViC evidence; say how far the join could look.
    let mut exact = exact;
    exact.problems.push(biomcp_types::Problem {
        source: Source::Civic,
        record: None,
        field: if searched {
            "hgvs_p.civic_protein_search"
        } else {
            "hgvs_p"
        }
        .into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    });
    Ok(exact)
}
/// The CAid an allele candidate joins CIViC profiles by; `None` when it has none.
pub fn allele(candidate: &VariantHeader) -> Option<String> {
    candidate
        .identity
        .ids
        .iter()
        .chain(candidate.requested.iter())
        .find(|id| matches!(id, VariantId::Ca(_)))
        .map(ToString::to_string)
}
/// The CIViC profile a profile-ID or name input names, or the near names when none matches.
fn profile_id(leg: &Leg<'_>, query: &VariantGet) -> Result<Named, RequestError> {
    match query.input().civic_profile_id() {
        Some(id) => Ok(Named::Profile(id)),
        None => super::variant_profile::named(leg, query.input().text()),
    }
}
/// How a selected `civic_profile` stands against the profile the input names.
#[derive(Debug)]
pub enum ProfileMatch {
    /// No profile is selected, or the selected profile is the input's.
    Same,
    /// The input names another profile, whose ID this carries.
    Other(Text),
    /// No CIViC profile has the input's name, so no selected profile belongs to it.
    Missing,
}
/// Check a selected `civic_profile` against the profile the input names.
pub fn other_profile(leg: &Leg<'_>, query: &VariantGet) -> Result<ProfileMatch, RequestError> {
    let Some(selected) = query.civic_profile() else {
        return Ok(ProfileMatch::Same);
    };
    match profile_id(leg, query)? {
        Named::Profile(id) if id == selected => Ok(ProfileMatch::Same),
        Named::Profile(id) => Text::new(&id.to_string())
            .map(ProfileMatch::Other)
            .map_err(|_| failure(Reason::BadReply)),
        Named::Near { .. } => Ok(ProfileMatch::Missing),
    }
}
/// An allele join with no selected profile pages its profiles single-variant first.
fn profiles(
    leg: &Leg<'_>,
    query: &VariantGet,
    allele: Option<&str>,
    profile: Option<u64>,
) -> Result<Mapped<VariantCivic>, RequestError> {
    match (allele, profile) {
        (Some(allele), None) => super::variant_order::page(leg, query, allele),
        _ => read(leg, query, allele, profile),
    }
}
/// One profile page in CIViC's native order, or the selected profile.
pub(super) fn read(
    leg: &Leg<'_>,
    query: &VariantGet,
    allele: Option<&str>,
    profile: Option<u64>,
) -> Result<Mapped<VariantCivic>, RequestError> {
    let mut after = None;
    let mut offset = 0;
    let mut partial = false;
    loop {
        let body = request(query, allele, profile, after.as_ref());
        let reply: raw::Profiles = leg
            .call(
                &GENES,
                Input::json(&[], &body),
                biomcp_fetch::Read::json().cache_if(&|page: &raw::Profiles| {
                    !page.has_errors()
                        && page.matches(allele, profile)
                        && page.progresses(query, after.as_ref())
                }),
            )?
            .value;
        if !reply.progresses(query, after.as_ref()) {
            return Err(failure(Reason::BadReply));
        }
        if allele.is_none() && !reply.matches(allele, profile) {
            return Err(failure(Reason::BadReply));
        }
        if reply.has_errors() && reply.data.molecular_profiles.nodes.is_empty() {
            return Err(failure(Reason::BadReply));
        }
        partial |= reply.has_errors();
        let connection = reply.data.molecular_profiles;
        if profile.is_some()
            || offset >= query.section_offset()
            || !connection.page_info.has_next_page
        {
            let mut connection = connection;
            if evidence_filtered(query) {
                super::variant_filter::apply(leg, query, &mut connection)?;
            }
            let mut mapped = map::page(connection, query, allele, profile)?;
            if partial {
                mapped.problems.push(biomcp_types::Problem {
                    source: Source::Civic,
                    record: None,
                    field: "graphql.errors".into(),
                    code: biomcp_types::ProblemCode::ValueUnknown,
                });
            }
            return Ok(mapped);
        }
        if connection.nodes.is_empty() || connection.page_info.end_cursor == after {
            return Err(failure(Reason::BadReply));
        }
        offset += connection.nodes.len() as u32;
        after = connection.page_info.end_cursor;
    }
}
pub(super) fn bounds(offset: u32, returned: usize, total: u64) -> PageInfo {
    PageInfo {
        offset,
        returned: returned as u32,
        total,
        pool: None,
        truncated: None,
    }
}
pub(super) fn failure(reason: Reason) -> RequestError {
    biomcp_fetch::SourceError {
        source: Source::Civic,
        reason,
        status: None,
        tls_cause: None,
        retry_after: None,
    }
    .into()
}
