use crate::status;
use biomcp_fetch::{LegReport, RequestError};
use biomcp_types::{Reason, Source, SourceOutcome, SourceStatus};

pub(super) fn error(error: RequestError) -> bool {
    status::reason(error) == Some(Reason::OutOfScope)
}

pub(super) fn report(
    source: Source,
    leg: LegReport,
    failure: Option<RequestError>,
) -> SourceOutcome {
    let mut outcome = status::source(source, leg, failure);
    if failure.is_some_and(error) {
        let (scope, route) = if source == Source::Reactome {
            (
                "BioMCP reads human Reactome pathways only.",
                crate::route_scope::REACTOME,
            )
        } else {
            (
                "BioMCP reads human WikiPathways pathways only.",
                crate::route_scope::WIKI_PATHWAYS,
            )
        };
        outcome.set_status(SourceStatus::Skipped(Some(Reason::OutOfScope)));
        outcome.guide(scope);
        outcome.guide(route);
    }
    outcome
}
