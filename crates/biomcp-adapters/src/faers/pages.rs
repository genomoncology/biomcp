//! Read the suspect-role candidates in smaller pages when one reply cannot hold them (1479).
//!
//! openFDA sends each report whole, with every drug it lists, so the 100 newest candidates of a
//! widely used drug can exceed BioMCP's reply size limit (adalimumab's measured 27 MB on
//! 2026-12-11, one report alone 5.5 MB). Only then does BioMCP ask for the receipt-day counts,
//! which give the candidate total, and read the candidates in halves, halving again each page
//! that is still over the limit. A report over the limit by itself is left unread and named.
use super::{raw, search::fetch, suspect::CANDIDATE_LIMIT};
use crate::adverse_event_sources::received;
use crate::openfda::{Counts, Meta, revision_gap};
use biodata::PartialDate;
use biomcp_fetch::{Leg, Received, ReplyMetadata, RequestError};
use biomcp_types::{Reason, Source};
use std::collections::HashSet;

/// What the candidate read found.
#[derive(Debug)]
pub(super) enum Candidates {
    /// Every candidate the reads could hold, in receipt order.
    Read {
        /// The candidates as one reply.
        received: Received<raw::Response<raw::Candidate>>,
        /// Positions, newest first from 0, of candidates over the limit by themselves.
        unread: Vec<u32>,
    },
    /// One reply could not hold the candidates, and the receipt-day counts total more than the
    /// role check can read.
    Counted {
        /// Candidates in every receipt day.
        total: u64,
        /// Candidates per receipt day, in the publisher's order.
        days: Vec<(PartialDate, u64)>,
    },
}

/// Read the candidates in one reply, or in pages when that reply is over the size limit.
pub(super) fn candidates(leg: &Leg<'_>, selector: &str) -> Result<Candidates, RequestError> {
    let error = match fetch(leg, selector, 0, CANDIDATE_LIMIT) {
        Err(error) if too_large(&error) => error,
        whole => {
            return whole.map(|received| Candidates::Read {
                received,
                unread: Vec::new(),
            });
        }
    };
    let days = received::faers_day_counts(leg, selector)?;
    let total = days
        .iter()
        .fold(0_u64, |sum, (_, count)| sum.saturating_add(*count));
    let count = match u32::try_from(total) {
        // One reply could not hold candidates the day counts say are not there.
        Ok(0) => return Err(changed()),
        Ok(count) if count <= CANDIDATE_LIMIT => count,
        _ => return Ok(Candidates::Counted { total, days }),
    };
    let mut pages = Pages {
        total: count,
        first: None,
        rows: Vec::new(),
        unread: Vec::new(),
    };
    // One reply could not hold the whole set, so its halves are the first pages to try.
    pages.split(leg, selector, 0, count)?;
    pages.finish(error)
}

/// Whether a request stopped at the reply size limit.
fn too_large(error: &RequestError) -> bool {
    matches!(error, RequestError::Source(source) if source.reason == Reason::TooLarge)
}

/// Pages read so far, in receipt order.
#[derive(Debug)]
struct Pages {
    /// Candidates the receipt-day counts promise.
    total: u32,
    /// The first page read: its publisher date and reply metadata stand for every page.
    first: Option<(Meta, ReplyMetadata)>,
    rows: Vec<raw::Candidate>,
    unread: Vec<u32>,
}

impl Pages {
    /// Read `len` candidates from `offset` as two halves, left half first.
    fn split(
        &mut self,
        leg: &Leg<'_>,
        selector: &str,
        offset: u32,
        len: u32,
    ) -> Result<(), RequestError> {
        let half = len.div_ceil(2);
        self.read(leg, selector, offset, half)?;
        self.read(leg, selector, offset.saturating_add(half), len - half)
    }

    fn read(
        &mut self,
        leg: &Leg<'_>,
        selector: &str,
        offset: u32,
        len: u32,
    ) -> Result<(), RequestError> {
        if len == 0 {
            return Ok(());
        }
        match fetch(leg, selector, offset, len) {
            Ok(page) => self.add(page),
            Err(error) if too_large(&error) && len > 1 => self.split(leg, selector, offset, len),
            Err(error) if too_large(&error) => {
                self.unread.push(offset);
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Keep a page only when it describes the same candidate set as the day counts and the
    /// pages before it.
    fn add(&mut self, page: Received<raw::Response<raw::Candidate>>) -> Result<(), RequestError> {
        let raw::Response::Page { meta, results } = page.value else {
            return Err(changed());
        };
        if meta.results.total != u64::from(self.total) {
            return Err(changed());
        }
        match self.first.as_ref().map(|(meta, _)| meta.last_updated()) {
            Some(updated) if revision_gap(updated, meta.last_updated()).is_some() => {
                return Err(changed());
            }
            Some(_) => {}
            None => self.first = Some((meta, page.meta)),
        }
        self.rows.extend(results);
        Ok(())
    }

    /// Join the pages as one reply. Every candidate must be read once or named unread; when
    /// none could be read, the search fails as too large.
    fn finish(self, too_large: RequestError) -> Result<Candidates, RequestError> {
        let Some((mut meta, metadata)) = self.first else {
            return Err(too_large);
        };
        let mut seen = HashSet::new();
        if self.rows.len() + self.unread.len() != self.total as usize
            || !self
                .rows
                .iter()
                .all(|row| seen.insert(row.header.safetyreportid.clone()))
        {
            return Err(changed());
        }
        meta.results = Counts {
            skip: 0,
            limit: CANDIDATE_LIMIT,
            total: u64::from(self.total),
        };
        Ok(Candidates::Read {
            received: Received {
                value: raw::Response::Page {
                    meta,
                    results: self.rows,
                },
                meta: metadata,
            },
            unread: self.unread,
        })
    }
}

/// The pages do not describe one candidate set, as when openFDA updates between them.
fn changed() -> RequestError {
    biomcp_fetch::bad_reply(Source::Faers, Some(200))
}
