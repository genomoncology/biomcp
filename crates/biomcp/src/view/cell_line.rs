//! Cell line replies carry complete species and disease lists; human text shows the first three.
use biomcp_types::{CellLineCard, CellLineFilteredPage, CellLinePage, ResponseBody};
use serde_json::Value;

const SHOWN: usize = 3;

/// A copy of a cell line reply whose identity lists show at most three rows each, followed
/// by a count of the rows left out. Other replies are not copied.
pub(super) fn capped(identity: &str, value: &Value) -> Option<Value> {
    if ![
        CellLinePage::SCHEMA,
        CellLineFilteredPage::SCHEMA,
        CellLineCard::SCHEMA,
    ]
    .contains(&identity)
    {
        return None;
    }
    let mut value = value.clone();
    let result = value.get_mut("result")?;
    if let Some(header) = result.get_mut("header") {
        cap(header);
    }
    for key in ["items", "candidates"] {
        if let Some(Value::Array(headers)) = result.get_mut(key) {
            headers.iter_mut().for_each(cap);
        }
    }
    Some(value)
}

fn cap(header: &mut Value) {
    for key in ["species", "diseases"] {
        if let Some(Value::Array(rows)) = header.get_mut(key)
            && rows.len() > SHOWN
        {
            let left = rows.len() - SHOWN;
            rows.truncate(SHOWN);
            rows.push(Value::String(format!(
                "{left} more in the JSON reply and the identity section"
            )));
        }
    }
}
