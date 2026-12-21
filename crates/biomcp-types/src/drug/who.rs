//! WHO prequalification rows preserve source cells without authorization inference.
use crate::{DrugSource, QueryInvalid, ResponseBody};
use biodata::Text;
pub use biodata::{DrugWhoRow, WhoDateStatus};
use serde::{Deserialize, Serialize};
/// Source-ordered WHO matches; prequalification does not establish US/EU authorization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugWhoPage {
    // Totals come before the rows (0939): an agent that reads only the start of a long reply
    // sees that the rows are one page of more.
    /// Matching rows in the complete local snapshot.
    pub total: u64,
    /// Bounded native rows in export order.
    #[serde(default)]
    pub items: Box<[DrugWhoRow]>,
}
/// Source-scoped native rows for one exact WHO reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugWhoCard {
    /// Exact requested and source-matched reference.
    pub reference: Text,
    /// Every native row for that reference, without invented fields.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub native_rows: Box<[DrugWhoRow]>,
}
/// WHO exact-reference selector keeps the shared DrugId contract unchanged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields"))]
pub struct DrugWhoGet(Fields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Exact WHO reference number, including native spaces; no name or alias resolution.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    input: Text,
    /// Explicit source who-pq; prequalification is source-scoped.
    source: DrugSource,
}
crate::query::validation::checked_query!(DrugWhoGet, Fields);
impl TryFrom<Fields> for DrugWhoGet {
    type Error = QueryInvalid;
    fn try_from(fields: Fields) -> Result<Self, Self::Error> {
        if fields.source != DrugSource::WhoPq {
            return Err(QueryInvalid::new(&["source"]));
        }
        Ok(Self(fields))
    }
}
impl DrugWhoGet {
    /// Exact requested native reference.
    pub fn input(&self) -> &Text {
        &self.0.input
    }
    /// Construct a checked action for a native WHO reference.
    pub fn new(input: Text) -> Self {
        Self(Fields {
            input,
            source: DrugSource::WhoPq,
        })
    }
}
impl ResponseBody for DrugWhoPage {
    const SCHEMA: &'static str = "biomcp.drug-who-page/7";
    type Query = crate::DrugSearch;
}
impl ResponseBody for DrugWhoCard {
    const SCHEMA: &'static str = "biomcp.drug-who-card/5";
    type Query = DrugWhoGet;
}
