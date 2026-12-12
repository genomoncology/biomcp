//! FDA communication records and available page text for searches without a full crawl.
//! `scripts/fda_dsc_seed.py` rebuilds the seed with the FDA adapter, 30 seconds between reads.
use biodata::{DrugSafetyCommunicationText, PartialDate};
use biomcp_types::DrugSafetyCommunication;
use serde::Deserialize;

/// The search record and the page text available to match, held outside the reply.
#[derive(Debug, Clone)]
pub struct SearchRow {
    /// FDA's index and page facts.
    pub header: DrugSafetyCommunication,
    /// The page's visible text once the page is read: `None` while it is unread, and `Some(None)`
    /// when the read page shows no text, which still counts as searched.
    pub text: Option<Option<DrugSafetyCommunicationText>>,
}

/// A read page's visible text as FDA's text value: none when the page shows no text, and an
/// error when BioData refuses the text, which a live read treats as a page it could not read.
pub(super) fn page_text(text: &str) -> Result<Option<DrugSafetyCommunicationText>, biodata::Error> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    crate::native_text::admit(text).map(|text| Some(text.into()))
}

#[derive(Deserialize)]
struct SeedRow {
    #[serde(flatten)]
    header: DrugSafetyCommunication,
    text: Option<Vec<String>>,
}

#[derive(Debug)]
pub(super) struct Seed {
    /// The day the seed was read from FDA.
    pub date: PartialDate,
    /// Each communication's row, its page read.
    pub items: Vec<SearchRow>,
}

/// The shipped seed, parsed on each use: about 50 rows.
pub(super) fn seed() -> Result<Seed, serde_json::Error> {
    #[derive(Deserialize)]
    struct StoredSeed {
        date: PartialDate,
        items: Vec<SeedRow>,
    }
    let StoredSeed { date, items } = serde_json::from_str(include_str!("seed.json"))?;
    // The shipped seed holds only text BioData accepts; a row it refuses is a defect in the seed.
    let items = items
        .into_iter()
        .map(|row| {
            let text = row
                .text
                .filter(|lines| !lines.is_empty())
                .map(|lines| page_text(&lines.join(" ")))
                .transpose()
                .map_err(<serde_json::Error as serde::de::Error>::custom)?;
            Ok(SearchRow {
                header: row.header,
                text,
            })
        })
        .collect::<Result<_, serde_json::Error>>()?;
    Ok(Seed { date, items })
}
