//! Source facts shared by discovery, health and commands.
use crate::decl::{Guidance, Probe, SourceDecl};
use biomcp_fetch::Arg;
pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &super::SPEC,
    display: "openFDA drug label",
    discovery_aliases: &[],
    registry_order: Some(47),
    probe: Probe::Get("", &[("limit", Arg::Num(1))]),
    components: &[],
    auxiliary: &[&crate::dailymed::SPEC],
    bundles: &[],
    guidance: Guidance {
        deadline: None,
        quota: None,
    },
    key: Some(&KEY),
};

pub(crate) static KEY: crate::decl::KeyDecl = crate::decl::KeyDecl {
    spec: &super::SPEC,
    name: biomcp_fetch::SecretName::OpenfdaApiKey,
    suffix: "",
    word: "openfda",
    order: 6,
};
