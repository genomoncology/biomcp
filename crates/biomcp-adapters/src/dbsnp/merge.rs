//! The current rsID dbSNP gives an rsID it merged into another, such as rs4134713 into
//! rs1801133, from its own merge history through E-utilities.
//! <https://www.ncbi.nlm.nih.gov/books/NBK25499/>
use crate::quotas;
use biodata::RsId;
use biomcp_fetch::{
    Arg, BadReply, Credential, Endpoint, Freshness, Input, KeyPlace, KeyUse, Leg, Read, Reply,
    RequestError, SecretName, SourceSpec,
};
use biomcp_types::Source;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::Duration;
/// dbSNP shares the existing NCBI quota and optional user key.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NCBI website and data usage policies",
        url: "https://www.ncbi.nlm.nih.gov/home/about/policies/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Dbsnp,
    base: "https://eutils.ncbi.nlm.nih.gov/entrez/eutils",
    key: KeyUse::Optional(Credential {
        tier: biomcp_types::KeyTier::Fallback,
        secret: SecretName::NcbiApiKey,
        place: KeyPlace::Query("api_key"),
    }),
    quota: &quotas::NCBI,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const SUMMARY: Endpoint = SPEC.get("/esummary.fcgi").fresh(Freshness::Days(1));

#[derive(Deserialize)]
struct Summary {
    result: Option<SummaryResult>,
    /// E-utilities' own message list when it reads none of the requested IDs, such as an
    /// rsID number dbSNP never issued.
    esummaryresult: Option<Vec<String>>,
}
#[derive(Deserialize)]
struct SummaryResult {
    // E-utilities always lists the requested IDs it found, an empty list when none.
    uids: Vec<String>,
    #[serde(flatten)]
    records: BTreeMap<String, serde_json::Value>,
}
impl Reply for Summary {
    fn check(&self) -> Result<(), BadReply> {
        // A reply with neither a result nor E-utilities' message list is not an answer.
        match (&self.result, &self.esummaryresult) {
            (Some(result), _) if result.uids.len() <= 1 => Ok(()),
            (None, Some(_)) => Ok(()),
            _ => Err(BadReply),
        }
    }
}

/// The rsID dbSNP now files `id` under, when it merged `id` into another; `None` when dbSNP
/// holds `id` as its own record or does not know it.
pub fn merged_into(leg: &Leg<'_>, id: &RsId) -> Result<Option<RsId>, RequestError> {
    let number = id.to_string();
    let number = number
        .get(2..)
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| biomcp_fetch::bad_reply(Source::Dbsnp, None))?
        .to_owned();
    let reply = leg.call(
        &SUMMARY,
        Input::Params(&[
            ("db", Arg::Text("snp")),
            ("id", Arg::Text(&number)),
            ("retmode", Arg::Text("json")),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Summary>::json(),
    )?;
    let Some(result) = reply.value.result else {
        return Ok(None);
    };
    let Some(record) = result.uids.first().and_then(|uid| result.records.get(uid)) else {
        return Ok(None);
    };
    // A record that dbSNP holds under its own number, or does not know, names no other rsID.
    let current = match record.get("snp_id") {
        Some(serde_json::Value::Number(value)) => value.as_u64(),
        _ => None,
    };
    let Some(current) = current.filter(|current| current.to_string() != number) else {
        return Ok(None);
    };
    format!("rs{current}")
        .parse()
        .map(Some)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Dbsnp, Some(200)))
}
