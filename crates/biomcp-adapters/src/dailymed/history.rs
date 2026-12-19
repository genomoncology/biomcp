//! DailyMed SPL version history endpoint and date parsing.
use super::{Metadata, SPEC};
use biodata::{DrugId, Text};
use biomcp_fetch::{BadReply, Freshness, Input, Leg, Read, Reply, RequestError};
use serde::Deserialize;

/// One set's version history; live replies of 2026-12-18 are 1 to 10 KB.
const HISTORY: biomcp_fetch::Endpoint = SPEC.get("/").fresh(Freshness::Days(1)).bytes(256 * 1024);

#[derive(Debug, Deserialize)]
struct HistoryEnvelope {
    data: HistoryData,
    metadata: Metadata,
}
#[derive(Debug, Deserialize)]
struct HistoryData {
    spl: HistorySpl,
    history: Vec<HistoryVersion>,
}
#[derive(Debug, Deserialize)]
struct HistorySpl {
    setid: DrugId,
}
/// One published revision in DailyMed's SPL history listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryVersion(HistoryRow);
#[derive(Clone, Debug, PartialEq, Eq)]
struct HistoryRow {
    spl_version: u32,
    published_date: biodata::PartialDate,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct RawHistoryRow {
    spl_version: u32,
    published_date: Text,
}
impl HistoryVersion {
    /// The SPL version number DailyMed published.
    pub fn spl_version(&self) -> u32 {
        self.0.spl_version
    }
    /// The publication date DailyMed lists for this version.
    pub fn published_date(&self) -> biodata::PartialDate {
        self.0.published_date
    }
}
impl<'de> Deserialize<'de> for HistoryVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let row = RawHistoryRow::deserialize(deserializer)?;
        let published_date =
            parse_published_date(row.published_date.as_str()).map_err(serde::de::Error::custom)?;
        Ok(Self(HistoryRow {
            spl_version: row.spl_version,
            published_date,
        }))
    }
}
impl Reply for HistoryEnvelope {
    fn check(&self) -> Result<(), BadReply> {
        if self.metadata.current_page == 1
            && self.metadata.total_elements >= self.data.history.len()
        {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

/// Fetch one set's DailyMed SPL version history and whether DailyMed lists more versions beyond
/// this page.
pub fn history(leg: &Leg<'_>, set: &DrugId) -> Result<(Vec<HistoryVersion>, bool), RequestError> {
    let endpoint = HISTORY
        .clone()
        .with_path(format!("/dailymed/services/v2/spls/{set}/history.json"))
        .map_err(|_| biomcp_fetch::bad_reply(SPEC.source, None))?;
    let envelope = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<HistoryEnvelope>::json(),
        )?
        .value;
    if envelope.data.spl.setid != *set {
        return Err(biomcp_fetch::bad_reply(SPEC.source, Some(200)));
    }
    let truncated = envelope.metadata.total_elements > envelope.data.history.len();
    Ok((envelope.data.history, truncated))
}

/// Parse DailyMed's `"Mon DD, YYYY"` publication date (or ISO `YYYY-MM-DD`) into a `PartialDate`.
pub(super) fn parse_published_date(raw: &str) -> Result<biodata::PartialDate, &'static str> {
    let trimmed = raw.trim();
    if trimmed.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        return trimmed
            .parse()
            .map_err(|_| "invalid DailyMed published_date");
    }
    let mut parts = trimmed.split_whitespace();
    let month = match parts.next() {
        Some("Jan") => 1u8,
        Some("Feb") => 2,
        Some("Mar") => 3,
        Some("Apr") => 4,
        Some("May") => 5,
        Some("Jun") => 6,
        Some("Jul") => 7,
        Some("Aug") => 8,
        Some("Sep") => 9,
        Some("Oct") => 10,
        Some("Nov") => 11,
        Some("Dec") => 12,
        _ => return Err("invalid DailyMed published_date month"),
    };
    let day: u8 = parts
        .next()
        .and_then(|s| s.strip_suffix(','))
        .ok_or("invalid DailyMed published_date day")?
        .parse()
        .map_err(|_| "invalid DailyMed published_date day")?;
    let year: u16 = parts
        .next()
        .ok_or("invalid DailyMed published_date year")?
        .parse()
        .map_err(|_| "invalid DailyMed published_date year")?;
    if parts.next().is_some() {
        return Err("trailing DailyMed published_date tokens");
    }
    format!("{year:04}-{month:02}-{day:02}")
        .parse()
        .map_err(|_| "invalid DailyMed published_date")
}
