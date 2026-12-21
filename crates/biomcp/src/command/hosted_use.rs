//! Hosted use restrictions preserve server exclusions and caller credential scope.
use super::Context;
use biomcp_fetch::{Fetch, KeyUse};
use biomcp_types::Use;

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DeclaredUse {
    Restricted,
    Commercial,
    #[default]
    Academic,
}
impl DeclaredUse {
    pub(crate) fn permits(self, usage: Self) -> bool {
        usage <= self
    }
    pub(crate) fn allowed(self) -> &'static str {
        match self {
            Self::Restricted => "restricted",
            Self::Commercial => "restricted, commercial",
            Self::Academic => "restricted, commercial, academic",
        }
    }
    pub(crate) fn parse(value: Option<&str>) -> Option<Self> {
        match value {
            None | Some("restricted") => Some(Self::Restricted),
            Some("commercial") => Some(Self::Commercial),
            Some("academic") => Some(Self::Academic),
            Some(_) => None,
        }
    }
}

/// The hosted header naming sources one request leaves out.
pub(crate) const EXCLUDE_HEADER: &str = "x-biomcp-exclude-sources";

pub(crate) fn restrict(fetch: Fetch, context: Option<Context<'_>>) -> Fetch {
    let Some(context) = context else {
        return fetch;
    };
    // A request's own list narrows every declared use, academic included.
    let fetch = fetch.restrict_sources(context.excluded.cloned().unwrap_or_default());
    if !matches!(
        context.declared_use,
        Some(DeclaredUse::Restricted | DeclaredUse::Commercial)
    ) {
        return fetch;
    }
    let fetch = if context.declared_use == Some(DeclaredUse::Restricted) {
        fetch.restrict_studies()
    } else {
        fetch
    };
    fetch
        .restrict_sources(disabled(context.declared_use, context.secrets))
        .restrict_uses(
            [Use::Noncommercial, Use::Licensed, Use::PerRecord]
                .into_iter()
                .collect(),
        )
}

/// Sources whose terms bar every commercial entity, so no caller key admits them at `commercial`.
/// AlphaGenome: "aren't available for any commercial entity, even if conducting non-commercial work".
const NO_COMMERCIAL_ENTITIES: [biomcp_types::Source; 1] = [biomcp_types::Source::AlphaGenome];

pub(crate) fn disabled(
    declared_use: Option<DeclaredUse>,
    secrets: Option<&biomcp_fetch::Secrets>,
) -> std::collections::BTreeSet<biomcp_types::Source> {
    if !matches!(
        declared_use,
        Some(DeclaredUse::Restricted | DeclaredUse::Commercial)
    ) {
        return Default::default();
    }
    [Use::Noncommercial, Use::Licensed]
        .into_iter()
        .flat_map(biomcp_query::sources::sources_for_use)
        .filter(|source| {
            declared_use == Some(DeclaredUse::Restricted)
                || NO_COMMERCIAL_ENTITIES.contains(source)
                || !biomcp_query::sources::requests().any(|spec| {
                    spec.source == *source
                        && matches!(spec.key, KeyUse::Required(key)
                            if secrets.is_some_and(|secrets| secrets.fingerprint(key.secret).is_some()))
                })
        })
        .collect()
}
