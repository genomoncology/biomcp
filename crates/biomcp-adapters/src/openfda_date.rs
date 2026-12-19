//! Recover an openFDA publisher dataset date when a search returns no matches (1581).
use biodata::PartialDate;
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Input, Leg, Read};
use serde::Deserialize;

#[derive(Deserialize)]
struct MetaEnvelope {
    meta: Option<MetaDate>,
}

#[derive(Deserialize)]
struct MetaDate {
    last_updated: Option<crate::source_date::InputDate>,
}

#[derive(Debug, Deserialize)]
struct ProbeRow {}
impl crate::openfda::Item for ProbeRow {}

fn publisher_text(date: &biodata::PublisherDate) -> String {
    match date {
        biodata::PublisherDate::Date(date) => date.to_string(),
        biodata::PublisherDate::SourceText(text) => text.to_string(),
    }
}

/// Ensure an empty openFDA search states how current its dataset is.
///
/// Order:
/// 1. A dataset date already retained on this leg.
/// 2. The newest fresh cached HTTP 200 reply for this endpoint (unless `--fresh`).
/// 3. One small non-retrying `limit=1` request to the same endpoint (cached for one day).
/// 4. Otherwise, disclose that the publisher dataset date is unknown.
pub(crate) fn ensure_empty(leg: &Leg<'_>, endpoint: &Endpoint) -> Option<PartialDate> {
    if let Some(date) = leg.retained_data_date() {
        return biodata::PublisherDate::from_text(&date).date();
    }
    if let Some(date) = leg
        .latest_cached_json::<MetaEnvelope>(endpoint)
        .and_then(|parsed| parsed.meta)
        .and_then(|meta| meta.last_updated)
    {
        let text = publisher_text(date.value());
        leg.data_date(&text);
        return date.value().date();
    }
    let probe = endpoint.clone().fresh(Freshness::Days(1));
    if let Some((crate::openfda::Envelope::Page { meta, .. }, _)) = leg.probe_data_date(
        &probe,
        Input::Params(&[("limit", Arg::Num(1))]),
        Read::<crate::openfda::Envelope<ProbeRow>>::json().check(&|reply| match reply {
            crate::openfda::Envelope::Page { meta, .. }
                if meta.results.skip != 0 || meta.results.limit != 1 =>
            {
                Err(BadReply)
            }
            _ => Ok(()),
        }),
    ) {
        return meta.last_updated();
    }
    leg.unknown_data_date();
    None
}
