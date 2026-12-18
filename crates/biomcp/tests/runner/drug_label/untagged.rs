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
    cases
        .into_iter()
        .map(|(name, change, named)| {
            transcript::trial(name, move || keeps_copy(change, named).map_err(Into::into))
        })
        .chain([
            transcript::trial("drug-name-get/untagged-label-shared-brand", || {
                shared_brand().map_err(Into::into)
            }),
            transcript::trial("drug-name-get/shared-label-overrides-text-name", || {
                shared_overrides_text_name().map_err(Into::into)
            }),
            transcript::trial("drug-name-get/shared-label-packaging-unavailable", || {
                shared_packaging_unavailable().map_err(Into::into)
            }),
        ])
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

/// An untagged original packager's label that DailyMed lists under two brands names the asked
/// brand and discloses the other brand.
fn shared_brand() -> Result<(), Box<dyn std::error::Error>> {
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
    response_cases::checked_steps(
        "drug/label-untagged-maker",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if url.ends_with(&format!("/{MAKER}/packaging.json"))
                && let Some(products) = recording
                    .pointer_mut("/exchanges/0/body/value/data/products")
                    .and_then(Value::as_array_mut)
            {
                products.insert(
                    0,
                    json!({
                        "product_name": "OTHERBRAND",
                        "product_code": "0169-9999"
                    }),
                );
            }
        },
        json!([{
            "run": args, "mcp": args,
            "expect": {
                "/status": "complete",
                "/result/identity/id": MAKER,
                "/result/identity/name": "WEGOVY",
                "/sources/0/notices/*/message": {
                    "includes": "This label also covers OTHERBRAND, which DailyMed lists under this set."
                }
            }
        }]),
    )?;
    Ok(())
}

const RYBELSUS_SET: &str = "27f15fac-7d98-4114-a2ec-92494a91da98";

/// Even when openFDA's own display panel lets `text_name` extract the other brand, DailyMed's
/// published product list still names the brand the user asked for.
fn shared_overrides_text_name() -> Result<(), Box<dyn std::error::Error>> {
    let args = [
        "get",
        "drug",
        "Rybelsus",
        "label",
        "--source",
        "openfda-label",
        "--label-section",
        "indications_and_usage",
    ];
    response_cases::checked_steps(
        "drug/label-shared-brand",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if url.contains(&format!("set_id%3A%22{RYBELSUS_SET}%22"))
                && let Some(panel) = recording.pointer_mut(
                    "/exchanges/0/body/value/results/0/package_label_principal_display_panel",
                )
            {
                *panel = json!(["OZEMPIC ® (semaglutide) Tablets"]);
            }
        },
        json!([{
            "run": args, "mcp": args,
            "expect": {
                "/status": "complete",
                "/result/identity/id": RYBELSUS_SET,
                "/result/identity/name": "RYBELSUS",
                "/sources/0/notices/*/message": {
                    "includes": "This label also covers OZEMPIC, which DailyMed lists under this set."
                }
            }
        }]),
    )?;
    Ok(())
}

/// When DailyMed's packaging endpoint fails, the recovered label still opens and discloses that
/// DailyMed product names could not be read.
fn shared_packaging_unavailable() -> Result<(), Box<dyn std::error::Error>> {
    let args = [
        "get",
        "drug",
        "Rybelsus",
        "label",
        "--source",
        "openfda-label",
        "--label-section",
        "indications_and_usage",
    ];
    response_cases::checked_steps(
        "drug/label-shared-brand",
        |_, recording| {
            let url = recording
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if url.ends_with(&format!("/{RYBELSUS_SET}/packaging.json"))
                && let Some(exchange) = recording.pointer_mut("/exchanges/0")
            {
                exchange["status"] = json!(404);
                exchange["body"] = json!({"kind": "text", "value": "not found"});
            }
        },
        json!([{
            "run": args, "mcp": args,
            "expect": {
                "/status": "complete",
                "/result/identity/id": RYBELSUS_SET,
                "/result/identity/name": "OZEMPIC",
                "/sources/0/notices/*/message": {
                    "includes": "DailyMed product names could not be read for this set."
                }
            }
        }]),
    )?;
    Ok(())
}
