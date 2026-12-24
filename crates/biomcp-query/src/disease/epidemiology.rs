//! Orphanet's estimates, onset and inheritance for the records MONDO links a disease to (1665).
use crate::{Ctx, Outcome, status};
use biodata::Curie;
use biomcp_adapters::{Mapped, Refusal, orphadata};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{OrphanetEpidemiologyItem, Source, SourceOutcome};

/// The most records one reply reads with no stored copy, at two requests each. MONDO's release of
/// 2026-12-01 links 8,961 of 8,964 diseases to three or fewer; the most is six.
const MOST: usize = 3;

/// What was read of the linked records.
pub(super) struct Records {
    pub mapped: Mapped<Vec<OrphanetEpidemiologyItem>>,
    /// When a stored copy was acquired; None for a read of the records' own pages.
    pub acquired: Option<Option<i64>>,
    /// Records whose pages could not be read, with the first reason.
    failed: Vec<Curie>,
    error: Option<RequestError>,
    /// Linked records past the most one reply reads.
    unread: Vec<Curie>,
    /// Linked records Orphanet was asked for and holds nothing on.
    empty: Vec<Curie>,
    linked: usize,
}

/// Read the stored files when there is a copy, and otherwise each record's own pages: the whole
/// files are over a first read's size limit.
pub(super) fn read(
    cx: &Ctx<'_>,
    ids: &[Curie],
    deadline: Deadline<'_>,
) -> (Result<Records, RequestError>, SourceOutcome) {
    let stored_leg = cx.fetch.leg(&orphadata::SPEC, deadline);
    let (reply, report) = match orphadata::epidemiology_stored(&stored_leg) {
        Ok(true) => {
            let reply = orphadata::epidemiology(&stored_leg, ids);
            let reply = reply.map(|(mapped, acquired)| {
                let linked = unique(ids);
                let held = |id: &Curie| {
                    mapped
                        .value
                        .iter()
                        .any(|item| same(&item.epidemiology.id, id))
                };
                let empty = linked.iter().filter(|id| !held(id)).map(|id| (*id).clone());
                Records {
                    empty: empty.collect(),
                    mapped,
                    acquired: Some(acquired),
                    failed: Vec::new(),
                    error: None,
                    unread: Vec::new(),
                    linked: linked.len(),
                }
            });
            (reply, stored_leg.finish())
        }
        Ok(false) => {
            drop(stored_leg);
            let leg = cx.fetch.leg(&orphadata::API_SPEC, deadline).fresh(cx.fresh);
            let reply = each(&leg, ids);
            (reply, leg.finish())
        }
        Err(error) => (Err(error), stored_leg.finish()),
    };
    let error = reply.as_ref().err().copied();
    let source = status::source(Source::Orphadata, report, error);
    (reply, source)
}

/// Read each record, in the order the reply lists the links. One that fails leaves the others.
fn each(leg: &biomcp_fetch::Leg<'_>, ids: &[Curie]) -> Result<Records, RequestError> {
    let linked = unique(ids);
    let mut records = Records {
        mapped: Mapped {
            value: Vec::new(),
            problems: Vec::new(),
            refusals: Refusal::None,
        },
        acquired: None,
        failed: Vec::new(),
        error: None,
        unread: linked.iter().skip(MOST).map(|id| (*id).clone()).collect(),
        empty: Vec::new(),
        linked: linked.len(),
    };
    let mut answered = false;
    for id in linked.into_iter().take(MOST) {
        match orphadata::api_epidemiology(leg, id) {
            Ok(read) => {
                answered = true;
                if read.value.is_none() {
                    records.empty.push(id.clone());
                }
                records.mapped.value.extend(read.value);
                records.mapped.problems.extend(read.problems);
            }
            Err(error) => {
                records.failed.push(id.clone());
                records.error = records.error.or(Some(error));
            }
        }
    }
    match records.error {
        Some(error) if !answered => Err(error),
        _ => Ok(records),
    }
}

impl Records {
    /// Whether some linked record is not in the reply.
    pub(super) fn short(&self) -> bool {
        !self.failed.is_empty() || !self.unread.is_empty()
    }

    /// Name each linked record the reply lacks and offer its own read.
    pub(super) fn report(&self, source: &mut SourceOutcome, out: &mut Outcome) {
        if !self.failed.is_empty() {
            source.guide(format!(
                "Orphanet's pages for {} could not be read, so they are not in this reply; next reads them again.",
                listed(&self.failed)
            ));
        }
        // With one record, an absent reply says it.
        if !self.empty.is_empty() && self.linked > 1 {
            source.guide(format!(
                "Orphanet has no prevalence, onset or inheritance for {}, so this reply has nothing from {}.",
                listed(&self.empty),
                if self.empty.len() == 1 { "it" } else { "them" }
            ));
        }
        if !self.unread.is_empty() {
            source.guide(format!(
                "MONDO links this disease to {} Orphanet records. This reply reads the first {MOST}, in the order links lists them, and not {}; next reads each.",
                self.linked,
                listed(&self.unread)
            ));
        }
        for id in self.failed.iter().chain(&self.unread) {
            let step = super::orphadata::prevalence_step(id, &mut out.problems);
            out.next.extend(step);
        }
        if self.short() {
            status::missing(
                out,
                biodata::text!("/result/items"),
                Source::Orphadata,
                self.error.and_then(status::reason),
            );
        }
    }
}

/// Each record once, in the order the reply lists the links.
fn unique(ids: &[Curie]) -> Vec<&Curie> {
    let mut linked: Vec<&Curie> = Vec::new();
    for id in ids {
        if !linked.contains(&id) {
            linked.push(id);
        }
    }
    linked
}

/// Whether two IDs name one Orphanet record: MONDO writes ORPHANET:586 and the item Orphanet:586.
fn same(one: &Curie, other: &Curie) -> bool {
    one.as_str().eq_ignore_ascii_case(other.as_str())
}

fn listed(ids: &[Curie]) -> String {
    let ids: Vec<&str> = ids.iter().map(Curie::as_str).collect();
    ids.join(", ")
}
