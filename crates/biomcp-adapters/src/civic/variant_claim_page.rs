//! Review status validation and continuation for variant profile claims.
use super::{evidence_filter::admits_status, variant::failure, variant_claims, variant_raw as raw};
use crate::{Refusal, mapped::Problems};
use biodata::{Text, VariantRef};
use biomcp_fetch::RequestError;
use biomcp_types::{
    CivicClaimKind, CivicClaimPage, CivicEvidenceFilter, CivicStatement, Reason, VariantGet,
};

pub(super) fn claims(
    filter: &CivicEvidenceFilter,
    (evidence, assertions): (Vec<raw::Evidence>, Vec<raw::Assertion>),
    subject: Option<&VariantRef>,
    context_bad: bool,
    record: &Text,
    cx: &mut Problems,
    refusals: &mut Refusal,
) -> (Vec<CivicStatement>, u32) {
    let mut statements = Vec::new();
    for row in evidence {
        cx.record = Some(record.clone());
        if let Some(row) = checked(
            variant_claims::evidence(row, subject, context_bad, cx),
            filter,
            cx,
        ) {
            statements.push(row);
        } else {
            *refusals = Refusal::Refused;
        }
    }
    let evidence_returned = statements.len() as u32;
    for row in assertions {
        cx.record = Some(record.clone());
        if let Some(row) = checked(
            variant_claims::assertion(row, subject, context_bad, cx),
            filter,
            cx,
        ) {
            statements.push(row);
        } else {
            *refusals = Refusal::Refused;
        }
    }
    (statements, evidence_returned)
}
fn checked(
    mapped: Option<variant_claims::MappedClaim>,
    filter: &CivicEvidenceFilter,
    cx: &mut Problems,
) -> Option<CivicStatement> {
    let claim = mapped?.claim;
    if !admits_status(filter, claim.status.as_ref()) {
        return cx.required("status", None);
    }
    Some(claim)
}
pub(super) fn claim_pages(
    evidence: &raw::Connection<raw::Evidence>,
    assertions: &raw::Connection<raw::Assertion>,
    query: &VariantGet,
    profile: u64,
    exact: bool,
) -> Result<(CivicClaimPage, CivicClaimPage), RequestError> {
    Ok((
        claim_page(evidence, query, profile, CivicClaimKind::Evidence, exact)?,
        claim_page(
            assertions,
            query,
            profile,
            CivicClaimKind::Assertions,
            exact,
        )?,
    ))
}

fn claim_page<T>(
    raw: &raw::Connection<T>,
    query: &VariantGet,
    profile: u64,
    kind: CivicClaimKind,
    exact: bool,
) -> Result<CivicClaimPage, RequestError> {
    let next = if exact
        && query.civic_kind().is_none_or(|active| active == kind)
        && (raw.page_info.has_next_page || raw.nodes.is_empty() && raw.total_count > 0)
    {
        Some(
            query
                .with_civic_page(profile, kind, raw.page_info.end_cursor.clone())
                .map_err(|_| failure(Reason::BadReply))?,
        )
    } else {
        None
    };
    Ok(CivicClaimPage {
        returned: if exact { raw.nodes.len() as u32 } else { 0 },
        total: raw.total_count,
        next,
    })
}
