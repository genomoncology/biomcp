//! Monarch's one ranked list of genes or diseases for a set of HP terms.
use super::matches_raw::{Row, Rows, Settings};
use crate::raw::Field;
use biodata::{HpId, PhenotypeMatch, PhenotypeMatchMethod, PhenotypeMatchTerm};
use biomcp_fetch::{
    Arg, BadReply, Freshness, Input, Leg, PathSegment, Read, ReplyMetadata, RequestError,
};
use biomcp_types::{
    PHENOTYPE_MATCH_MAX, PhenotypeGroup, PhenotypeMetric, PhenotypeSearch, PhenotypeSearchMode,
};

/// Ranked rows, the queried terms as Monarch knew them, and retrieval metadata.
#[derive(Debug)]
pub struct Ranked {
    /// Rows in Monarch's order.
    pub items: Vec<PhenotypeMatch>,
    /// Queried terms in caller order with Monarch's labels.
    pub terms: Vec<PhenotypeMatchTerm>,
    /// Queried terms Monarch did not know; Monarch ranks without them.
    pub unknown: Vec<HpId>,
    /// Monarch returned no row at all, which it does when it knows none of the terms.
    pub empty: bool,
    /// Monarch's stated settings from the first row.
    pub method: Option<PhenotypeMatchMethod>,
    /// Rejected optional fields.
    pub problems: Vec<biomcp_types::Problem>,
    /// Rows refused for lacking an identity or score.
    pub refusals: crate::Refusal,
    /// Original retrieval metadata.
    pub metadata: ReplyMetadata,
}

/// Monarch's similarity search: a full search took 4.5 to 19.3 s when measured on
/// 2026-11-13, beyond the 15 s that suits other Monarch reads, so its command gets 30 s too.
pub static SPEC: biomcp_fetch::SourceSpec = biomcp_fetch::SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Monarch,
    base: super::super::SPEC.base,
    terms: super::super::SPEC.terms,
    quota: &crate::quotas::MONARCH,
    key: biomcp_fetch::KeyUse::None,
    deadline: std::time::Duration::from_secs(30),
    command_budget: Some(std::time::Duration::from_secs(30)),
};

/// Monarch's search mode spelling.
fn mode(mode: PhenotypeSearchMode) -> &'static str {
    match mode {
        PhenotypeSearchMode::Hybrid => "hybrid",
        PhenotypeSearchMode::Full => "full",
    }
}

/// Monarch's group spelling.
fn group(group: PhenotypeGroup) -> &'static str {
    match group {
        PhenotypeGroup::Genes => "Human Genes",
        PhenotypeGroup::Diseases => "Human Diseases",
    }
}

/// Monarch's metric spelling.
fn metric(metric: PhenotypeMetric) -> &'static str {
    match metric {
        PhenotypeMetric::AncestorInformationContent => "ancestor_information_content",
        PhenotypeMetric::JaccardSimilarity => "jaccard_similarity",
        PhenotypeMetric::PhenodigmScore => "phenodigm_score",
    }
}

/// Send the caller's HP IDs, in order, to Monarch's semantic similarity search.
pub fn search(leg: &Leg<'_>, q: &PhenotypeSearch) -> Result<Ranked, RequestError> {
    crate::disease_sources::components::monarch(leg)?;
    let terms = q.terms().ok_or(biomcp_fetch::InputError::Path)?;
    let termset = terms.iter().map(HpId::as_str).collect::<Vec<_>>().join(",");
    let endpoint = SPEC
        .get("/v3/api/semsim/search")
        .with_segments(&[
            PathSegment::new(&termset)?,
            PathSegment::new(group(q.group()))?,
        ])
        .fresh(Freshness::Days(1));
    let wanted = metric(q.metric());
    let wanted_mode = mode(q.search_mode());
    // A hybrid shortlist grows with the limit, so a small limit changes the order itself.
    // Hybrid always asks for Monarch's full 50 rows and keeps the caller's first rows.
    let asked = match q.search_mode() {
        PhenotypeSearchMode::Hybrid => PHENOTYPE_MATCH_MAX,
        PhenotypeSearchMode::Full => q.limit(),
    };
    let args = [
        ("limit", Arg::Num(asked.into())),
        ("metric", Arg::Text(wanted)),
        ("search_mode", Arg::Text(wanted_mode)),
    ];
    let received = leg.call(
        &endpoint,
        Input::Params(&args),
        Read::<Rows>::json()
            .check(&|rows| {
                let stated = |field: fn(&Settings) -> &Option<Field<Box<str>>>, value: &str| {
                    rows.0.iter().all(|row| {
                        row.search_settings
                            .as_ref()
                            .and_then(Field::as_ref)
                            .and_then(|settings| field(settings).as_ref())
                            .and_then(Field::as_ref)
                            .is_none_or(|stated| stated.as_ref() == value)
                    })
                };
                let metric_ok =
                    stated(|s| &s.metric, wanted) && stated(|s| &s.search_mode, wanted_mode);
                if rows.0.len() > asked as usize || !metric_ok {
                    Err(BadReply)
                } else {
                    Ok(())
                }
            })
            // An empty reply is not cached: it can also be a transient Monarch answer.
            .cache_if(&|rows| !rows.0.is_empty() && rows.0.iter().all(Row::admitted)),
    )?;
    Ok(map(
        received.value,
        &terms,
        q.limit() as usize,
        received.meta,
    ))
}

fn map(rows: Rows, terms: &[HpId], keep: usize, metadata: ReplyMetadata) -> Ranked {
    let (items, terms, unknown, empty, method, problems, refusals) =
        super::ranking::rank(rows, terms, keep);
    Ranked {
        items,
        terms,
        unknown,
        empty,
        method,
        problems,
        refusals,
        metadata,
    }
}
