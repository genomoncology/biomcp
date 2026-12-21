//! A drug search row or selected identity: `DrugIdentity` with the reply's own fields.
//!
//! The identity's namespace is always a drug source's spelling, so replies name it `source`,
//! while keeping the rest of the identity's JSON unchanged.
use super::header_source as sourced;
use super::{DrugNameMatch, DrugNameResolution, DrugSource};
use biodata::{DrugId, DrugIdentity, DrugIdentityLevel, Text};
use serde::{Deserialize, Serialize};

biodata::wire_enum! {
    /// Why a label search row has no display name.
    LabelNameStatus {
        /// Neither openFDA nor a marked product name on the label supplied a name.
        NotStated => "not-stated"
    }
}

/// One source candidate, without authorization, targets, label text or interactions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugHeader {
    /// Exact name choice, ranking rule and bounded alternative commands; omitted for native ID calls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_resolution: Option<DrugNameResolution>,
    /// The record's identity as its source states it, with its namespace under the name `source`.
    #[serde(flatten, with = "sourced")]
    #[cfg_attr(feature = "schema", schemars(schema_with = "sourced::schema"))]
    pub identity: DrugIdentity,
    /// Complete native name fields matching the search input; omitted outside label searches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_name: Option<DrugNameMatch>,
    /// The label sentence holding the searched mechanism wording; openFDA label mechanism searches only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pub matched_sentence: Option<Text>,
    /// DailyMed currency warning for this openFDA search row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency_notice: Option<Box<str>>,
    /// Present only on openFDA label search rows without a stated drug name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
    pub name_status: Option<LabelNameStatus>,
    /// Application-type state on an openFDA label row kept under `--application-type` because
    /// openFDA omitted its application numbers; omitted on confirmed rows and other searches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
    pub application_type_status: Option<super::LabelApplicationTypeStatus>,
}

impl DrugHeader {
    /// A header for one record of `source`, with no name, revision or links yet.
    pub fn new(source: DrugSource, id: DrugId, identity_level: DrugIdentityLevel) -> Self {
        Self::of(DrugIdentity::new(
            id,
            sourced::namespace(source),
            identity_level,
        ))
    }
    /// A header for an identity whose namespace is a drug source's spelling.
    pub fn of(identity: DrugIdentity) -> Self {
        Self {
            name_resolution: None,
            identity,
            matched_name: None,
            matched_sentence: None,
            currency_notice: None,
            name_status: None,
            application_type_status: None,
        }
    }
    /// The single source responsible for this header.
    ///
    /// Every header is built from a `DrugSource` or read back from a reply's `source`, so the
    /// namespace always names one; MyChem, the default search source, stands in otherwise.
    pub fn source(&self) -> DrugSource {
        self.identity
            .namespace
            .as_str()
            .parse()
            .unwrap_or(DrugSource::Mychem)
    }
}

impl std::ops::Deref for DrugHeader {
    type Target = DrugIdentity;
    fn deref(&self) -> &DrugIdentity {
        &self.identity
    }
}

impl std::ops::DerefMut for DrugHeader {
    fn deref_mut(&mut self) -> &mut DrugIdentity {
        &mut self.identity
    }
}
