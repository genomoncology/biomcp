//! Local EMA medicine name and indication searches against the stored bundle.
use super::{Authorised, MEDICINES, NameMatches, fields, is_veterinary, map, raw};
use biomcp_fetch::{Find, KeyKind, Leg, RequestError};
use biomcp_types::{DrugHeader, DrugNameMatch};
use std::collections::HashSet;

/// Literal medicine-name candidates in native bundle order; reads never refresh the bundle.
pub fn search(
    leg: &Leg<'_>,
    query: &biomcp_types::SearchName,
) -> Result<NameMatches<DrugHeader>, RequestError> {
    search_with_indication(leg, query, None)
}

/// Literal medicine-name candidates in native bundle order, optionally narrowed to rows whose
/// indication or disease area contains `indication`.
pub fn search_with_indication(
    leg: &Leg<'_>,
    query: &biomcp_types::SearchName,
    indication: Option<&str>,
) -> Result<NameMatches<DrugHeader>, RequestError> {
    let query = query.as_str();
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Words(query))?;
    let rows = filter_indication(rows, indication);
    let NameMatches { rows, veterinary } = name_headers(&rows, query, false);
    Ok(NameMatches {
        rows: crate::Mapped {
            refusals: rows.refusals,
            value: rows.value.into_iter().map(|(header, _)| header).collect(),
            problems: rows.problems,
        },
        veterinary,
    })
}

/// Search EMA's local file when the typed name already matches a human medicine or active
/// substance exactly; returns `Ok(None)` when no human medicine matches the typed name exactly.
pub fn search_exact_name(
    leg: &Leg<'_>,
    query: &biomcp_types::SearchName,
    indication: Option<&str>,
) -> Result<Option<NameMatches<DrugHeader>>, RequestError> {
    let query = query.as_str();
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Words(query))?;
    let word_exact = rows.iter().any(|row| {
        if is_veterinary(row.record.as_str()) {
            return false;
        }
        let (brand, generic) = row_name_fields(row, query);
        brand || generic
    });
    let matched_rows = if word_exact {
        rows
    } else {
        // Fallback scan for snapshots whose older word index omitted generic fields, or names
        // that differ only by spaces or hyphens.
        let (all, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
        let exact_rows: Vec<raw::Medicine> = all
            .into_iter()
            .filter(|row| {
                if is_veterinary(row.record.as_str()) {
                    return false;
                }
                let (brand, generic) = row_name_fields(row, query);
                brand || generic
            })
            .collect();
        if exact_rows.is_empty() {
            return Ok(None);
        }
        exact_rows
    };
    let filtered = filter_indication(matched_rows, indication);
    let NameMatches { rows, veterinary } = name_headers(&filtered, query, false);
    Ok(Some(NameMatches {
        rows: crate::Mapped {
            refusals: rows.refusals,
            value: rows.value.into_iter().map(|(header, _)| header).collect(),
            problems: rows.problems,
        },
        veterinary,
    }))
}

/// Search EMA's local file for human medicines whose indication or disease area text contains
/// `indication`, in native bundle order; reads never refresh the bundle.
pub fn search_indication(
    leg: &Leg<'_>,
    indication: &str,
) -> Result<NameMatches<DrugHeader>, RequestError> {
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
    let needle = normalize_text(indication);
    let mut problems = fields(None);
    let mut veterinary = false;
    let value = rows
        .iter()
        .filter(|row| row_matches_indication(row, &needle))
        .filter_map(|row| {
            if is_veterinary(row.record.as_str()) {
                veterinary = true;
                return None;
            }
            problems.record = Some(row.record.clone());
            Some(map::header(row, &mut problems))
        })
        .collect();
    Ok(NameMatches {
        rows: crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems: problems.list,
        },
        veterinary,
    })
}

/// Resolve names from the existing local rows, including snapshots whose older word index omitted generic fields.
/// Native ID lookup remains indexed; reads never refresh or modify a stored snapshot.
/// Each match comes with its authorisation date.
pub fn search_names(leg: &Leg<'_>, query: &str) -> Result<NameMatches<Authorised>, RequestError> {
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
    Ok(name_headers(&rows, query, true))
}

fn filter_indication(rows: Vec<raw::Medicine>, indication: Option<&str>) -> Vec<raw::Medicine> {
    match indication {
        Some(indication) => {
            let needle = normalize_text(indication);
            rows.into_iter()
                .filter(|row| row_matches_indication(row, &needle))
                .collect()
        }
        None => rows,
    }
}

fn normalize_text(text: &str) -> String {
    let decoded = crate::source_text::decode_entities(text);
    let mut out = String::with_capacity(decoded.len());
    let mut space = false;
    for ch in decoded.chars() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                space = true;
            }
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}

/// Whether `text` holds `needle` as whole words, so "als" is not found inside "also". A plural
/// ending still matches: "tumour" finds "tumours".
fn has_words(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(start, found)| {
        let before = text.get(..start).unwrap_or_default();
        let after = text.get(start + found.len()..).unwrap_or_default();
        let ends = |rest: &str| !rest.starts_with(char::is_alphanumeric);
        !before.ends_with(char::is_alphanumeric)
            && (ends(after)
                || ["s", "es"]
                    .iter()
                    .any(|plural| after.strip_prefix(plural).is_some_and(ends)))
    })
}

fn row_matches_indication(row: &raw::Medicine, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    ["therapeutic_indication", "therapeutic_area_mesh"]
        .into_iter()
        .any(|field| {
            matches!(
                row.field(field),
                Some(Ok(value)) if has_words(&normalize_text(value), needle)
            )
        })
}

fn row_names(row: &raw::Medicine) -> (Option<&str>, [Option<&str>; 2]) {
    let read = |field| row.field(field).and_then(Result::ok);
    (
        read("name_of_medicine"),
        [
            read("active_substance"),
            read("international_non_proprietary_name_common_name"),
        ],
    )
}

fn row_name_fields(row: &raw::Medicine, query: &str) -> (bool, bool) {
    let (brand, generics) = row_names(row);
    let exact = |name: &str| DrugNameMatch::same_identity(name, query);
    let generic_exact = generics.into_iter().flatten().any(exact);
    let generic = generics
        .into_iter()
        .flatten()
        .any(|value| DrugNameMatch::generic_name(value, query));
    (brand.is_some_and(exact) && !generic_exact, generic)
}

/// Rule out an alias only when the local export cannot match it. Cache exact
/// identities for one fallback. Searches can also find partial word matches.
pub fn alias_may_match(
    leg: &Leg<'_>,
    name: &str,
    words: bool,
    index: &mut Option<HashSet<String>>,
) -> Result<bool, RequestError> {
    let keys = match index {
        Some(keys) => keys,
        None => index.insert(exact_names(leg)?),
    };
    if keys.contains(&DrugNameMatch::identity_key(name)) {
        return Ok(true);
    }
    Ok(words && !leg.stored_rows(&MEDICINES, Find::Words(name))?.0.is_empty())
}

fn exact_names(leg: &Leg<'_>) -> Result<HashSet<String>, RequestError> {
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
    let mut keys = HashSet::new();
    for row in &rows {
        let (brand, generics) = row_names(row);
        keys.extend(brand.map(DrugNameMatch::identity_key));
        for generic in generics.into_iter().flatten() {
            keys.insert(DrugNameMatch::identity_key(generic));
            keys.extend(DrugNameMatch::salt_form_base(generic).map(DrugNameMatch::identity_key));
        }
    }
    Ok(keys)
}

fn name_headers(
    rows: &[raw::Medicine],
    query: &str,
    only_matches: bool,
) -> NameMatches<Authorised> {
    let mut problems = fields(None);
    let mut veterinary = false;
    let value = rows
        .iter()
        .filter_map(|row| {
            let (brand, generic) = row_name_fields(row, query);
            let matched = biomcp_types::DrugNameMatch::from_fields(brand, generic);
            if only_matches && matched.is_none() {
                return None;
            }
            if is_veterinary(row.record.as_str()) {
                veterinary = true;
                return None;
            }
            problems.record = Some(row.record.clone());
            let mut header = map::header(row, &mut problems);
            header.matched_name = matched;
            let authorised = problems.optional(
                "marketing_authorisation_date",
                row.field("marketing_authorisation_date")
                    .map(|value| value.map(raw::date)),
            );
            Some((header, authorised))
        })
        .collect();
    NameMatches {
        rows: crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems: problems.list,
        },
        veterinary,
    }
}
