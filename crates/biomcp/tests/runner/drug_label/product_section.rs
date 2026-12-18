//! Replays for multi-product label section checks when the carrying search fails or when a
//! generic label is newer than the carrying FDA reference product (1578).
use crate::runner::{response_cases, transcript};
use libtest_mimic::Trial;
use serde_json::{Value, json};

const EFUDEX: &str = "35de1c1c-bef5-46c5-b6f8-ea032147411c";
const TOLAK: &str = "59de2709-00b8-4f0a-867c-f0dfeb947192";
const FAVLYXA: &str = "1daf714b-704c-4bcc-b6e0-6f0eb2bfe66b";
const GENERIC: &str = "6b34cbf2-66f9-48a4-b41f-deb84ba8e8c4";
const CARRYING_NOTICE: &str = "Another FDA reference product under this name carries a boxed_warning section: FAVLYXA (INTRAVENOUS, set 1daf714b-704c-4bcc-b6e0-6f0eb2bfe66b).";
const MULTIPLE_CARRYING_NOTICE: &str = "Other FDA reference products under this name carry a boxed_warning section: TOLAK (TOPICAL, set 59de2709-00b8-4f0a-867c-f0dfeb947192); FAVLYXA (INTRAVENOUS, set 1daf714b-704c-4bcc-b6e0-6f0eb2bfe66b).";
const UNCHECKED_NOTICE: &str = "Could not check whether the other FDA reference products under this name carry a boxed_warning section.";
const FAILED_HINT: &str = "Efudex's label (set 35de1c1c-bef5-46c5-b6f8-ea032147411c, version 20) has no boxed_warning section; sections lists the sections it has, and label_section (--label-section on the command line) reads one; could not check whether the 40 other labels under this name carry a boxed_warning section";

const ARGS: [&str; 8] = [
    "get",
    "drug",
    "fluorouracil",
    "label",
    "--source",
    "openfda-label",
    "--label-section",
    "boxed_warning",
];

pub(super) fn trials() -> impl Iterator<Item = Trial> {
    [
        (
            "drug-name-get/label-product-section-failed",
            failed_check as fn() -> Result<(), Box<dyn std::error::Error>>,
        ),
        (
            "drug-name-get/label-product-section-reference-first",
            reference_first,
        ),
        (
            "drug-name-get/label-product-section-multiple-references",
            multiple_references,
        ),
    ]
    .into_iter()
    .map(|(name, run)| transcript::trial(name, move || run().map_err(Into::into)))
}

/// When the check of other products fails, the notice says they were not checked and never implies
/// that no product has the section.
fn failed_check() -> Result<(), Box<dyn std::error::Error>> {
    let out = response_cases::checked_steps(
        "drug/label-product-section",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if url.contains("_exists_%3Aboxed_warning")
                && url.contains("fluorouracil")
                && let Some(exchange) = recording.pointer_mut("/exchanges/0")
            {
                exchange["status"] = json!(503);
                exchange["body"] = json!({
                    "kind": "json",
                    "value": { "error": { "message": "service unavailable" } }
                });
            }
        },
        json!([{
            "run": ARGS,
            "mcp": ARGS,
            "expect": {
                "/status": "partial",
                "/incomplete/0/at": "/result/identity/name_resolution/reason",
                "/incomplete/1/at": "/result/label",
                "/result/identity/id": EFUDEX,
                "/result/label/state": "empty",
                "/sources/0/notices/*/message": {
                    "includes": UNCHECKED_NOTICE
                },
                "/result/hint": FAILED_HINT
            }
        }]),
    )?;
    let text = out.to_string();
    if text.contains("none of the") {
        return Err(format!("failed check implied no product has the warning: {text}").into());
    }
    Ok(())
}

/// Even when a generic label has a newer effective date than FAVLYXA, FAVLYXA's read command still
/// comes first in `next`.
fn reference_first() -> Result<(), Box<dyn std::error::Error>> {
    response_cases::checked_steps(
        "drug/label-product-section",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if url.contains("_exists_%3Aboxed_warning")
                && url.contains("fluorouracil")
                && let Some(rows) = recording
                    .pointer_mut("/exchanges/0/body/value/results")
                    .and_then(Value::as_array_mut)
            {
                for row in rows {
                    if row.get("set_id").and_then(Value::as_str) == Some(GENERIC) {
                        row["effective_time"] = json!("20261215");
                    }
                }
            }
        },
        json!([{
            "run": ARGS,
            "mcp": ARGS,
            "expect": {
                "/status": "partial",
                "/result/identity/id": EFUDEX,
                "/sources/0/notices/*/message": {
                    "includes": CARRYING_NOTICE
                },
                "/next/0/args/2": FAVLYXA
            }
        }]),
    )?;
    Ok(())
}

/// When several named FDA reference products carry the section, the notice names each with route
/// and set ID in application-number order and puts all of them first in `next`.
fn multiple_references() -> Result<(), Box<dyn std::error::Error>> {
    response_cases::checked_steps(
        "drug/label-product-section",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if url.contains("_exists_%3Aboxed_warning")
                && url.contains("fluorouracil")
                && let Some(body) = recording.pointer_mut("/exchanges/0/body/value")
                && let Some(rows) = body.get_mut("results").and_then(Value::as_array_mut)
            {
                rows.push(json!({
                    "id": "59de2709-00b8-4f0a-867c-f0dfeb947192",
                    "set_id": TOLAK,
                    "version": "1",
                    "effective_time": "20220906",
                    "openfda": {
                        "application_number": ["NDA022259"],
                        "brand_name": ["TOLAK"],
                        "generic_name": ["FLUOROURACIL"],
                        "is_original_packager": [true],
                        "route": ["TOPICAL"],
                        "spl_set_id": [TOLAK]
                    }
                }));
                let total = rows.len();
                if let Some(meta_total) = body.pointer_mut("/meta/results/total") {
                    *meta_total = json!(total);
                }
            }
        },
        json!([{
            "run": ARGS,
            "mcp": ARGS,
            "expect": {
                "/status": "partial",
                "/result/identity/id": EFUDEX,
                "/sources/0/notices/*/message": {
                    "includes": MULTIPLE_CARRYING_NOTICE
                },
                "/next/0/args/2": TOLAK,
                "/next/1/args/2": FAVLYXA
            }
        }]),
    )?;
    Ok(())
}
