//! The kinds of name a MyChem component states: official, brand and research code.
use super::raw::Component;
use biomcp_decode::BadReply;

/// The synonyms the source types as official.
pub(super) fn official(c: &Component) -> Vec<String> {
    typed(c, crate::drug_card::official_name)
}

/// The synonyms whose ChEMBL type `kind` accepts, split into complete names.
pub(super) fn typed(c: &Component, kind: fn(Option<&str>) -> bool) -> Vec<String> {
    c.molecule_synonyms
        .as_ref()
        .into_iter()
        .flatten()
        .filter(|s| kind(s.syn_type.as_deref()))
        .filter_map(|s| s.molecule_synonym.as_deref())
        .flat_map(split)
        .map(str::to_owned)
        .collect()
}

/// Names the component types as brands: its brand name field and trade-name synonyms.
pub(super) fn brands(c: &Component) -> Vec<String> {
    let mut brands: Vec<String> = c
        .brand_name
        .iter()
        .flat_map(super::links::strings)
        .flat_map(split)
        .map(str::to_owned)
        .collect();
    brands.extend(typed(c, crate::drug_card::brand_name));
    brands
}

/// Each name once, in first-seen order, as source text.
pub(super) fn distinct(names: Vec<String>) -> Result<Box<[biodata::Text]>, BadReply> {
    let mut kept = Vec::new();
    for name in names {
        let name = crate::mapped::source_text(&name)?;
        if !kept.contains(&name) {
            kept.push(name);
        }
    }
    Ok(kept.into())
}
/// The first name a component states, in the source's own order of name fields.
pub(super) fn name(c: &Component) -> Option<&str> {
    c.name
        .as_deref()
        .or(c.pref_name.as_deref())
        .or(c.display_name.as_deref())
        .or(c.proprietaryname.as_deref())
        .or(c.nonproprietaryname.as_deref())
}
/// Split the source's synonym fields into complete names.
pub(super) fn synonyms(c: &Component) -> impl Iterator<Item = String> + '_ {
    c.synonyms
        .as_ref()
        .map(super::links::strings)
        .unwrap_or_default()
        .into_iter()
        .flat_map(split)
        .map(str::to_owned)
        .chain(
            c.molecule_synonyms
                .iter()
                .flatten()
                .filter_map(|s| s.molecule_synonym.as_deref())
                .flat_map(split)
                .map(str::to_owned),
        )
}
/// Split one synonym field into its complete names.
pub(super) fn split(value: &str) -> impl Iterator<Item = &str> {
    value
        .split('|')
        .map(str::trim)
        .filter(|name| !name.is_empty())
}
