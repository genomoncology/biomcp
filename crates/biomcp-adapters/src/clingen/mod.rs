//! Published ClinGen validity, dosage and actionability bundles.
pub mod actionability;
mod band;
mod by_disease;
pub use by_disease::by_disease;
mod gene_dosage;
pub use gene_dosage::{Evidence, evidence};
mod convert;
pub use convert::{to_dosage, to_validity};
mod raw;
mod raw_region;
use crate::{Mapped, mapped::Problems, quotas};
use biodata::{GeneSymbol, HgncId};
use biomcp_fetch::{
    Bundle, Fetch, Find, Freshness, KeyKind, KeyUse, Leg, RequestError, RowFormat, SourceSpec,
};
use biomcp_types::{ClinGenValidity, Source, SyncResult};
use std::{marker::PhantomData, time::Duration};
/// ClinGen published summaries are generated anew for each request.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "CC0 1.0",
        url: "https://clinicalgenome.org/docs/terms-of-use/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::ClinGen,
    base: "https://search.clinicalgenome.org",
    key: KeyUse::None,
    quota: &quotas::CLINGEN,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const VALIDITY: Bundle<raw::Validity> = Bundle {
    spec: &SPEC,
    name: "clingen-validity",
    path: "/kb/gene-validity/download",
    format: RowFormat::Csv {
        banner_lines: raw::BANNER_LINES,
    },
    fresh: Freshness::Days(1),
    row: PhantomData,
};
const DOSAGE: Bundle<raw::Dosage> = Bundle {
    spec: &SPEC,
    name: "clingen-dosage",
    path: "/kb/gene-dosage/download",
    format: RowFormat::Csv {
        banner_lines: raw::BANNER_LINES,
    },
    fresh: Freshness::Days(1),
    row: PhantomData,
};
/// ClinGen publishes detailed gene and region curation lists on its file server.
pub static REGION_SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: SPEC.terms,
    source: Source::ClinGen,
    base: "https://ftp.clinicalgenome.org",
    key: KeyUse::None,
    quota: &quotas::CLINGEN,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const REGIONS: Bundle<raw::Region> = Bundle {
    spec: &REGION_SPEC,
    name: "clingen-regions",
    path: "/ClinGen_region_curation_list_GRCh38.tsv",
    format: RowFormat::CommentedTsv,
    fresh: Freshness::Days(1),
    row: PhantomData,
};
/// Synchronize the required files and sum their published metadata.
pub fn sync(fetch: &Fetch) -> Result<crate::Mapped<SyncResult>, RequestError> {
    let validity = fetch.sync(&VALIDITY)?;
    let dosage = fetch.sync(&DOSAGE)?;
    let regions = fetch.sync(&REGIONS)?;
    let evidence = fetch.sync(&gene_dosage::BUNDLE)?;
    let mut problems = crate::mapped::bundle_problems(Source::ClinGen, &validity);
    problems.extend(crate::mapped::bundle_problems(Source::ClinGen, &dosage));
    problems.extend(crate::mapped::bundle_problems(Source::ClinGen, &regions));
    problems.extend(crate::mapped::bundle_problems(Source::ClinGen, &evidence));
    let mut refusals = crate::bundle_mapping::bundle_refusals(&validity);
    refusals.include(crate::bundle_mapping::bundle_refusals(&dosage));
    refusals.include(crate::bundle_mapping::bundle_refusals(&regions));
    refusals.include(crate::bundle_mapping::bundle_refusals(&evidence));
    Ok(crate::Mapped {
        refusals,
        problems,
        value: SyncResult {
            data_date: None,
            native_rows: None,
            snapshot: None,
            etag: None,
            last_modified: None,
            duplicate_identities: None,
            rows: validity.rows + dosage.rows + regions.rows + evidence.rows,
            bytes: validity.bytes + dosage.bytes + regions.bytes + evidence.bytes,
            downloaded_bytes: validity.downloaded_bytes
                + dosage.downloaded_bytes
                + regions.downloaded_bytes
                + evidence.downloaded_bytes,
        },
    })
}
/// Read gene–disease validity without depending on the dosage summary.
pub fn validity(
    leg: &Leg<'_>,
    id: HgncId,
    symbol: &GeneSymbol,
) -> Result<Mapped<Box<[ClinGenValidity]>>, RequestError> {
    let mut problems = Problems {
        source: Source::ClinGen,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    let key = id.to_string();
    let rejected = raw::rejected_key(symbol);
    let mut refusals = crate::Refusal::None;
    let value = leg
        .rows(&VALIDITY, Find::AnyExact(KeyKind::Id, &[&key, &rejected]))?
        .into_iter()
        .filter_map(|row| match row.checked(&mut problems) {
            Some((_, row)) => Some(row),
            None => {
                refusals = crate::Refusal::Refused;
                None
            }
        })
        .collect();
    Ok(Mapped {
        refusals,
        value,
        problems: problems.list,
    })
}
/// Read dosage sensitivity without depending on the validity summary.
pub fn dosage(
    leg: &Leg<'_>,
    id: HgncId,
    symbol: &GeneSymbol,
) -> Result<Mapped<Option<biodata::ClinGenDosage>>, RequestError> {
    let key = id.to_string();
    let rejected = raw::rejected_key(symbol);
    let rows = leg.rows(&DOSAGE, Find::AnyExact(KeyKind::Id, &[&key, &rejected]))?;
    let mut problems = Problems {
        source: Source::ClinGen,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter_map(|row| match row.checked(&mut problems) {
            Some((_, row)) => Some(row),
            None => {
                refusals = crate::Refusal::Refused;
                None
            }
        })
        .collect();
    let value = match rows.len() {
        0 => None,
        1 => rows.pop(),
        _ => {
            refusals = crate::Refusal::Refused;
            problems.required::<biodata::ClinGenDosage>("HGNC ID", None)
        }
    };
    Ok(Mapped {
        refusals,
        value,
        problems: problems.list,
    })
}
/// The dosage file gene reads use: the smaller of the two on this host, and never a redirect.
pub(crate) const HEALTH_PATH: &str = DOSAGE.path;
/// Every source-owned stored file is required for complete local readiness.
pub(crate) fn bundle_state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    let files = leg.sibling(&REGION_SPEC);
    let regions = files.stored_bundle_state(&REGIONS)?;
    Ok(leg
        .stored_bundle_state(&VALIDITY)?
        .with(leg.stored_bundle_state(&DOSAGE)?)
        .with(regions)
        .with(files.stored_bundle_state(&gene_dosage::BUNDLE)?))
}

/// How a region search selects ClinGen region curations.
#[derive(Clone, Copy, Debug)]
pub enum RegionFind<'a> {
    /// ClinGen ISCA region identifier.
    Id(&'a str),
    /// Cytoband inside the published band span, or a prefix of either end.
    Band(&'a str),
    /// GRCh38 interval: chromosome without `chr`, inclusive start and end.
    Overlap(&'a str, u64, u64),
}
/// Read region dosage curations in published order, without duplicates.
pub fn regions(
    leg: &Leg<'_>,
    find: RegionFind<'_>,
) -> Result<Mapped<Vec<biomcp_types::ClinGenRegion>>, RequestError> {
    let chromosome;
    let query = match find {
        RegionFind::Band(band) => band::parse(band),
        _ => None,
    };
    let selector = match find {
        RegionFind::Id(id) => Find::Exact(KeyKind::Id, id),
        RegionFind::Band(_) => {
            let Some(query) = &query else {
                return Ok(Mapped {
                    refusals: crate::Refusal::None,
                    value: Vec::new(),
                    problems: Vec::new(),
                });
            };
            chromosome = format!("chr{}", query.chromosome);
            Find::Exact(KeyKind::Xref, &chromosome)
        }
        RegionFind::Overlap(name, _, _) => {
            chromosome = format!("chr{name}");
            Find::Exact(KeyKind::Xref, &chromosome)
        }
    };
    let mut problems = Problems {
        source: Source::ClinGen,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut seen = std::collections::BTreeSet::new();
    let mut value = Vec::new();
    for row in leg.rows(&REGIONS, selector)? {
        let Some(region) = row.checked(&mut problems) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let kept = match find {
            RegionFind::Id(_) => true,
            RegionFind::Band(_) => region.cytoband.as_ref().is_some_and(|cytoband| {
                query
                    .as_ref()
                    .is_some_and(|query| band::contains(cytoband.as_str(), query))
            }),
            RegionFind::Overlap(_, start, end) => region
                .location
                .as_ref()
                .and_then(|location| raw::bounds(location.as_str()))
                .is_some_and(|(_, first, last)| first <= end && start <= last),
        };
        if kept && seen.insert(region.id.as_str().to_owned()) {
            value.push(region);
        }
    }
    Ok(Mapped {
        refusals,
        value,
        problems: problems.list,
    })
}

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] =
    &[&VALIDITY, &DOSAGE, &REGIONS, &gene_dosage::BUNDLE];

/// Complete source policy and command declaration.
pub(crate) mod decl;
