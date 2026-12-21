//! Join FDA's currently listed reports with the shipped quarterly tables.
use super::table::{decode, page_rows, quarter_key};
use super::{
    SPEC, archive,
    decl::{INDEX, SOURCE},
};
use crate::{Mapped, Refusal, fda_html};
use biodata::PartialDate;
use biomcp_fetch::{Endpoint, Freshness, Leg, RequestError};
use biomcp_types::{DrugSafetySignal, Problem};
use serde::Deserialize;
use std::{collections::BTreeMap, time::Duration};

const INDEX_READ: Endpoint = SPEC.get(INDEX).bytes(1024 * 1024).fresh(Freshness::Days(1));
const PAGE_WAIT: Duration = Duration::from_secs(1);

#[derive(Deserialize)]
struct Seed {
    date: PartialDate,
    reports: Vec<SeedReport>,
}

#[derive(Deserialize)]
struct SeedReport {
    quarter: String,
    path: String,
    table: String,
}

/// Quarterly rows and how much of the list was available to search.
#[derive(Debug)]
pub struct Signals {
    /// Rows, newest quarter first, in FDA's order within a quarter.
    pub items: Vec<DrugSafetySignal>,
    /// Snapshot date when the shipped tables contributed to the search.
    pub seed_date: Option<PartialDate>,
    /// FDA-listed quarters whose tables could not be read.
    pub unread: Vec<String>,
    /// Archive report links whose quarter could not be read.
    pub unmapped_quarters: u32,
    /// Refused native archive members or tables.
    pub problems: Vec<Problem>,
    /// Whether a native member could not be read.
    pub refusals: Refusal,
    /// Only the named quarter contributes rows and coverage.
    pub quarter_only: bool,
    /// A past quarter missing from the available indexes.
    pub archive_unchecked: Option<String>,
    /// A named quarter outside the published inventory.
    pub unpublished: Option<String>,
    /// The active index failure when only the shipped list was available.
    pub index_error: Option<RequestError>,
    pub(super) read_error: Option<RequestError>,
}

impl Signals {
    fn include_table(&mut self, table: Mapped<Vec<DrugSafetySignal>>) {
        self.items.extend(table.value);
        self.problems.extend(table.problems);
        self.refusals.include(table.refusals);
    }
}

pub(super) type Quarter = (u16, u8);
pub(super) type Reports = BTreeMap<Quarter, Report>;

pub(super) struct Report {
    pub path: String,
    pub quarter: String,
    pub archived: bool,
}

/// Read the active index and use admitted archive tables from the transport cache.
pub fn read(leg: &Leg<'_>, query: Option<&str>) -> Result<Signals, RequestError> {
    gather(leg, query.and_then(quarter_key), false)
}

pub(super) fn gather(
    leg: &Leg<'_>,
    quarter: Option<Quarter>,
    syncing: bool,
) -> Result<Signals, RequestError> {
    if leg.disabled_source(SOURCE) {
        return Err(biomcp_fetch::SourceError::disabled(SOURCE).into());
    }
    let (seed_date, seed_by_quarter) = shipped_reports()?;
    let (mut inventory, index_error) = reports(leg, quarter, &seed_by_quarter, syncing)?;
    let reports = &mut inventory.value;
    let missing = quarter.filter(|key| !reports.contains_key(key));
    // Search uses a shipped or cached archive inventory. Only an absent current or future
    // quarter can be reported as unpublished on that evidence.
    let (unpublished, archive_unchecked) = match missing {
        Some(key) if in_future(leg, key) => (Some(archive::identifier(key)), None),
        Some(key) => (None, Some(archive::identifier(key))),
        None => (None, None),
    };
    if let Some(key) = quarter {
        reports.retain(|candidate, _| *candidate == key);
    }

    let mut signals = Signals {
        items: Vec::new(),
        seed_date: None,
        unread: archive_unchecked.iter().cloned().collect(),
        unmapped_quarters: inventory.problems.len() as u32,
        problems: inventory.problems,
        refusals: inventory.refusals,
        quarter_only: quarter.is_some(),
        unpublished,
        archive_unchecked,
        index_error,
        read_error: None,
    };
    let mut spaced = false;
    for (key, report) in inventory.value.into_iter().rev() {
        let fallback = seed_by_quarter.get(&key);
        let access = if syncing {
            if fallback.is_some() {
                Access::Cached
            } else {
                Access::Direct
            }
        } else if report.archived || spaced && quarter.is_none() {
            Access::Cached
        } else if quarter.is_some() {
            Access::Direct
        } else {
            Access::Opportunistic
        };
        let rows = report_rows(leg, &report, access);
        match (rows, fallback) {
            (Ok(table), _) => signals.include_table(table),
            (Err(_), Some(report)) => {
                spaced |= !syncing && !report.path.starts_with("https://");
                signals.seed_date = Some(seed_date);
                let table = decode(&report.table, &report.path, &report.quarter)
                    .map_err(|_| malformed())?;
                signals.include_table(table);
            }
            (Err(error), None) => {
                signals.read_error.get_or_insert(error);
                spaced |= !report.archived;
                signals.unread.push(archive::identifier(key));
            }
        }
    }
    if let Some(key) = quarter
        && signals.items.is_empty()
        && signals.unpublished.is_none()
        && signals.index_error.is_some()
        && signals.unread.is_empty()
    {
        signals.unread.push(archive::identifier(key));
    }
    Ok(signals)
}

fn shipped_reports() -> Result<(PartialDate, BTreeMap<Quarter, SeedReport>), RequestError> {
    let seed: Seed = serde_json::from_str(include_str!("seed.json")).map_err(|_| malformed())?;
    let reports = seed
        .reports
        .into_iter()
        .map(|report| Ok((quarter_key(&report.quarter).ok_or_else(malformed)?, report)))
        .collect::<Result<_, RequestError>>()?;
    Ok((seed.date, reports))
}

pub(super) fn archive_ready(leg: &Leg<'_>) -> Result<bool, RequestError> {
    let reports = archive::inventory(leg, true).or_else(|_| archive::shipped(leg))?;
    let (_, seed) = shipped_reports()?;
    Ok(reports.refusals == Refusal::None
        && reports.value.into_iter().all(|(key, report)| {
            seed.contains_key(&key)
                || report_rows(leg, &report, Access::Cached)
                    .is_ok_and(|table| table.refusals == Refusal::None)
        }))
}

fn reports(
    leg: &Leg<'_>,
    quarter: Option<Quarter>,
    seed: &BTreeMap<Quarter, SeedReport>,
    syncing: bool,
) -> Result<(Mapped<Reports>, Option<RequestError>), RequestError> {
    if let Some(key) = quarter
        && let Some(report) = seed.get(&key)
    {
        // The shipped address avoids spending the FDA quota on the index first.
        return Ok((
            Mapped {
                value: BTreeMap::from([(key, seeded_report(report))]),
                problems: Vec::new(),
                refusals: Refusal::None,
            },
            None,
        ));
    }
    let active = fda_html::read(leg, &INDEX_READ, SOURCE, false).and_then(index_reports);
    let (active, error) = match active {
        Ok(active) => (active, None),
        Err(error) if syncing => return Err(error),
        Err(error) => (Reports::new(), Some(error)),
    };
    // An index cache miss should not make a retained active table look failed.
    let mut reports = if syncing {
        archive::inventory(leg, false)?
    } else {
        leg.dependency(&SPEC, PAGE_WAIT, |child| archive::inventory(child, true))
            .or_else(|_| archive::shipped(leg))?
    };
    reports.value.extend(active);
    for (key, report) in seed {
        reports
            .value
            .entry(*key)
            .or_insert_with(|| seeded_report(report));
    }
    Ok((reports, error))
}

fn seeded_report(report: &SeedReport) -> Report {
    Report {
        path: report.path.clone(),
        quarter: report.quarter.clone(),
        archived: report.path.starts_with("https://") && !report.path.starts_with(SPEC.base),
    }
}

#[derive(Clone, Copy)]
enum Access {
    Cached,
    Direct,
    Opportunistic,
}

fn report_rows(
    leg: &Leg<'_>,
    report: &Report,
    access: Access,
) -> Result<Mapped<Vec<DrugSafetySignal>>, RequestError> {
    if report.archived && !report.path.starts_with('/') && !report.path.starts_with(SPEC.base) {
        return archive::table(leg, report, matches!(access, Access::Cached));
    }
    if matches!(access, Access::Direct) {
        page_rows(leg, &report.path, &report.quarter, false)
    } else {
        leg.dependency(&SPEC, PAGE_WAIT, |child| {
            page_rows(
                child,
                &report.path,
                &report.quarter,
                matches!(access, Access::Cached),
            )
        })
    }
}

fn in_future(leg: &Leg<'_>, (year, quarter): Quarter) -> bool {
    let (now_year, month) = leg.utc_month();
    (i64::from(year), i64::from(quarter)) >= (now_year, (month - 1) / 3 + 1)
}

fn index_reports(body: String) -> Result<Reports, RequestError> {
    let reports: Reports = fda_html::links(&body)
        .filter_map(|(path, quarter)| {
            Some((
                quarter_key(&quarter)?,
                Report {
                    path: path.into(),
                    quarter,
                    archived: false,
                },
            ))
        })
        .collect();
    if reports.is_empty() {
        Err(malformed())
    } else {
        Ok(reports)
    }
}

pub(super) fn malformed() -> RequestError {
    biomcp_fetch::bad_reply(SOURCE, None)
}
