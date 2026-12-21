//! Search and recommendation row schemas leave out the fields only citation-list rows fill, and
//! each left-out name is still a field of the shared row, so a rename cannot bring one back.
use biomcp_types::{ArticleItem, ArticlePage, ArticleRecommendations};
use serde_json::{Map, Value};

const EDGE_ONLY: [&str; 5] = [
    "intents",
    "influential",
    "unlisted_intents",
    "contexts",
    "context_license",
];

fn schema(value: schemars::Schema) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

fn properties<'a>(schema: &'a Value, at: &str) -> Result<&'a Map<String, Value>, String> {
    schema
        .pointer(at)
        .and_then(|row| row.get("properties"))
        .and_then(Value::as_object)
        .ok_or_else(|| format!("no row properties at {at}"))
}

pub(super) fn rows_offer_only_filled_fields() -> Result<(), String> {
    let item = schema(schemars::schema_for!(ArticleItem))?;
    let shared = properties(&item, "")?;
    for name in EDGE_ONLY.iter().chain(&["counts"]) {
        if !shared.contains_key(*name) {
            return Err(format!(
                "the shared row has no field {name}; update the excluded names"
            ));
        }
    }
    let page = schema(schemars::schema_for!(ArticlePage))?;
    let search = properties(&page, "/$defs/ArticleSearchRow")?;
    let recommendations = schema(schemars::schema_for!(ArticleRecommendations))?;
    let recommended = properties(&recommendations, "/$defs/ArticleRecommendationRow")?;
    if !search.contains_key("counts") {
        return Err("search rows lost counts, which citation ordering fills".into());
    }
    for name in EDGE_ONLY {
        if search.contains_key(name) {
            return Err(format!(
                "search rows offer {name}, which only citation-list rows fill"
            ));
        }
    }
    for name in EDGE_ONLY.iter().chain(&["counts"]) {
        if recommended.contains_key(*name) {
            return Err(format!(
                "recommendation rows offer {name}, which they never fill"
            ));
        }
    }
    Ok(())
}
