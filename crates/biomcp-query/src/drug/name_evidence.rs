//! Source observations and recovery commands for an unfinished drug name lookup.
use crate::{Outcome, status};
use biomcp_types::{
    DrugSource, Reason, Request, Source, SourceOutcome, SourceState, SourceStatus, StepKind,
};

#[derive(Default)]
pub(super) struct Evidence {
    pub(super) sources: Vec<SourceOutcome>,
    pub(super) problems: Vec<biomcp_types::Problem>,
    pub(super) local: Option<biomcp_fetch::RequestError>,
    /// A source's one record for the typed name also names it for veterinary use.
    pub(super) veterinary: bool,
    /// Drugs@FDA application numbers stated by an openFDA label for the typed name.
    pub(super) label_applications: Vec<biodata::DrugId>,
}
impl Evidence {
    /// What another source's name for the typed one opened, with these lookups, qualified by
    /// the typed brand's product line: ChEMBL names neomycin sulfate Neosporin, a brand MyChem
    /// sells only as products of different ingredients (1440).
    pub(super) fn answered(
        &self,
        found: Vec<Outcome>,
        queries: &[biomcp_types::DrugGet],
        line: Option<&[Vec<String>]>,
    ) -> Vec<Outcome> {
        let Some(query) = queries.first() else {
            return found;
        };
        let lookup_failed = self.lookup_failed();
        let mut found = crate::drug::resolve::lined(found, query.input().as_str(), line);
        for (part, requested) in found.iter_mut().zip(queries) {
            self.append(part, query.source());
            if lookup_failed {
                match part.status() {
                    biomcp_types::Status::Complete => status::item(part, true, false, true),
                    biomcp_types::Status::Absent => status::item(part, false, true, false),
                    _ => (),
                }
                recovery(part, Request::GetDrug(requested.clone()));
            }
        }
        found
    }

    /// Not finding the record is an answer only when every name lookup read a current copy
    /// (1059, 1087).
    pub(super) fn lookup_failed(&self) -> bool {
        self.local.is_some() || self.sources.iter().any(status::lookup_unread)
    }
    pub(super) fn deadline(&mut self, source: Source) {
        self.sources.push(biomcp_adapters::registry::outcome(
            source,
            SourceStatus::Failed(Some(Reason::DeadlineExceeded)),
        ));
    }

    pub(super) fn observe(&mut self, out: &Outcome, source: DrugSource, unsettled: bool) {
        self.observe_sources(
            out.sources.iter().cloned(),
            source,
            unsettled || out.dropped,
        );
        status::append(&mut self.problems, out.problems.iter().cloned());
        self.local = self.local.or(out.local);
    }

    pub(super) fn observe_sources(
        &mut self,
        reads: impl IntoIterator<Item = SourceOutcome>,
        source: DrugSource,
        unfinished: bool,
    ) {
        self.sources.extend(reads.into_iter().map(|mut read| {
            if unfinished && read.source == source.source() && read.state == SourceState::Ok {
                read.set_status(SourceStatus::Failed(None));
            }
            read
        }));
    }

    pub(super) fn append(&self, out: &mut Outcome, selected: DrugSource) {
        for source in &self.sources {
            // Successful component metadata cannot replace the selected native outcome.
            if source.source == selected.source() && !status::lookup_unread(source) {
                continue;
            }
            if let Some(existing) = out.sources.iter_mut().find(|s| s.source == source.source) {
                status::retain_source_state(existing, source);
            } else {
                out.sources.push(source.clone());
            }
        }
        for problem in &self.problems {
            if !out.problems.contains(problem) {
                out.problems.push(problem.clone())
            }
        }
        out.local = out.local.or(self.local);
    }
}

/// Offer the step that reads each source the lookup could not use again: the sync of a stored
/// copy, otherwise the same call without cached replies (1087).
pub(in crate::drug) fn recovery(out: &mut Outcome, request: Request) {
    let mut network = Vec::new();
    for source in out
        .sources
        .iter()
        .filter(|s| status::lookup_unread(s))
        .map(|s| s.source)
    {
        let step = match crate::sources::bundles().find(|b| b.source() == source) {
            Some(bundle) => {
                crate::next::Step::new(StepKind::Sync, &[source], crate::Action::Sync { bundle })
            }
            None if !network.contains(&source) => {
                network.push(source);
                continue;
            }
            None => continue,
        };
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
    if !network.is_empty() {
        let step = crate::next::Step::run(StepKind::Fresh, &network, request, true);
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
}
