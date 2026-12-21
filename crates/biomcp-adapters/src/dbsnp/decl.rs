//! Source facts shared by discovery, health and commands.
use crate::decl::{Guidance, Probe, SourceDecl};
use biomcp_fetch::Arg;
pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &super::merge::SPEC,
    display: "dbSNP",
    discovery_aliases: &[],
    registry_order: Some(69),
    probe: Probe::Get(
        "/einfo.fcgi",
        &[("db", Arg::Text("snp")), ("retmode", Arg::Text("json"))],
    ),
    components: &[],
    auxiliary: &[],
    bundles: &[],
    guidance: Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};
