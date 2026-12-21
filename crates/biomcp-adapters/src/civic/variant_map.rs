pub(super) use super::variant_subject::{identity, member, profile, record, subject};
use super::{
    member_raw::ProfileFields,
    variant::{bounds, failure},
    variant_claim_page::{claim_pages, claims},
    variant_raw as raw,
};
use crate::{Mapped, mapped::Problems};
use biodata::PublisherRecord;
use biomcp_fetch::RequestError;
use biomcp_types::{CivicMembership, CivicProfile, Reason, Source, VariantCivic, VariantGet};

pub(super) fn empty() -> Mapped<VariantCivic> {
    Mapped {
        refusals: crate::Refusal::None,
        value: VariantCivic {
            total: 0,
            profiles: Box::default(),
            allele_profiles: Box::default(),
            page: bounds(0, 0, 0),
            next: None,
            near: Box::default(),
            near_total: 0,
        },
        problems: Vec::new(),
    }
}
/// An empty page offering the profiles whose names start with the input, out of `total`; a name
/// that makes no valid get is reported as a problem, so every offered get runs (1252).
pub(super) fn near(query: &VariantGet, names: &[Box<str>], total: u64) -> Mapped<VariantCivic> {
    let mut mapped = empty();
    mapped.value.near_total = total;
    let mut cx = Problems {
        source: Source::Civic,
        record: None,
        list: Vec::new(),
    };
    mapped.value.near = names
        .iter()
        .filter_map(|name| {
            cx.optional("molecular_profile.name", Some(query.for_profile_name(name)))
        })
        .collect();
    mapped.problems = cx.list;
    mapped
}
pub(super) fn page(
    raw: raw::Connection<raw::Profile>,
    query: &VariantGet,
    allele: Option<&str>,
    selected: Option<u64>,
) -> Result<Mapped<VariantCivic>, RequestError> {
    let consumed = raw.nodes.len();
    let mut cx = Problems {
        source: Source::Civic,
        record: None,
        list: Vec::new(),
    };
    let mut profiles = Vec::new();
    let mut refusals = crate::Refusal::None;
    for profile in raw.nodes {
        cx.record = None;
        if let Some(profile) = map(profile, query, allele, &mut cx, &mut refusals)? {
            profiles.push(profile);
        } else {
            refusals = crate::Refusal::Refused;
        }
    }
    let page = bounds(
        if selected.is_some() {
            0
        } else {
            query.section_offset()
        },
        profiles.len(),
        raw.total_count,
    );
    let next = if selected.is_none() && raw.page_info.has_next_page {
        Some(
            query.at_section_offset(
                query
                    .section_offset()
                    .checked_add(consumed as u32)
                    .ok_or_else(|| failure(Reason::TooLarge))?,
            ),
        )
    } else {
        None
    };
    Ok(Mapped {
        refusals,
        value: VariantCivic {
            total: page.total,
            profiles: profiles.into(),
            allele_profiles: Box::default(),
            page,
            next,
            near: Box::default(),
            near_total: 0,
        },
        problems: cx.list,
    })
}
fn map(
    raw: raw::Profile,
    query: &VariantGet,
    allele: Option<&str>,
    cx: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Result<Option<CivicProfile>, RequestError> {
    let Some(id) = identity(raw.id, "id", cx) else {
        return Ok(None);
    };
    cx.record = crate::mapped::record(id);
    if query
        .civic_profile()
        .is_some_and(|requested| requested != id)
    {
        cx.required::<()>("id", None);
        return Ok(None);
    }
    let own = ProfileFields {
        name: raw.name,
        raw_name: raw.raw_name,
        link: raw.link,
        is_complex: raw.is_complex,
        variants: raw.variants,
    };
    let Some((profile, exact, context_bad)) = profile(id, own, allele, cx, refusals) else {
        return Ok(None);
    };
    let membership = membership(allele, exact, context_bad, &profile.record, cx);
    let attached = membership != CivicMembership::Candidate;
    let (mut evidence_page, mut assertion_page) =
        claim_pages(&raw.evidence_items, &raw.assertions, query, id, attached)?;
    let mut statements = Vec::new();
    if attached {
        let (claims, evidence_returned) = claims(
            query.evidence_filter(),
            (raw.evidence_items.nodes, raw.assertions.nodes),
            profile.subject.as_ref(),
            context_bad,
            &profile.record.id,
            cx,
            refusals,
        );
        statements = claims;
        evidence_page.returned = evidence_returned;
        assertion_page.returned = statements.len() as u32 - evidence_returned;
    }
    Ok(Some(CivicProfile {
        profile,
        membership,
        evidence_count: raw.evidence_items.total_count,
        assertion_count: raw.assertions.total_count,
        statements: statements.into(),
        evidence_page,
        assertion_page,
    }))
}
fn membership(
    allele: Option<&str>,
    exact: bool,
    context_bad: bool,
    record: &PublisherRecord,
    cx: &mut Problems,
) -> CivicMembership {
    if allele.is_none() {
        return CivicMembership::Profile;
    }
    if exact {
        return CivicMembership::Exact;
    }
    cx.record = Some(record.id.clone());
    if !context_bad {
        cx.required::<()>("molecular_profile.membership", None);
    }
    CivicMembership::Candidate
}
