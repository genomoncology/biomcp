//! Read the archive inventory and FDA's linked public snapshots.
use super::decl::{ARCHIVE_IT, SOURCE, WAYBACK};
use super::{
    SPEC,
    read::{Quarter, Report, Reports},
    table::{decode, quarter_key},
};
use crate::{Mapped, Refusal, mapped::Problems};
use biomcp_fetch::{Endpoint, Freshness, Input, Leg, Read, RequestError, SourceSpec};
use serde::Deserialize;

const ARCHIVE_INDEX: Endpoint = SPEC
    .get("/drugs/fda-adverse-event-monitoring-system-aems/archived-quarterly-reports-new-safety-information-or-potential-signals-serious-risks-identified-fda")
    .bytes(1024 * 1024)
    .fresh(Freshness::Days(1));
#[derive(Deserialize)]
struct Inventory {
    /// The capture was not timestamped; the file's first commit bounds it.
    collected_by: biodata::PartialDate,
    reports: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    quarter: String,
    path: String,
}

pub(super) fn inventory(leg: &Leg<'_>, cache_only: bool) -> Result<Mapped<Reports>, RequestError> {
    let body = crate::fda_html::read(leg, &ARCHIVE_INDEX, SOURCE, cache_only)?;
    collect(crate::fda_html::anchors(&body).map(|(path, quarter)| (path.into(), quarter)))
}

/// Read the shipped inventory and disclose the latest day it can have been collected.
pub(super) fn shipped(leg: &Leg<'_>) -> Result<Mapped<Reports>, RequestError> {
    let inventory: Inventory =
        serde_json::from_str(include_str!("archive.json")).map_err(|_| super::read::malformed())?;
    let reports = collect(
        inventory
            .reports
            .into_iter()
            .map(|entry| (entry.path, entry.quarter)),
    )?;
    leg.retain_copy(biomcp_types::CopyReceipt::bundled_by(
        inventory.collected_by,
    ));
    Ok(reports)
}

fn collect(
    links: impl IntoIterator<Item = (String, String)>,
) -> Result<Mapped<Reports>, RequestError> {
    let mut problems = Problems {
        source: SOURCE,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = Refusal::None;
    let reports: Reports = links
        .into_iter()
        .filter_map(|(path, quarter)| {
            let key = quarter_key(&quarter).or_else(|| {
                archive_spec(&path)?;
                problems.record = crate::mapped::record(&path);
                problems.member("archive.quarter", Err(()), &mut refusals)
            })?;
            Some((
                key,
                Report {
                    path,
                    quarter,
                    archived: true,
                },
            ))
        })
        .collect();
    if reports.is_empty() && refusals == Refusal::None {
        Err(super::read::malformed())
    } else {
        Ok(Mapped {
            value: reports,
            problems: problems.list,
            refusals,
        })
    }
}

pub(super) fn table(
    parent: &Leg<'_>,
    report: &Report,
    cache_only: bool,
) -> Result<Mapped<Vec<biomcp_types::DrugSafetySignal>>, RequestError> {
    let spec = archive_spec(&report.path).ok_or_else(super::read::malformed)?;
    let leg = parent.sibling(spec);
    let endpoint = spec
        .download(&report.path)?
        .bytes(2 * 1024 * 1024)
        .fresh(Freshness::Days(365));
    let parse = |bytes: &biomcp_fetch::Bytes| {
        let body = std::str::from_utf8(&bytes.0).map_err(|_| super::read::malformed())?;
        decode(body, &report.path, &report.quarter).map_err(|_| super::read::malformed())
    };
    let validate = |bytes: &biomcp_fetch::Bytes| parse(bytes).is_ok();
    let read = Read::bytes()
        .document_media(biomcp_fetch::DocumentMedia::Html)
        .cache_if(&validate);
    let read = if cache_only { read.cache_only() } else { read };
    parse(&leg.call(&endpoint, Input::Params(&[]), read)?.value)
}

fn archive_spec(url: &str) -> Option<&'static SourceSpec> {
    [&WAYBACK, &ARCHIVE_IT].into_iter().find(|spec| {
        url.strip_prefix(spec.base).is_some_and(|suffix| {
            suffix.starts_with('/')
                && ([
                    "/https://www.fda.gov/",
                    "/https:/www.fda.gov/",
                    "/http://www.fda.gov/",
                ]
                .iter()
                .any(|prefix| suffix.contains(prefix)))
        })
    })
}

pub(super) fn identifier((year, quarter): Quarter) -> String {
    format!("Q{quarter} {year:04}")
}
