//! Allow-list of refreshable bundles served by hosted BioMCP.
use biomcp_fetch::ScheduledBundle;

/// Physical snapshots use independent schedules, including files that share one sync command.
pub fn hosted_bundles() -> impl Iterator<Item = &'static dyn ScheduledBundle> {
    [
        crate::hgnc::SCHEDULED,
        crate::clingen::SCHEDULED,
        crate::clingen::actionability::SCHEDULED,
        crate::gencc::SCHEDULED,
        crate::cbioportal::studies::SCHEDULED,
        crate::ema::SCHEDULED,
        crate::wikipathways::SCHEDULED,
        crate::gtr::SCHEDULED,
        crate::fda_cdx::SCHEDULED,
        crate::orphadata::SCHEDULED,
        crate::orphadata::SCHEDULED_XREFS,
        crate::gnomad::release::SCHEDULED,
    ]
    .into_iter()
    .flatten()
    .copied()
}
