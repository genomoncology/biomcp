//! Source declarations and access used by the command interfaces.
#![deny(clippy::wildcard_enum_match_arm)]
pub use biomcp_adapters::gnomad::variant::{
    DATASET as GNOMAD_VARIANT_DATASET, scope_help as gnomad_variant_scope_help,
    scope_label as gnomad_variant_scope_label,
};
pub use biomcp_adapters::guidance::{WONDER_QUOTA, deadline, notices};
pub use biomcp_adapters::key_check;
pub use biomcp_adapters::quotas::{configure as source_pacing, policies as pacing_policies};
pub use biomcp_adapters::registry::records::{RecordKind, declaration, record_url};
pub use biomcp_adapters::registry::{
    components, disable_groups, disabled, disabled_uses, discovery_aliases, display_name, group,
    key_name, key_source, key_suffix, key_tier, keys, outcome, requests, restore_outcome, sources,
    sources_for_use, switchable, switchable_source, terms,
};

pub use biomcp_adapters::decl::{BundleReply, bundles, hosted_bundles};
pub use biomcp_adapters::purple_book::sync_file as sync_purple_book;
pub use biomcp_adapters::{Mapped, Refusal};
/// Synchronize the adapter declared by a checked catalog selector.
pub fn sync(fetch: &biomcp_fetch::Fetch, bundle: crate::Bundle) -> BundleReply {
    bundle.sync(fetch)
}

/// Configuration actions for source transport failures.
pub fn network(sources: &[biomcp_types::SourceOutcome]) -> Vec<crate::next::Step> {
    crate::next::network(sources)
}

/// Label publisher terms for an independently disclosed aggregator component.
pub use biomcp_adapters::myvariant::components::label as component_label;
