//! One drug name looked up in each market's own source: one row per market, each from its own
//! record, with no record or date joined across markets.
use super::{DrugSection, DrugSource};
use crate::{QueryInvalid, Reason, ResponseBody};
use biodata::{DrugMarketAuthorization, Text};
use serde::{Deserialize, Serialize};

/// A drug name's registration row in each market BioMCP reads: US FDA (Drugs@FDA), the EU
/// centralised procedure (EMA) and WHO prequalification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields"))]
pub struct DrugMarketsGet(Fields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Complete brand or generic name, looked up in each market's source on its own.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    input: Text,
    /// The markets section, alone.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 1)))]
    section: Box<[DrugSection]>,
    /// One market's source, to read only that market: drugsfda, ema or who-pq.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<DrugSource>,
}
crate::query::validation::checked_query!(DrugMarketsGet, Fields);
impl TryFrom<Fields> for DrugMarketsGet {
    type Error = QueryInvalid;
    fn try_from(fields: Fields) -> Result<Self, Self::Error> {
        if fields.section.as_ref() != [DrugSection::Markets] {
            return Err(QueryInvalid::new(&["section"]));
        }
        if fields
            .source
            .is_some_and(|source| !Self::SOURCES.contains(&source))
        {
            return Err(QueryInvalid::new(&["source"])
                .with_message(crate::ErrorMessage::DrugMarketsSourceUnknown));
        }
        Ok(Self(fields))
    }
}
impl DrugMarketsGet {
    /// Each market's own source, in reply order.
    pub const SOURCES: [DrugSource; 3] = [DrugSource::Drugsfda, DrugSource::Ema, DrugSource::WhoPq];
    /// The name every market looks up.
    pub fn input(&self) -> &Text {
        &self.0.input
    }
    /// Whether this call reads the market whose source this is: every market, or the one named.
    pub fn reads(&self, source: DrugSource) -> bool {
        self.0.source.is_none_or(|chosen| chosen == source)
    }
    /// Look up one name in every market.
    pub fn new(input: Text) -> Self {
        Self(Fields {
            input,
            section: vec![DrugSection::Markets].into(),
            source: None,
        })
    }
    /// Restrict the lookup to one market's source.
    pub fn for_source(mut self, source: DrugSource) -> Result<Self, QueryInvalid> {
        self.0.source = Some(source);
        self.0.try_into()
    }
}

/// One row per market read, in the order drugsfda, ema, who-pq; `--source` reads one market.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugMarkets {
    /// Each market's row from its own source; a market without a record says so.
    pub markets: Box<[DrugMarket]>,
}

/// One market's record for the name, as its own source states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugMarket {
    /// The market's source: drugsfda (US FDA), ema (EU centralised procedure) or who-pq
    /// (WHO prequalification).
    pub source: DrugSource,
    /// Whether this source has a record for the name.
    pub state: DrugMarketState,
    /// The market's own record for the name: its number, name, holder, statuses, first approval
    /// with that market's date role, and public page. Dates are never compared across markets.
    #[serde(flatten)]
    pub authorization: DrugMarketAuthorization,
    /// How many records in this source matched the name; a found row is one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matches: Option<u64>,
    /// How this record was chosen among the matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<Box<str>>,
    /// Why a failed source gave no answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
}

impl DrugMarket {
    /// A row for `source` in `state` that states no record yet.
    pub fn new(source: DrugSource, state: DrugMarketState) -> Self {
        Self {
            source,
            state,
            authorization: DrugMarketAuthorization::default(),
            matches: None,
            choice: None,
            reason: None,
        }
    }
}

impl std::ops::Deref for DrugMarket {
    type Target = DrugMarketAuthorization;
    fn deref(&self) -> &DrugMarketAuthorization {
        &self.authorization
    }
}

impl std::ops::DerefMut for DrugMarket {
    fn deref_mut(&mut self) -> &mut DrugMarketAuthorization {
        &mut self.authorization
    }
}

biodata::wire_enum! {
    /// Whether a market's source has a record for the name.
    DrugMarketState {
        /// The source has a record; the row carries it.
        Found => "found",
        /// The source answered and has no record for the name.
        NoRecord => "no-record",
        /// The product belongs to a class outside the market source's coverage.
        NotCovered => "not-covered",
        /// The source could not be read, so the row says nothing about the market.
        Failed => "failed"
    }
}

impl ResponseBody for DrugMarkets {
    const SCHEMA: &'static str = "biomcp.drug-markets/3";
    type Query = DrugMarketsGet;
}
