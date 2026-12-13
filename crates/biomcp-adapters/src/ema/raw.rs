use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::{KeyKind, Keys, Row};
use serde::Deserialize;
use std::collections::BTreeMap;
#[derive(Debug, Deserialize)]
pub(super) struct Meta {
    pub timestamp: Option<crate::raw::Field<biodata::Text>>,
    pub total_records: usize,
}
#[derive(Debug)]
pub(super) struct Medicine {
    pub id: biodata::DrugId,
    pub source: biodata::Text,
    pub record: biodata::Text,
    pub meta: Meta,
    pub fields: BTreeMap<String, crate::raw::Field<String>>,
}
#[derive(Deserialize)]
struct Fields {
    #[serde(rename = "_bundle_meta")]
    meta: Meta,
    #[serde(flatten)]
    fields: BTreeMap<String, crate::raw::Field<String>>,
}
impl<'de> Deserialize<'de> for Medicine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::try_from(Fields::deserialize(deserializer)?)
            .map_err(|_| serde::de::Error::custom("Invalid EMA medicine record"))
    }
}
impl TryFrom<Fields> for Medicine {
    type Error = BadReply;
    fn try_from(value: Fields) -> Result<Self, Self::Error> {
        let field = |name| match value.fields.get(name) {
            Some(crate::raw::Field::Value(value)) => Ok(value.as_str()),
            _ => Err(BadReply),
        };
        let id = field("ema_product_number")?.parse().map_err(|_| BadReply)?;
        let source = biodata::Text::new("ema").map_err(|_| BadReply)?;
        let record = biodata::Text::new(field("ema_product_number")?).map_err(|_| BadReply)?;
        Ok(Self {
            id,
            source,
            record,
            meta: value.meta,
            fields: value.fields,
        })
    }
}
pub(super) fn date(text: &str) -> biodata::PublisherDate {
    let parsed = crate::source_date::NumericDate::DayFirstSlash
        .parse(text)
        .and_then(Result::ok);
    biodata::PublisherDate::read(text, parsed)
}
impl Medicine {
    pub(super) fn field(&self, name: &str) -> Option<Result<&str, BadReply>> {
        field(&self.fields, name)
    }
}
/// A field's text, with a blank cell read as absent: EMA's files leave a cell blank when the
/// medicine or referral has no such value (2026-11-15: 2,705 of 2,765 medicines have a blank
/// `opinion_status`, 833 a blank `revision_number`, 44 of 593 referrals a blank decision date).
/// A value that is not text stays an error, which the mapping reports as a problem.
fn field<'a>(
    fields: &'a BTreeMap<String, crate::raw::Field<String>>,
    name: &str,
) -> Option<Result<&'a str, BadReply>> {
    match fields.get(name)? {
        crate::raw::Field::Value(value) if value.is_empty() => None,
        crate::raw::Field::Value(value) => Some(Ok(value.as_str())),
        crate::raw::Field::Invalid(_) => Some(Err(BadReply)),
    }
}
#[cfg(feature = "fetch")]
/// One row of EMA's referrals file, keyed by its `reference_number`.
#[derive(Debug)]
pub(super) struct Referral {
    pub reference: String,
    pub meta: Meta,
    pub fields: BTreeMap<String, crate::raw::Field<String>>,
}
#[cfg(feature = "fetch")]
impl<'de> Deserialize<'de> for Referral {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Fields::deserialize(deserializer)?;
        let reference = match value.fields.get("reference_number") {
            Some(crate::raw::Field::Value(reference)) => reference.to_owned(),
            _ => return Err(serde::de::Error::custom("Invalid EMA referral record")),
        };
        Ok(Self {
            reference,
            meta: value.meta,
            fields: value.fields,
        })
    }
}
#[cfg(feature = "fetch")]
impl Referral {
    pub(super) fn field(&self, name: &str) -> Option<Result<&str, BadReply>> {
        field(&self.fields, name)
    }
}
#[cfg(feature = "fetch")]
impl Row for Referral {
    fn data_date(&self) -> Option<&str> {
        self.meta.data_date()
    }
    fn check_bundle(&self, rows: usize) -> Result<(), BadReply> {
        self.meta.check_bundle(rows)
    }
    // EMA's live file repeats some reference numbers, such as EMEA/H/A-31/1337 with two
    // decision dates, and the bundle store refuses a file whose Id keys repeat.
    fn keys(&self) -> Keys {
        Keys {
            exact: vec![(KeyKind::Xref, self.reference.as_str().into())],
            words: Vec::new(),
        }
    }
}
#[cfg(feature = "fetch")]
impl Meta {
    fn data_date(&self) -> Option<&str> {
        self.timestamp
            .as_ref()
            .and_then(crate::raw::Field::as_ref)
            .map(|date| date.as_str())
    }
    fn check_bundle(&self, rows: usize) -> Result<(), BadReply> {
        if self.total_records != rows {
            return Err(BadReply);
        }
        Ok(())
    }
}
#[cfg(feature = "fetch")]
impl Row for Medicine {
    fn data_date(&self) -> Option<&str> {
        self.meta.data_date()
    }
    fn check_bundle(&self, rows: usize) -> Result<(), BadReply> {
        self.meta.check_bundle(rows)
    }
    fn keys(&self) -> Keys {
        Keys {
            exact: vec![(KeyKind::Id, self.id.to_string().into())],
            words: [
                "name_of_medicine",
                "active_substance",
                "international_non_proprietary_name_common_name",
            ]
            .into_iter()
            .filter_map(|field| self.field(field).and_then(Result::ok).map(Into::into))
            .collect(),
        }
    }
}
