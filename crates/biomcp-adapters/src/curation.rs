//! Index native disease identifiers and names in the validity exports.
use crate::Mapped;
use biodata::{Curie, Text};
use biomcp_fetch::{BundleInfo, Find, KeyKind, Keys};
use biomcp_types::{DiseaseCuration, DiseaseId};
use caseless::Caseless;
use std::collections::BTreeSet;

/// One export's checked matches and the snapshot that supplied them.
#[derive(Debug)]
pub struct CurationMatches {
    /// Matching source assertions and any row refusals.
    pub rows: Mapped<Vec<DiseaseCuration>>,
    /// Metadata of the local source copy used for the lookup.
    pub snapshot: BundleInfo,
}

pub(crate) fn index(keys: &mut Keys, id: Option<&str>, name: Option<&str>) {
    // Keep the existing bundle admission rule for rows without a usable gene key.
    if keys.exact.is_empty() {
        return;
    }
    keys.exact.extend(
        [("id", id), ("name", name)]
            .into_iter()
            .filter_map(|(kind, value)| {
                value.map(|value| (KeyKind::Xref, format!("{kind}:{value}").into()))
            }),
    );
    if let Some(name) = name {
        keys.exact.push((KeyKind::CurationTitle, fold(name).into()));
    }
}

/// Select curations by an exact native identity or a literal publisher title prefix.
#[derive(Clone, Copy, Debug)]
pub enum CurationLookup<'a> {
    /// Exact native identifier or title.
    Exact(&'a DiseaseId),
    /// Exact publisher match plus the checked MONDO root and its descendants.
    Expanded {
        /// Original publisher identity or name.
        exact: &'a DiseaseId,
        /// Canonical MONDO root identifier.
        root: &'a Curie,
        /// Lowercase CURIEs in the MONDO descendant set, excluding the root.
        descendants: &'a BTreeSet<String>,
    },
    /// Prefix of a publisher's own disease title.
    TitlePrefix(&'a Text),
}

impl CurationLookup<'_> {
    pub(crate) fn key(&self) -> String {
        match self {
            Self::Exact(id) | Self::Expanded { exact: id, .. } => match id {
                DiseaseId::Concept(_) => format!("id:{id}"),
                _ => format!("name:{id}"),
            },
            Self::TitlePrefix(prefix) => fold(prefix.as_str()),
        }
    }

    pub(crate) fn read<T>(&self, key: &str, fetch: impl FnOnce(Find<'_>) -> T) -> T {
        match self {
            Self::Exact(_) => fetch(Find::ExactOrUnindexed(KeyKind::Xref, key)),
            Self::TitlePrefix(_) => fetch(Find::PrefixOrUnindexed(KeyKind::CurationTitle, key)),
            Self::Expanded {
                root, descendants, ..
            } => {
                let ids: Vec<_> = std::iter::once(root.as_str())
                    .chain(descendants.iter().map(String::as_str))
                    .map(|id| format!("id:{id}"))
                    .collect();
                let keys: Vec<_> = std::iter::once(key)
                    .chain(ids.iter().map(String::as_str))
                    .collect();
                fetch(Find::AnyExactOrUnindexed(KeyKind::Xref, &keys))
            }
        }
    }

    pub(crate) fn matches(&self, id: Option<&str>, name: Option<&str>, key: &str) -> bool {
        match self {
            Self::Exact(requested) => exact(requested, id, name),
            Self::Expanded {
                exact: requested,
                root,
                ..
            } => {
                exact(requested, id, name)
                    || id.is_some_and(|id| {
                        id.eq_ignore_ascii_case(root.as_str()) || self.is_descendant(id)
                    })
            }
            Self::TitlePrefix(_) => name.is_some_and(|name| fold(name).starts_with(key)),
        }
    }

    /// Whether a source's native disease ID is a checked descendant of the root.
    pub fn is_descendant(&self, id: &str) -> bool {
        match self {
            Self::Expanded { descendants, .. } => descendants.contains(&id.to_ascii_lowercase()),
            _ => false,
        }
    }
}

fn exact(requested: &DiseaseId, id: Option<&str>, name: Option<&str>) -> bool {
    match requested {
        DiseaseId::Concept(_) => same(id, requested),
        _ => same(name, requested),
    }
}

fn same(candidate: Option<&str>, requested: &DiseaseId) -> bool {
    candidate.is_some_and(|value| value.eq_ignore_ascii_case(requested.as_str()))
}

fn fold(title: &str) -> String {
    title.chars().default_case_fold().collect()
}
