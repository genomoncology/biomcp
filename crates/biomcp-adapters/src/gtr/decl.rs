//! Source facts shared by discovery, health and commands.
use crate::decl::{Guidance, Probe, SourceDecl};
pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &super::SPEC,
    display: "NCBI Genetic Testing Registry",
    discovery_aliases: &[],
    registry_order: Some(3),
    probe: Probe::Get(crate::gtr::HEALTH_PATH, &[]),
    components: &[],
    auxiliary: &[],
    bundles: &[&BUNDLE],
    guidance: Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};
/// The shared replacement help, plus how long this sync takes (1429: 49 seconds for a release
/// build on a fast connection; the 252 MB download alone takes about four minutes at 1 MB/s).
const SYNC_HELP: &str = "Replace the complete validated local bundle atomically. Reads use stored data and never \
    synchronize. Failed replacement preserves the last usable bundle. Downloads about 252 MB and stores \
    about 780,000 rows: about a minute on a fast connection, about five minutes at 1 MB/s.";
pub(crate) static BUNDLE: crate::decl::BundleDecl = crate::decl::BundleDecl {
    help: SYNC_HELP,
    name: "gtr",
    source: biomcp_types::Source::Gtr,
    order: 8,
    sync: |fetch| crate::decl::BundleReply::Standard(super::sync(fetch), false),
    state: super::bundle_state,
};
impl crate::decl::Bundle {
    /// Synchronize the NCBI Genetic Testing Registry local catalog.
    pub const GTR: Self = Self(&BUNDLE);
}
