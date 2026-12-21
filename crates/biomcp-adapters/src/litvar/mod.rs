//! Exact LitVar2 candidate selection and source-ordered publication identifiers.
use biodata::{LitVarId, Text};
use biomcp_decode::BadReply;
use biomcp_types::LitVarCandidate;
mod raw;
use raw::Candidates;
fetch! {
use crate::quotas;
use biodata::Pmid;
use biomcp_fetch::{Input, Read};
use biomcp_fetch::{
    Arg, Endpoint, Freshness, InputError, KeyUse, Leg, PathSegment, RequestError, SourceSpec,
};
use biomcp_types::Source;
use raw::Publications;
use std::time::Duration;
/// Public NCBI LitVar2 policy, independent of E-utilities credentials.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NCBI public-domain metadata policy",
        url: "https://www.ncbi.nlm.nih.gov/home/about/policies/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::LitVar,
    base: "https://www.ncbi.nlm.nih.gov/research/litvar2-api",
    key: KeyUse::None,
    quota: &quotas::LITVAR,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
pub(crate) const AUTOCOMPLETE: Endpoint =
    SPEC.get("/variant/autocomplete/").fresh(Freshness::Days(1));
/// Maximum number of publication IDs kept in the source's order.
pub const PUBLICATION_LIMIT: usize = 9_999;
const PUBLICATIONS: Endpoint = SPEC.get("/variant/get").fresh(Freshness::Days(1));
/// Exact source identity retained between autocomplete and publications.
#[derive(Debug)]
pub struct Variant {
    id: LitVarId,
    term: Text,
}
impl Variant {
    /// Source rsID, variant name, or explicitly selected LitVar ID.
    pub fn term(&self) -> &Text {
        &self.term
    }
}
/// Result of exact autocomplete selection, before any publication search.
#[derive(Debug)]
pub enum Selection {
    /// Exactly one source variant matched.
    Exact(Variant),
    /// No publications call may be made.
    Candidates(Vec<Candidate>),
}
/// One selected variant's whole source count and bounded native sequence.
#[derive(Debug)]
pub struct Search {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Selected source rsID or variant name.
    pub term: Text,
    /// Whole source publication count.
    pub count: Option<u64>,
    /// Native publication sequence capped at the pool limit.
    pub ids: Vec<Pmid>,
    /// Rejected native fields and publication identities.
    pub problems: Vec<biomcp_types::Problem>,
}
/// Select a supplied LitVar ID or match autocomplete by exact gene/change or rsID.
pub fn select(
    leg: &Leg<'_>,
    gene: Option<&str>,
    variant: &str,
) -> Result<crate::Mapped<Selection>, RequestError> {
    if is_native_id(variant) {
        let id = checked_id(variant)?;
        return Ok(crate::Mapped {
            refusals: crate::Refusal::None,
            value: Selection::Exact(Variant {
                term: Text::new(id.as_str()).map_err(|_| InputError::Path)?,
                id,
            }),
            problems: Vec::new(),
        });
    }
    let rsid = is_rsid(variant);
    let change = variant
        .get(..2)
        .filter(|s| s.eq_ignore_ascii_case("p."))
        .map_or(variant, |_| variant.get(2..).unwrap_or(variant));
    let term = if rsid {
        variant.to_owned()
    } else {
        format!("{} {change}", gene.unwrap_or_default())
    };
    let candidates = leg
        .call(
            &AUTOCOMPLETE,
            Input::Params(&[("query", Arg::Text(&term))]),
            Read::<Candidates>::json().cache_if(&Candidates::eligible),
        )
        .map(|received| received.value)?
        .mapped();
    let protein = format!("p.{change}");
    let mut matching = candidates.value.iter().filter_map(|candidate| {
        let row = &candidate.details;
        let matches = if rsid {
            row.rsid
                .as_ref()
                .is_some_and(|rsid| rsid.as_str().eq_ignore_ascii_case(variant))
        } else {
            gene.is_some_and(|gene| {
                row.gene
                    .iter()
                    .any(|g| g.as_str().eq_ignore_ascii_case(gene))
            }) && row.name.as_ref().is_some_and(|name| {
                name.as_str().eq_ignore_ascii_case(variant)
                    || name.as_str().eq_ignore_ascii_case(&protein)
            })
        };
        if !matches {
            return None;
        }
        row.rsid
            .as_ref()
            .or(row.name.as_ref())
            .map(|term| (candidate, term))
    });
    let Some((selected, term)) = matching.next().filter(|_| matching.next().is_none()) else {
        return Ok(crate::Mapped {
            refusals: candidates.refusals,
            value: Selection::Candidates(
                candidates.value.into_iter().take(CANDIDATE_LIMIT).collect(),
            ),
            problems: candidates.problems,
        });
    };
    Ok(crate::Mapped {
        refusals: candidates.refusals,
        value: Selection::Exact(Variant {
            id: selected.id.clone(),
            term: term.clone(),
        }),
        problems: candidates.problems,
    })
}
/// Fetch publications only after exact source identity selection.
pub fn publications(leg: &Leg<'_>, selected: Variant) -> Result<Search, RequestError> {
    let segments = [selected.id.as_str(), "publications"]
        .into_iter()
        .map(PathSegment::new)
        .collect::<Result<Vec<_>, _>>()?;
    let reply = leg
        .call(
            &PUBLICATIONS.clone().with_segments(&segments),
            Input::Params(&[]),
            Read::<Publications>::json().cache_if(&Publications::eligible),
        )?
        .value;
    let mut problems = crate::mapped::Problems {
        source: Source::LitVar,
        record: crate::mapped::record(&selected.id),
        list: Vec::new(),
    };
    let count = problems
        .field("pmids_count", reply.pmids_count)
        .and_then(|count| {
            if count < reply.pmids.len() as u64 {
                problems.required("pmids_count", None)
            } else {
                Some(count)
            }
        });
    let mut refusals = crate::Refusal::None;
    let ids = reply
        .pmids
        .into_iter()
        .take(PUBLICATION_LIMIT)
        .filter_map(|raw| {
            let id = problems.record("pmids", raw, &mut refusals)?;
            match problems.optional("pmids", Some(Pmid::new(id))) {
                Some(id) => Some(id),
                None => {
                    refusals = crate::Refusal::Refused;
                    None
                }
            }
        })
        .collect();
    Ok(Search {
        refusals,
        term: selected.term,
        count,
        ids,
        problems: problems.list,
    })
}
fn checked_id(value: &str) -> Result<LitVarId, InputError> {
    if !is_native_id(value) {
        return Err(InputError::Path);
    }
    PathSegment::new(value)?;
    Text::new(value).map_err(|_| InputError::Path)?;
    value.parse().map_err(|_| InputError::Path)
}
}
/// Maximum number of disambiguation candidates shown.
pub const CANDIDATE_LIMIT: usize = 5;
/// One autocomplete row with the source identity needed to select it.
#[derive(Debug)]
pub struct Candidate {
    /// Exact LitVar record ID.
    pub id: LitVarId,
    /// Candidate labels and publication count reported by the source.
    pub details: LitVarCandidate,
}

/// Turn a saved LitVar2 autocomplete reply into its BioData variant candidates, in provider
/// order, with no network; a row without a readable LitVar ID is left out, as BioMCP's search does.
pub fn to_candidates(reply: &[u8]) -> Result<Vec<LitVarCandidate>, crate::ConvertError> {
    let candidates: Candidates = crate::convert::json(reply)?;
    candidates.checked()?;
    Ok(candidates
        .mapped()
        .value
        .into_iter()
        .map(|candidate| candidate.details)
        .collect())
}
/// Recognize an explicit LitVar record selector.
pub fn is_native_id(value: &str) -> bool {
    value
        .strip_prefix("litvar@")
        .is_some_and(|suffix| !suffix.is_empty() && suffix.trim_end() == suffix)
}

/// A LitVar record ID, `litvar@` and a non-empty suffix; a fetch also requires one path segment.
fn candidate_id(value: &str) -> Result<LitVarId, BadReply> {
    #[cfg(feature = "fetch")]
    return checked_id(value).map_err(|_| BadReply);
    #[cfg(not(feature = "fetch"))]
    if is_native_id(value) {
        Text::new(value).map_err(|_| BadReply)?;
        value.parse().map_err(|_| BadReply)
    } else {
        Err(BadReply)
    }
}

/// Recognize the exact rsID spelling accepted by variant lookup.
pub fn is_rsid(value: &str) -> bool {
    value
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("rs"))
        && value.get(2..).is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fetch! {
/// Complete source policy and command declaration.
pub(crate) mod decl;
}
