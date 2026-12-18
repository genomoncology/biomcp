//! Replays where openFDA holds an untagged label naming the brand, but nothing published
//! confirms it as the original packager's (1568).
use crate::runner::{response_cases, transcript};
use libtest_mimic::Trial;
use serde_json::{Value, json};

const MAKER: &str = "ee06186f-2aa3-4990-a760-757579d8f77b";
const COPY: &str = "f5e548d0-cc79-4c34-a3f5-e20a5b8b6564";
const NEWER: &str = "openFDA holds newer labels that name this brand but carry no name tags, and none was confirmed as the original packager's for NDA215256: set ee06186f-2aa3-4990-a760-757579d8f77b (effective 2026-06-18).";
const NONE: &str = "No original packager's label for NDA215256 could be confirmed.";
const KEPT: &str = "This label is a repackager's copy. Its effective date is 2024-04-23.";

/// Changes one recorded reply, given its URL.
type Change = fn(&str, &mut Value);

pub(super) fn trials() -> impl Iterator<Item = Trial> {
    let cases: [(&str, Change, bool); 3] = [
        ("drug-name-get/untagged-label-unconfirmed", unlisted, true),
        (
            "drug-name-get/untagged-label-other-company",
            other_company,
            true,
        ),
        (
            "drug-name-get/untagged-label-mentions-brand",
            mentions,
            false,
        ),
    ];
    cases.into_iter().map(|(name, change, named)| {
        transcript::trial(name, move || keeps_copy(change, named).map_err(Into::into))
    })
}

/// DailyMed does not list the untagged set under the copies' application.
fn unlisted(url: &str, reply: &mut Value) {
    if url.contains("spls.json?application_number=")
        && let Some(rows) = reply.get_mut("data").and_then(Value::as_array_mut)
    {
        rows.retain(|row| row.get("setid").and_then(Value::as_str) != Some(MAKER));
        let left = rows.len();
        if let Some(total) = reply.pointer_mut("/metadata/total_elements") {
            *total = json!(left);
        }
    }
}

/// DailyMed publishes the untagged set's products under another firm's labeler code.
fn other_company(url: &str, reply: &mut Value) {
    if url.ends_with("/packaging.json")
        && let Some(products) = reply
            .pointer_mut("/data/products")
            .and_then(Value::as_array_mut)
    {
        for product in products {
            if let Some(code) = product.get_mut("product_code") {
                *code = json!("99999-001");
            }
        }
    }
}

/// The untagged label is another product's, whose data mentions the brand later.
fn mentions(url: &str, reply: &mut Value) {
    if url.contains("search=spl_product_data_elements")
        && let Some(data) = reply.pointer_mut("/results/0/spl_product_data_elements")
    {
        *data = json!(["Synthetic Pen Case for use with WEGOVY semaglutide"]);
    }
}

fn keeps_copy(change: Change, named: bool) -> Result<(), Box<dyn std::error::Error>> {
    let args = [
        "get",
        "drug",
        "Wegovy",
        "label",
        "--source",
        "openfda-label",
        "--label-section",
        "recent_major_changes",
    ];
    let notices = if named {
        vec![NONE, KEPT, NEWER]
    } else {
        vec![NONE, KEPT]
    };
    let out = response_cases::checked_steps(
        "drug/label-untagged-maker",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if let Some(reply) = recording.pointer_mut("/exchanges/0/body/value") {
                change(&url, reply);
            }
        },
        json!([{
            "run": args, "mcp": args,
            "expect": {
                "/status": "partial",
                "/result/identity/id": COPY,
                "/result/identity/version": "6",
                "/sources/0/notices/*/message": {"includes_all_of": notices}
            }
        }]),
    )?;
    let text = out.to_string();
    // A read that failed would keep the copy too, and prove nothing about the confirmation.
    if text.contains("Could not search") || text.contains("DailyMed could not be read") {
        return Err(format!("a lookup did not answer: {text}").into());
    }
    if !named && text.contains(MAKER) {
        return Err("a label that only mentions the brand was named".into());
    }
    Ok(())
}
