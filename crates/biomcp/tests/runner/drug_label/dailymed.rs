//! Play the public DailyMed set listings through the same local proxy as openFDA.
//! The four response bodies are untouched captures from pm job j52670.
use super::Stub;

pub(super) const HOST: &str = "dailymed.nlm.nih.gov";
pub(super) const OPENFDA: &str = "api.fda.gov";

pub(super) fn set(request: &str) -> Option<&str> {
    request
        .split_ascii_whitespace()
        .nth(1)?
        .strip_prefix("/dailymed/services/v2/spls.json?setid=")
}

pub(super) fn reply(request: &str) -> Option<Result<String, String>> {
    let id = set(request)?;
    Some(crate::runner::launch::fixture_text(&format!(
        "fixtures/drug/dailymed/{id}.json"
    )))
}

pub(super) fn openfda_reads(stub: Stub) -> Result<usize, String> {
    Ok(stub
        .finish()?
        .iter()
        .filter(|(_, request)| request.starts_with("GET /drug/label.json?"))
        .count())
}
