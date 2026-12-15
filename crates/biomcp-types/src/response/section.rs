use crate::{Reason, Source, Text};
use serde::{Deserialize, Serialize};
/// The source's own entry for an entity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(extend("x-identifier" = true)))]
pub struct SourceRecord {
    /// The source's identifier, its authority (unknown when the source stated none) and its link.
    #[serde(flatten)]
    pub entry: biodata::PublisherRecord,
}
impl SourceRecord {
    /// Name a source's own record whose authority the source did not state.
    pub fn unstated(id: Text, url: Option<Text>) -> Self {
        Self {
            entry: {
                let mut record =
                    biodata::PublisherRecord::new(biodata::SourceIdentifierNamespace::Unknown, id);
                record.url = url;
                record
            },
        }
    }
    /// Name the identifier a source was asked, under its authority when the
    /// identifier does not carry one, such as `UniProt` `P33981` or `HGNC:1097`.
    pub fn asked(namespace: Option<&str>, id: impl std::fmt::Display) -> Option<Self> {
        Some(Self {
            entry: biodata::PublisherRecord::new(
                match namespace {
                    Some(namespace) => Text::new(namespace).ok()?.into(),
                    None => biodata::SourceIdentifierNamespace::Unknown,
                },
                Text::new(&id.to_string()).ok()?,
            ),
        })
    }
}
/// A requested section has exactly one state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", schemars(rename = "Section_{T}"))]
pub enum Section<T> {
    /// The source returned data.
    Data {
        #[doc = "Source identity."]
        source: Source,
        #[doc = "Whole section data."]
        data: T,
    },
    /// The source answered with no data.
    Empty {
        #[doc = "Source identity."]
        source: Source,
        #[doc = "Native entry, if any."]
        #[serde(skip_serializing_if = "Option::is_none")]
        record: Option<SourceRecord>,
    },
    /// A requested source failed.
    Unavailable {
        #[doc = "Source identity."]
        source: Source,
        #[doc = "Typed reason."]
        reason: Reason,
    },
    /// User settings prevented the source request.
    Skipped {
        #[doc = "Source identity."]
        source: Source,
        #[doc = "Typed reason."]
        reason: Reason,
    },
    /// Entity facts rule this section out.
    NotApplicable,
}

impl<T> Section<T> {
    /// Preserve policy skips when a source cannot supply a requested section.
    pub fn unavailable(source: Source, reason: Reason) -> Self {
        if matches!(reason, Reason::Disabled | Reason::NoKey) {
            Self::Skipped { source, reason }
        } else {
            Self::Unavailable { source, reason }
        }
    }
}
