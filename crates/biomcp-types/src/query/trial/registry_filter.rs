//! Registry syntax for a status or a site's place that no trial option names.
use crate::CtgovTrialStatus;

/// One general-text filter: a trial with any of the statuses, and one site that fits every
/// named place field. A field's several names are alternatives.
///
/// `SEARCH[Location]` holds the fields to the same site; without it, a trial with a site in
/// Cleveland, Tennessee and another in Ohio would answer for Cleveland, Ohio.
/// <https://clinicaltrials.gov/find-studies/constructing-complex-search-queries>
pub fn registry_filter(statuses: &[CtgovTrialStatus], place: &[(&str, Vec<String>)]) -> String {
    let mut filters = Vec::new();
    if !statuses.is_empty() {
        let words: Vec<_> = statuses.iter().map(|status| status.as_str()).collect();
        filters.push(format!("AREA[OverallStatus]({})", words.join(" OR ")));
    }
    if !place.is_empty() {
        let fields: Vec<_> = place
            .iter()
            .map(|(area, names)| {
                let names: Vec<_> = names
                    .iter()
                    .map(|name| format!("AREA[{area}]{}", quote(name)))
                    .collect();
                if names.len() == 1 {
                    names.concat()
                } else {
                    format!("({})", names.join(" OR "))
                }
            })
            .collect();
        filters.push(format!("SEARCH[Location]({})", fields.join(" AND ")));
    }
    filters.join(" AND ")
}

/// Whether search text is written in the registry's own syntax, `AREA[Phase]PHASE3` or
/// `SEARCH[Location](...)`. Such text names no drug. Quoted words are plain text.
/// <https://clinicaltrials.gov/find-studies/constructing-complex-search-queries>
pub fn is_registry_expression(text: &str) -> bool {
    let bare: String = text.split('"').step_by(2).collect::<Vec<_>>().join(" ");
    ["AREA[", "SEARCH["].iter().any(|operator| {
        bare.split(operator).skip(1).any(|rest| {
            rest.split_once(']').is_some_and(|(field, _)| {
                !field.is_empty() && field.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
        })
    })
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}
