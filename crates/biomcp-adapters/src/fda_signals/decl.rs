//! FDA website identity and pacing shared by the quarterly index and reports.
use crate::decl::{Guidance, Probe, SourceDecl};
use biomcp_fetch::{KeyUse, SourceSpec};
use biomcp_types::Source;
use std::time::Duration;

/// The command and source selector for FDA safety signals.
pub const NAME: &str = "fda-safety-signals";
pub(super) const SOURCE: Source = Source::FdaSafetySignals;
pub(super) const INDEX: &str = concat!(
    "/drugs/fda-adverse-event-monitoring-system-aems/",
    "new-safety-information-or-potential-signals-serious-risks-identified-fda-adverse-event-monitoring"
);

/// FDA website policy: “They are in the public domain and may be republished, reprinted and otherwise used freely”.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: crate::fda_dsc::SPEC.user_agent,
    source: Source::FdaSafetySignals,
    base: crate::fda_dsc::SITE,
    terms: crate::fda_dsc::SPEC.terms,
    quota: &crate::quotas::FDA_DSC,
    key: KeyUse::None,
    deadline: Duration::from_secs(8),
    command_budget: None,
};

pub(super) static WAYBACK: SourceSpec = SourceSpec {
    source: Source::FdaSafetySignals,
    terms: crate::fda_dsc::SPEC.terms,
    base: "https://web.archive.org",
    quota: &crate::quotas::FDA_ARCHIVE,
    ..SPEC
};
pub(super) static ARCHIVE_IT: SourceSpec = SourceSpec {
    source: Source::FdaSafetySignals,
    terms: crate::fda_dsc::SPEC.terms,
    base: "https://wayback.archive-it.org",
    ..WAYBACK
};

pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &crate::fda_signals::decl::SPEC,
    display: "FDA Potential Safety Signals",
    discovery_aliases: &["FDA quarterly safety signals"],
    registry_order: Some(67),
    probe: Probe::Get(INDEX, &[]),
    components: &[],
    auxiliary: &[
        &crate::fda_signals::decl::WAYBACK,
        &crate::fda_signals::decl::ARCHIVE_IT,
    ],
    bundles: &[&BUNDLE],
    guidance: Guidance {
        deadline: None,
        quota: Some(
            "FDA web lists share a 30-second request interval as requested in FDA's robots.txt.",
        ),
    },
    key: None,
};

pub(crate) static BUNDLE: crate::decl::BundleDecl = crate::decl::BundleDecl {
    name: NAME,
    help: "Read and cache FDA's listed safety-signal quarters, including the archive.",
    source: SOURCE,
    order: 20,
    sync: super::sync::sync,
    state: super::sync::state,
};
