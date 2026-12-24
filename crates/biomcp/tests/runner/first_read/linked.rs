//! A disease MONDO links to two Orphanet records, one of which fails or holds nothing (1665).
use crate::runner::{response_cases, transcript};
use libtest_mimic::Trial;
use serde_json::{Value, json};

const FAILED: &str = "Orphanet's pages for ORPHANET:284963 could not be read, so they are not in this reply; next reads them again.";

const EMPTY: &str = "Orphanet has no prevalence, onset or inheritance for ORPHANET:999998, so this reply has nothing from it.";

/// A stored copy that lacks one linked record says so, as the pages do.
pub(super) fn stored() -> Trial {
    transcript::trial(
        "disease-orphadata/one-linked-record-is-not-in-the-stored-copy",
        || {
            response_cases::checked_steps(
                "disease/orphadata-synthetic",
                |_, recording| {
                    if let Some(linked) = recording
                        .pointer_mut("/exchanges/0/body/value/mondo/xrefs/orphanet")
                        .and_then(Value::as_array_mut)
                    {
                        linked.push(json!("999998"));
                    }
                },
                json!([
                    {
                        "run": ["sync", "orphadata"],
                        "expect": {"/status": "complete"}
                    },
                    {
                        "run": ["get", "disease", "MONDO:0016512", "prevalence"],
                        "expect": {
                            "/status": "complete",
                            "/result/items": {"count": 1},
                            "/result/items/0/id": "Orphanet:2322",
                            "/sources/1/notices/*/message": {"includes": EMPTY}
                        }
                    }
                ]),
            )
            .map(|_| ())
            .map_err(Into::into)
        },
    )
}

pub(super) fn trial() -> Trial {
    transcript::trial(
        "disease-orphadata/one-linked-record-fails-the-other-answers",
        || {
            response_cases::checked_steps(
                "disease/prevalence-one-disorder",
                |_, recording| {
                    let fails = recording
                        .get("url")
                        .and_then(Value::as_str)
                        .is_some_and(|url| url.ends_with("/rd-natural_history/orphacodes/284963"));
                    if fails && let Some(exchange) = recording.pointer_mut("/exchanges/0") {
                        exchange["status"] = json!(500);
                        exchange["body"] = json!({"kind": "json", "value": {}});
                    }
                },
                json!([{
                    "run": ["get", "disease", "Marfan syndrome", "prevalence"],
                    "mcp": ["get", "disease", "Marfan syndrome", "prevalence"],
                    "expect": {
                        "/status": "partial",
                        "/incomplete/0/at": "/result/items",
                        "/incomplete/0/source": "orphadata",
                        "/result/items": {"count": 1},
                        "/result/items/0/id": "Orphanet:558",
                        "/sources/2/notices/*/message": {"includes": FAILED},
                        "/next/0/args/2": "Orphanet:284963"
                    }
                }]),
            )
            .map(|_| ())
            .map_err(Into::into)
        },
    )
}
