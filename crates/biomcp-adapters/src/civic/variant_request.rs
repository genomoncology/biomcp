//! Build the native profile query and its evidence and assertion page sizes.
use super::{
    MEMBER_FEATURE,
    variant_filter::{assertions_filtered, evidence_filtered},
};
use biodata::Text;
use biomcp_types::{CivicClaimKind, VariantGet};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Query<'a> {
    query: String,
    variables: Variables<'a>,
}
#[derive(Serialize)]
struct Variables<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    allele: Option<&'a str>,
    after: Option<&'a Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ids: Option<[u64; 1]>,
    evidence_after: Option<&'a Text>,
    assertion_after: Option<&'a Text>,
}
pub(super) fn request<'a>(
    query: &'a VariantGet,
    allele: Option<&'a str>,
    profile: Option<u64>,
    after: Option<&'a Text>,
) -> Query<'a> {
    let (evidence, assertions) = claim_counts(query);
    let evidence = if evidence_filtered(query) {
        0
    } else {
        evidence
    };
    let assertions = if assertions_filtered(query) {
        0
    } else {
        assertions
    };
    let (ids_variable, ids_argument) = if profile.is_some() {
        (",$ids:[Int!]", "ids:$ids,")
    } else {
        ("", "")
    };
    let (allele_variable, allele_argument) = if allele.is_some() {
        ("$allele:String!,", "alleleRegistryId:$allele,")
    } else {
        ("", "")
    };
    Query {
        query: format!(
            "query({allele_variable}$after:String{ids_variable},$evidence_after:String,\
                    $assertion_after:String){{molecularProfiles({allele_argument}{ids_argument}first:1,after:$after){{totalCount \
                pageInfo{{hasNextPage endCursor}} nodes{{id name rawName link isComplex variants{{id name link \
                {MEMBER_FEATURE} ... on GeneVariant{{alleleRegistryId hgvsDescriptions}}}} \
                evidenceItems(first:{evidence},after:$evidence_after,includeRejected:false){{totalCount \
                pageInfo{{hasNextPage endCursor}} nodes{{id status evidenceType evidenceLevel evidenceDirection \
                significance disease{{name doid}} therapies{{name}} therapyInteractionType source{{citationId sourceType}}}}}} \
                assertions(first:{assertions},after:$assertion_after,includeRejected:false){{totalCount \
                pageInfo{{hasNextPage endCursor}} nodes{{id status assertionType assertionDirection significance \
                ampLevel disease{{name doid}} therapies{{name}} therapyInteractionType variantOrigin}}}}}}}}}}"
        ),
        variables: Variables {
            allele,
            after,
            ids: profile.map(|id| [id]),
            evidence_after: if !evidence_filtered(query)
                && query.civic_kind() == Some(CivicClaimKind::Evidence)
            {
                query.civic_cursor()
            } else {
                None
            },
            assertion_after: if !assertions_filtered(query)
                && query.civic_kind() == Some(CivicClaimKind::Assertions)
            {
                query.civic_cursor()
            } else {
                None
            },
        },
    }
}
/// Evidence and assertion rows per page; an omitted section limit keeps the compact overview.
pub(super) fn claim_counts(query: &VariantGet) -> (u32, u32) {
    let limit = query.section_limit();
    match query.civic_kind() {
        Some(CivicClaimKind::Evidence) => (limit, 0),
        Some(CivicClaimKind::Assertions) => (0, limit),
        None => query
            .requested_section_limit()
            .map_or((2, 1), |limit| (limit, limit)),
    }
}
