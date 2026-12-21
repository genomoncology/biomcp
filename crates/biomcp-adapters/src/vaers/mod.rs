//! Explicit CDC WONDER summaries; no report retrieval or vaccine-name bridge.
mod raw;
mod xml_tree;

/// Turn a saved CDC WONDER VAERS reply (`/controller/datarequest/D8`) into its BioData table,
/// with no network. CDC labels the XML as Latin-1, so a body that is not UTF-8 is read as
/// Latin-1, as BioMCP's live read does. BioMCP reads the table the same way before it pages it.
pub fn to_table(reply: &[u8]) -> Result<biodata::VaersTable, crate::ConvertError> {
    let text: std::borrow::Cow<'_, [u8]> = match std::str::from_utf8(reply) {
        Ok(_) => reply.into(),
        Err(_) => reply
            .iter()
            .map(|&byte| char::from(byte))
            .collect::<String>()
            .into_bytes()
            .into(),
    };
    Ok(raw::table(crate::convert::xml(&text)?)?)
}

fetch! {
use biomcp_fetch::Input;
mod encoding;
use biomcp_fetch::{Arg, BadReply, Freshness, KeyUse, Leg, SourceSpec, Terms};
use biomcp_types::{Source, Use, VaersSection, VaersSummary};
use std::time::Duration;
/// Registry-owned restricted statistical use only; no re-identification.
/// This compatibility setting applies only to CDC WONDER.
/// A COVID-19 symptom table took 18 s to over 20 s live on 2026-11-13, so a VAERS command gets
/// 60 s rather than the 20 s default (sdlc/tickets/0909-slow-sources-get-their-own-command-budget.md).
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: Some("Wget/1.21.4"),
    source: Source::Vaers,
    base: "https://wonder.cdc.gov",
    terms: Terms {
        name: "CDC WONDER data use restrictions",
        url: "https://wonder.cdc.gov/datause.html",
        usage: Use::Attribution,
    },
    quota: &crate::quotas::WONDER,
    key: KeyUse::None,
    deadline: Duration::from_secs(60),
    command_budget: Some(Duration::from_secs(60)),
};
/// WONDER's 429 names no Retry-After header; its body asks for 15 seconds between consecutive
/// requests, and a request 15 seconds after the last accepted one succeeded live (j41108,
/// sdlc/tickets/0917-vaers-rate-limit-says-when-to-retry.md).
const WONDER_SPACING: Duration = Duration::from_secs(15);
const TEMPLATE: &str = include_str!("request.xml");
/// Read exactly one requested table through checked shared cache admission.
pub fn read(
    leg: &Leg<'_>,
    vaccine: &str,
    section: VaersSection,
) -> Result<VaersSummary, biomcp_fetch::RequestError> {
    let xml = TEMPLATE
        .replace(
            "<name>F_D8.V14</name><value>MMR</value>",
            &format!("<name>F_D8.V14</name><value>{vaccine}</value>"),
        )
        .replace(
            "<name>B_1</name><value>D8.V13-level2</value>",
            &format!("<name>B_1</name><value>{}</value>", section.code()),
        );
    let endpoint = SPEC
        .post_form("/controller/datarequest/D8")
        .throttle_retry(WONDER_SPACING)
        .fresh(Freshness::Days(1));
    let (reply, _) = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("request_xml", Arg::Text(&xml)),
                ("accept_datause_restrictions", Arg::Text("true")),
            ]),
            biomcp_fetch::Read::<raw::Native>::xml().check(&|v| {
                if v.0
                    .vaccine
                    .get("code")
                    .is_some_and(|c| c.as_ref() == vaccine)
                    && v.0
                        .grouping
                        .get("code")
                        .is_some_and(|c| c.as_ref() == section.code())
                {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?;
    Ok(VaersSummary {
        table: reply.0,
        interpretation: INTERPRETATION.into(),
    })
}

/// BioMCP's reviewed reading boundary for every VAERS table.
const INTERPRETATION: &str = "Counts are VAERS reports, not people. Reports do not show that a vaccine caused an event and \
    cannot measure risk or compare vaccine safety. A report may mention several symptoms and several \
    vaccines. Each table retains its own source total and percentages.";

/// Small read-only publisher probe; never an export or synchronization.
pub(crate) const HEALTH_PATH: &str = "/datause.html";

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
