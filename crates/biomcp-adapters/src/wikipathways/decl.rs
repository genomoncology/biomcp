//! Source facts shared by discovery, health and commands.
use crate::decl::{Guidance, Probe, SourceDecl};
pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &super::SPEC,
    display: "WikiPathways",
    discovery_aliases: &[],
    registry_order: Some(25),
    probe: Probe::Get("/help.html", &[]),
    components: &[],
    auxiliary: &[],
    bundles: &[&BUNDLE],
    guidance: Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};
pub(crate) static BUNDLE: crate::decl::BundleDecl = crate::decl::BundleDecl {
    help: "Atomically replace WikiPathways search/get metadata catalogs. Reads fetch missing catalogs only. \
        Membership names source and release without implying therapy, response or actionability. No enrichment.",
    name: "wikipathways",
    source: biomcp_types::Source::WikiPathways,
    order: 3,
    sync: |fetch| crate::decl::BundleReply::WikiPathways(super::sync(fetch)),
    state: super::bundle_state,
};
impl crate::decl::Bundle {
    /// Synchronize the WikiPathways local catalog.
    pub const WIKI_PATHWAYS: Self = Self(&BUNDLE);
}
