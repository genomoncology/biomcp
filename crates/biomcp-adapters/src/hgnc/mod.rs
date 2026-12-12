//! HGNC published approved and withdrawn human gene identities.
mod fields;
mod map;
mod omim;
mod raw;
mod withdrawn;
use crate::{Mapped, quotas};
use biodata::{Gene, GeneMatch, HgncId, MatchKind, Text};
pub use omim::{OMIM_SPEC, omim_genes};
pub use withdrawn::to_withdrawn;

/// Gene search reads the approved complete set. Exact gets also read the withdrawn file.
pub const SEARCH_SCOPE: &str = "HGNC gene search covers approved human gene records.";

use biomcp_fetch::{
    Bundle, BundleInfo, Fetch, Find, Freshness, KeyKind, KeyUse, Leg, RequestError, RowFormat,
    SourceSpec,
};
use biomcp_types::Source;
use biomcp_types::{GeneHeader, GeneInput};
use std::{marker::PhantomData, time::Duration};

/// HGNC source declaration for published TSV bundles.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "CC0 1.0",
        url: "https://www.genenames.org/about/license/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Hgnc,
    base: "https://storage.googleapis.com/public-download-files/hgnc/tsv/tsv",
    key: KeyUse::None,
    quota: &quotas::HGNC,
    deadline: Duration::from_secs(120),
    command_budget: None,
};
const COMPLETE: Bundle<raw::Gene> = Bundle {
    spec: &SPEC,
    name: "hgnc",
    path: "/hgnc_complete_set.txt",
    format: RowFormat::Tsv,
    fresh: Freshness::Days(7),
    row: PhantomData,
};
const WITHDRAWN: Bundle<withdrawn::Withdrawn> = Bundle {
    spec: &SPEC,
    name: "hgnc-withdrawn",
    path: "/withdrawn.txt",
    format: RowFormat::Tsv,
    fresh: Freshness::Days(7),
    row: PhantomData,
};
/// Check publisher metadata through the routed transport without synchronizing rows.
pub(crate) fn probe(leg: &Leg<'_>) -> Result<(), RequestError> {
    leg.probe(&SPEC.head(COMPLETE.path), biomcp_fetch::Input::Params(&[]))
}
/// A published HGNC file, without exposing its wire rows.
#[derive(Debug, Clone, Copy)]
pub enum HgncBundle {
    /// Approved complete set.
    Complete,
    /// Withdrawn and merged identities.
    Withdrawn,
}
/// Synchronize one selected HGNC file through the checked transport.
pub fn sync(fetch: &Fetch, selector: HgncBundle) -> Result<BundleInfo, RequestError> {
    match selector {
        HgncBundle::Complete => fetch.sync(&COMPLETE),
        HgncBundle::Withdrawn => fetch.sync(&WITHDRAWN),
    }
}
/// Synchronize both identity files and retain rejected row disclosures.
pub fn sync_all(fetch: &Fetch) -> Result<Mapped<biomcp_types::SyncResult>, RequestError> {
    let complete = sync(fetch, HgncBundle::Complete)?;
    let withdrawn = sync(fetch, HgncBundle::Withdrawn)?;
    let mut problems = crate::mapped::bundle_problems(Source::Hgnc, &complete);
    problems.extend(crate::mapped::bundle_problems(Source::Hgnc, &withdrawn));
    let mut refusals = crate::bundle_mapping::bundle_refusals(&complete);
    refusals.include(crate::bundle_mapping::bundle_refusals(&withdrawn));
    Ok(Mapped {
        refusals,
        problems,
        value: biomcp_types::SyncResult {
            data_date: None,
            native_rows: None,
            snapshot: None,
            etag: None,
            last_modified: None,
            duplicate_identities: None,
            rows: complete.rows + withdrawn.rows,
            bytes: complete.bytes + withdrawn.bytes,
            downloaded_bytes: complete.downloaded_bytes + withdrawn.downloaded_bytes,
        },
    })
}
/// Map approved genes from one literal indexed lookup, retaining rejected fields.
pub fn lookup(leg: &Leg<'_>, find: Find<'_>) -> Result<Mapped<Vec<Gene>>, RequestError> {
    Ok(map::genes(leg.rows(&COMPLETE, find)?))
}
/// Look up the published miRBase precursor accession for an approved HGNC identity.
pub fn mirbase(leg: &Leg<'_>, id: HgncId) -> Result<Option<String>, RequestError> {
    let rows = leg.rows(&COMPLETE, Find::Exact(KeyKind::Id, &id.to_string()))?;
    Ok(rows.into_iter().find_map(|row| {
        row.mirbase.filter(|value| {
            value.strip_prefix("MI").is_some_and(|digits| {
                digits.len() == 7 && digits.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
    }))
}
pub use biomcp_types::WithdrawnGene as Withdrawn;
/// Find withdrawn records by explicit HGNC identity or source symbol.
pub fn withdrawn(leg: &Leg<'_>, input: &GeneInput) -> Result<Mapped<Vec<Withdrawn>>, RequestError> {
    let text = input.to_string();
    let kind = match input {
        GeneInput::HgncId(_) => KeyKind::Id,
        GeneInput::Text(_) => KeyKind::Symbol,
        _ => {
            return Ok(Mapped {
                refusals: crate::Refusal::None,
                value: Vec::new(),
                problems: Vec::new(),
            });
        }
    };
    Ok(withdrawn::map(
        leg.rows(&WITHDRAWN, Find::Exact(kind, &text))?,
    ))
}
/// Headers for checked single-band locations matching the literal prefix.
pub fn in_band(leg: &Leg<'_>, prefix: &str) -> Result<Mapped<Vec<GeneHeader>>, RequestError> {
    let rows = lookup(leg, Find::Prefix(KeyKind::Band, prefix))?;
    let value = rows
        .value
        .into_iter()
        .map(|gene| GeneHeader {
            r#match: gene
                .location
                .as_ref()
                .and_then(|band| Text::new(band.as_str()).ok())
                .map(|text| GeneMatch {
                    kind: MatchKind::Band,
                    text,
                }),
            gene: gene.into(),
        })
        .collect();
    Ok(Mapped {
        refusals: rows.refusals,
        value,
        problems: rows.problems,
    })
}

/// Both source-owned identity files are required for complete local readiness.
pub(crate) fn bundle_state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    Ok(leg
        .stored_bundle_state(&COMPLETE)?
        .with(leg.stored_bundle_state(&WITHDRAWN)?))
}

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = &[&COMPLETE, &WITHDRAWN];

/// Complete source policy and command declaration.
pub(crate) mod decl;
