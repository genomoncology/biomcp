//! FDA's index joined with the shipped seed; pages the seed lacks are read one at a time, only
//! while FDA's 30-second spacing allows, and a row not yet read is kept, marked, never dropped.
use super::page::{Listed, Page, drugs_page, index, page};
use super::read_map::{self, row, with_page};
use super::seed::{SearchRow, Seed, page_text, seed};
use super::{INDEX_PATH, SITE, SPEC};
use crate::{Mapped, Refusal};
use biodata::{DrugSafetyCommunicationText, PartialDate, Text};
use biomcp_fetch::{
    DocumentMedia, Endpoint, Freshness, Input, Leg, PathSegment, Read, RequestError,
};
use biomcp_types::{CopyReceipt, DrugSafetyCommunication, Problem, Source};
use std::time::Duration;

const INDEX: Endpoint = SPEC
    .get(INDEX_PATH)
    .bytes(4 * 1024 * 1024)
    .fresh(Freshness::Days(1));
/// A communication's page changes rarely; a read page is kept a month.
const PAGE: Endpoint = SPEC
    .get("")
    .bytes(4 * 1024 * 1024)
    .fresh(Freshness::Days(30));
/// How long a search waits for FDA's spacing before leaving a page for a later call.
const PAGE_WAIT: Duration = Duration::from_secs(1);

/// Every communication BioMCP can list now, newest first.
#[derive(Debug)]
pub struct Communications {
    /// Rows from FDA's index, with seed rows FDA's index no longer lists.
    pub items: Vec<SearchRow>,
    /// The oldest full date on FDA's index.
    pub list_starts: Option<PartialDate>,
    /// Invalid dates on the index or page, and index dates a page contradicts.
    pub problems: Vec<Problem>,
    /// Whether the current index contained an unreadable row.
    pub refusals: Refusal,
    /// Why FDA's index could not be read; the rows are then the seed's alone.
    pub index_error: Option<RequestError>,
    /// The day the shipped list was read from FDA.
    pub seed_date: PartialDate,
    /// What the list holds, where it starts and FDA's terms.
    pub hint: Option<Text>,
}

/// Where a communication's text comes from, and FDA's terms.
pub fn text_hint() -> Option<Text> {
    crate::mapped::record(format!(
        "FDA's text as FDA wrote it, read from its page. {TERMS}."
    ))
}

const TERMS: &str = "FDA's website content is public domain unless otherwise noted: \
                     https://www.fda.gov/about-fda/about-website/website-policies";

fn list_hint(list_starts: Option<PartialDate>) -> Option<Text> {
    let starts = list_starts.map_or_else(|| "its first row".to_owned(), |d| d.to_string());
    crate::mapped::record(format!(
        "FDA's index lists communications from {starts}; for earlier ones FDA links an archived copy, which BioMCP does not read. \
         A row can match its title, a drug name linked to Drugs@FDA or the page text. {TERMS}."
    ))
}

fn shipped() -> Result<Seed, RequestError> {
    seed().map_err(|_| malformed())
}

/// FDA's index joined with the seed. Only a missing index with no seed is an error.
pub fn communications(leg: &Leg<'_>) -> Result<Communications, RequestError> {
    if leg.disabled_source(Source::FdaDsc) {
        return Err(biomcp_fetch::SourceError::disabled(Source::FdaDsc).into());
    }
    let Seed {
        date: seed_date,
        items: seeded,
    } = shipped()?;
    let Mapped {
        value: listed,
        mut problems,
        refusals,
    } = match read_index(leg) {
        Ok(listed) => listed,
        Err(error) => {
            let mut items = seeded;
            newest_first(&mut items);
            return Ok(Communications {
                items,
                list_starts: None,
                problems: Vec::new(),
                refusals: Refusal::None,
                index_error: Some(error),
                seed_date,
                hint: list_hint(None),
            });
        }
    };
    let mut spaced = false;
    let mut items: Vec<_> = listed
        .iter()
        .map(|listed| {
            let known = seeded.iter().find(|row| row.header.id == listed.id);
            let (header, text) = match known.filter(|row| row.text.is_some()) {
                Some(row) => (Some(row.header.clone()), row.text.clone()),
                None => match leg.dependency(&SPEC, PAGE_WAIT, |page_leg| {
                    read_text(page_leg, &listed.path, spaced)
                }) {
                    Ok((page, text)) => (Some(with_page(listed, page, &mut problems)), Some(text)),
                    // After a deferred read, continue checking the cache.
                    Err(_) => {
                        spaced = true;
                        (known.map(|row| row.header.clone()), None)
                    }
                },
            };
            SearchRow {
                header: row(listed, header, &mut problems),
                text,
            }
        })
        .collect();
    let list_starts = items
        .iter()
        .filter_map(|row| row.header.date.as_ref()?.date())
        .min_by_key(|d| key(*d));
    items.extend(
        seeded
            .iter()
            .filter(|row| !listed.iter().any(|l| l.id == row.header.id))
            .cloned(),
    );
    newest_first(&mut items);
    Ok(Communications {
        items,
        list_starts,
        problems,
        refusals,
        index_error: None,
        seed_date,
        hint: list_hint(list_starts),
    })
}

/// One communication with its page's text, read live; `None` when FDA lists no such id.
pub fn communication(
    leg: &Leg<'_>,
    id: &str,
) -> Result<Mapped<Option<(DrugSafetyCommunication, DrugSafetyCommunicationText)>>, RequestError> {
    let seed = shipped()?;
    let mut problems = Vec::new();
    let mut refusals = Refusal::None;
    // An unreadable index row matters only when the requested id is not among the readable rows.
    let current = read_index(leg).map(|index| {
        let found = index.value.into_iter().find(|row| row.id.as_str() == id);
        if found.is_none() {
            problems = index.problems;
            refusals = index.refusals;
        }
        found
    });
    let listed = match current {
        Ok(Some(row)) => Some(row),
        unresolved => match seed.items.iter().find(|row| row.header.id.as_str() == id) {
            Some(row) => {
                leg.retain_copy(CopyReceipt::bundled(Some(seed.date)));
                Some(seed_listing(&row.header))
            }
            None => unresolved?,
        },
    };
    let Some(listed) = listed else {
        return Ok(Mapped {
            value: None,
            problems,
            refusals,
        });
    };
    let page = read_page(leg, &listed.path, false)?;
    let value =
        Some(read_map::communication(&listed, page, &mut problems).map_err(|_| malformed())?);
    Ok(Mapped {
        value,
        problems,
        refusals,
    })
}

fn seed_listing(row: &DrugSafetyCommunication) -> Listed {
    Listed {
        id: row.id.clone(),
        title: row.title.clone(),
        date: row.date.clone(),
        path: row
            .url
            .as_str()
            .strip_prefix(SITE)
            .unwrap_or_default()
            .to_owned(),
        url: row.url.clone(),
    }
}

fn read_index(leg: &Leg<'_>) -> Result<Mapped<Vec<Listed>>, RequestError> {
    let body = leg
        .call(
            &INDEX,
            Input::Params(&[]),
            Read::bytes().document_media(DocumentMedia::Html),
        )?
        .value
        .0;
    index(&String::from_utf8_lossy(&body))
        .filter(|rows| !rows.value.is_empty() || rows.refusals == Refusal::Refused)
        .ok_or_else(malformed)
}

fn read_page(leg: &Leg<'_>, path: &str, cache_only: bool) -> Result<Page, RequestError> {
    let segments = path
        .split('/')
        .filter(|s| !s.is_empty())
        .map(PathSegment::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(RequestError::Input)?;
    if !drugs_page(path) {
        return Err(malformed());
    }
    let endpoint = PAGE.clone().with_segments(&segments);
    let read = Read::bytes().document_media(DocumentMedia::Html);
    let read = if cache_only { read.cache_only() } else { read };
    let body = leg.call(&endpoint, Input::Params(&[]), read)?.value.0;
    page(&String::from_utf8_lossy(&body)).ok_or_else(malformed)
}

/// A page and its visible text; text BioData refuses makes the page unreadable, as a get finds it.
fn read_text(
    leg: &Leg<'_>,
    path: &str,
    cache_only: bool,
) -> Result<(Page, Option<DrugSafetyCommunicationText>), RequestError> {
    let mut page = read_page(leg, path, cache_only)?;
    let text = page_text(&std::mem::take(&mut page.text)).map_err(|_| malformed())?;
    Ok((page, text))
}

/// A row from a page just read, before the index's facts are laid over it.
fn newest_first(items: &mut [SearchRow]) {
    items.sort_by_key(|row| {
        std::cmp::Reverse(
            row.header
                .issued
                .as_ref()
                .and_then(biodata::PublisherDate::date)
                .or_else(|| row.header.date.as_ref()?.date())
                .map(key),
        )
    });
}

fn key(date: PartialDate) -> (u16, u8, u8) {
    (
        date.year(),
        date.month().unwrap_or_default(),
        date.day().unwrap_or_default(),
    )
}

fn malformed() -> RequestError {
    biomcp_fetch::bad_reply(Source::FdaDsc, None)
}
