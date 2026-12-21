//! Purple Book reads a manually imported publisher CSV.
use super::{Check, Format, body, verify};
use biomcp_adapters::{decl::BundleReply, purple_book};
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use biomcp_test_support::wait::machine_wait;
use serde_json::{Value, json};
use std::{fs, time::Duration};

const CSV: &str = include_str!("../../../../tests/fixtures/purple-book/newer.csv");

#[expect(
    clippy::disallowed_methods,
    reason = "Import each mutated Purple Book fixture from an isolated file"
)]
fn read(text: &str) -> Check<Option<String>> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("purple-book.csv");
    fs::write(&file, text)?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Offline,
        cache: Some(temp.path().join("cache.sqlite")),
        ..Default::default()
    })?;
    let BundleReply::Manual(receipt, _) = purple_book::sync_file(&fetch, Some(&file)) else {
        return Err("missing Purple Book import receipt".into());
    };
    if receipt.is_err() {
        return Ok(None);
    }
    let leg = fetch.leg(
        &purple_book::SPEC,
        fetch.deadline(machine_wait(Duration::from_secs(30))),
    );
    let query = serde_json::from_value(json!({"query":"Eticovo","source":"purple-book"}))?;
    Ok(Some(serde_json::to_string(
        &purple_book::search(&leg, &query)?.rows,
    )?))
}

pub(super) fn purple_book() -> Check {
    let baseline = read(CSV)?.ok_or("original FDA file did not import")?;
    let actual = body::dropped(
        &Value::from(CSV),
        Format::Csv {
            delimiter: b',',
            preamble_lines: 2,
        },
        |candidate| {
            let candidate = candidate.as_str().ok_or("CSV table")?;
            Ok(read(candidate)?.is_some_and(|projected| projected == baseline))
        },
    )?;
    verify(
        "purple-book/newer.csv",
        include_str!("purple_book.txt"),
        &actual,
    )
}
