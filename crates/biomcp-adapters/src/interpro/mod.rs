//! Integrated InterPro entries only; member-database material retains upstream rights.
use biomcp_fetch::{Input, Read};
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::{Reason, Source, Use};
use std::time::Duration;
/// One publisher declaration owns admission, terms and keyless request policy.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::InterPro,
    base: "https://www.ebi.ac.uk/interpro/api",
    terms: Terms {
        name: "CC0",
        url: "https://interpro-documentation.readthedocs.io/en/latest/license.html",
        usage: Use::Open,
    },
    key: KeyUse::None,
    quota: &crate::quotas::INTERPRO,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
/// InterPro for a question about domains alone. InterPro holds a request until it has a free search
/// slot, then answers or refuses: on 2026-12-28 answers took up to 32 s and refusals up to 37 s. The
/// limit outlasts both, and the command keeps 5 s to count the signatures and store the answer.
pub static DOMAINS: SourceSpec = SourceSpec {
    destinations: SPEC.destinations,
    user_agent: SPEC.user_agent,
    source: Source::InterPro,
    base: SPEC.base,
    terms: SPEC.terms,
    key: SPEC.key,
    quota: SPEC.quota,
    deadline: Duration::from_secs(45),
    command_budget: Some(Duration::from_secs(50)),
};
/// BioMCP asks InterPro one question at a time. A second one waits this long for its turn, so it
/// never holds a server's place for the first one's whole wait.
const TURN_WITHIN: Duration = Duration::from_secs(5);
/// A well InterPro answers in 1 to 3 s, so past this wait a stored older reply is served.
const SAVED_AFTER: Duration = Duration::from_secs(3);
/// What InterPro sends when it is too busy, besides 429 and 503. On 2026-12-28 a protein with domains got a
/// 404 with the database error `{"Error":1040}`, then a 408 "Query timed out". A protein InterPro
/// has nothing for gets a 204, so a 404 is never an absence here.
const REFUSALS: &[u16] = &[404, 408];
/// The longest wait for the optional count of unintegrated signatures.
pub const COUNT_WAIT: Duration = Duration::from_secs(3);
mod map;
mod raw;
use biodata::{ProteinDomainMatch, Text, UniProtIsoform};
use biomcp_fetch::{Arg, Freshness, Leg, RequestError};
use serde::{Deserialize, Serialize};
/// One checked native page with its complete native count and opaque continuation.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "StoredPage")]
pub struct Page {
    /// Actual refused native records, independent of optional fields.
    #[serde(with = "crate::mapped::refusal_serde")]
    pub refusals: crate::Refusal,

    /// Whole native match rows.
    pub items: Vec<ProteinDomainMatch>,
    /// Source count before local type selection.
    pub total: u64,
    /// Source cursor, checked against the accession and request selectors.
    pub cursor: Option<Text>,
    /// Rejected optional fields for retained rows.
    pub problems: Vec<biomcp_types::Problem>,
}
// Older serialized adapter pages omit the private refusal bit.
#[derive(Deserialize)]
struct StoredPage {
    refusals: Option<bool>,
    items: Vec<ProteinDomainMatch>,
    total: u64,
    cursor: Option<Text>,
    problems: Vec<biomcp_types::Problem>,
}
impl From<StoredPage> for Page {
    fn from(page: StoredPage) -> Self {
        Self {
            refusals: if page.refusals == Some(true) {
                crate::Refusal::Refused
            } else {
                crate::Refusal::None
            },
            items: page.items,
            total: page.total,
            cursor: page.cursor,
            problems: page.problems,
        }
    }
}
/// Fetch a native accession page; type selection remains over the retained complete collection.
pub fn page(
    leg: &Leg<'_>,
    id: &UniProtIsoform,
    cursor: Option<&Text>,
    size: u32,
) -> Result<Page, RequestError> {
    if ![5, 25].contains(&size) {
        return Err(biomcp_fetch::bad_reply(Source::InterPro, Some(200)));
    }
    let path = format!("/entry/interpro/protein/uniprot/{id}/");
    let mut endpoint = leg
        .spec()
        .get("")
        .with_path(path.clone())?
        .once()
        .refusals(REFUSALS)
        .turn_within(TURN_WITHIN)
        .saved_after(SAVED_AFTER)
        .identity_encoding()
        .fresh(Freshness::Days(1));
    if cursor.is_none() {
        endpoint = endpoint.no_content(r#"{"count":0,"next":null,"results":[]}"#);
    }
    let mut args = vec![("page_size", Arg::Num(size.into()))];
    if let Some(cursor) = cursor {
        args.push(("cursor", Arg::Text(cursor.as_str())));
        args.push(("page", Arg::Num(1)));
    }
    let raw = leg
        .call(
            &endpoint,
            Input::Params(&args),
            Read::<raw::Page>::json().cache_if(&|p| p.admitted(id)),
        )?
        .value;
    if !raw.matches(id) {
        return Err(biomcp_fetch::bad_reply(Source::InterPro, Some(200)));
    }
    if raw.outside_scope() {
        return Err(biomcp_fetch::SourceError {
            source: Source::InterPro,
            reason: Reason::OutOfScope,
            status: Some(200),
            tls_cause: None,
            retry_after: None,
        }
        .into());
    }
    let cursor = raw
        .next
        .map(|next| next_cursor(&next, &path, size))
        .transpose()?;
    if raw.results.is_empty() && cursor.is_some() {
        return Err(biomcp_fetch::bad_reply(Source::InterPro, Some(200)));
    }
    let mapped = map::rows(raw.results, id)?;
    Ok(Page {
        refusals: mapped.refusals,
        items: mapped.value,
        problems: mapped.problems,
        total: raw.count,
        cursor,
    })
}

fn next_cursor(next: &str, path: &str, size: u32) -> Result<Text, RequestError> {
    let size = ("page_size", Arg::Num(size.into()));
    let bad = || biomcp_fetch::bad_reply(Source::InterPro, Some(200));
    let cursor = SPEC
        .next_cursor(next, path, std::slice::from_ref(&size), "cursor")
        .or_else(|_| SPEC.next_cursor(next, path, &[("page", Arg::Num(1)), size], "cursor"))
        .map_err(|_| bad())?;
    Text::new(&cursor).map_err(|_| bad())
}

/// Read only the count of unintegrated member signatures for the accession.
pub fn unintegrated_count(leg: &Leg<'_>, id: &UniProtIsoform) -> Result<u64, RequestError> {
    let endpoint = leg
        .spec()
        .get("")
        .with_path(format!("/entry/unintegrated/protein/uniprot/{id}/"))?
        .once()
        .refusals(REFUSALS)
        .no_content(r#"{"count":0}"#)
        .identity_encoding()
        .fresh(Freshness::Days(1));
    let count_only = |body: &[u8]| {
        if body.is_empty() {
            return Ok(Vec::new());
        }
        // Discard member-database rows before they reach recordings or cache.
        let count: raw::Count =
            serde_json::from_slice(body).map_err(|_| biomcp_decode::BadReply)?;
        serde_json::to_vec(&count).map_err(|_| biomcp_decode::BadReply)
    };
    leg.call(
        &endpoint,
        Input::Params(&[("page_size", Arg::Num(1))]),
        Read::<raw::Count>::json().filter_body(&count_only),
    )
    .map(|reply| reply.value.count)
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
