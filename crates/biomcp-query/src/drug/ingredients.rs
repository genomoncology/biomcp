//! Establish a typed drug name's active-ingredient set from MyChem's phrase page so combination
//! products expand only to names for the same set of active ingredients, never to one ingredient.
use super::resolve::{
    adds_ingredient, as_records_name, listed, molecules, named_parts, split, unbracketed, unjoined,
};
use biodata::Text;
use biomcp_adapters::mychem::NamePage;
use biomcp_types::{DrugCard, DrugNameMatch, Problem, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Leading or trailing route words in FDA generic/nonproprietary names (for example,
/// "oral semaglutide" or "fluticasone propionate nasal spray").
const ROUTE_WORDS: &[&str] = &[
    "buccal",
    "cutaneous",
    "epidural",
    "inhalation",
    "injectable",
    "intraarticular",
    "intradermal",
    "intramuscular",
    "intranasal",
    "intraocular",
    "intrathecal",
    "intravenous",
    "intravesical",
    "intravitreal",
    "nasal",
    "ophthalmic",
    "oral",
    "oromucosal",
    "otic",
    "parenteral",
    "percutaneous",
    "rectal",
    "subcutaneous",
    "sublingual",
    "topical",
    "transdermal",
    "transmucosal",
    "urethral",
    "vaginal",
];

/// Trailing dosage-form words in FDA generic/nonproprietary names (for example,
/// "Ibuprofen Tablets, coated" or "naproxen sodium tablet").
const FORM_WORDS: &[&str] = &[
    "aerosol",
    "caplet",
    "caplets",
    "capsule",
    "capsules",
    "chew",
    "chews",
    "concentrate",
    "cream",
    "drops",
    "elixir",
    "emulsion",
    "enema",
    "film",
    "foam",
    "gel",
    "gelcap",
    "gelcaps",
    "granules",
    "implant",
    "inhaler",
    "injection",
    "kit",
    "liniment",
    "liquid",
    "lotion",
    "lozenge",
    "lozenges",
    "mist",
    "ointment",
    "paste",
    "patch",
    "pellet",
    "pellets",
    "powder",
    "rinse",
    "shampoo",
    "softgel",
    "softgels",
    "solution",
    "spray",
    "suppositories",
    "suppository",
    "suspension",
    "swab",
    "syrup",
    "tablet",
    "tablets",
    "tincture",
    "troche",
    "wafer",
    "wafers",
    "wash",
];

/// Trailing dosage-form modifiers in FDA generic/nonproprietary names (for example,
/// "coated", "film coated", "extended-release", "orally disintegrating").
const FORM_MODIFIERS: &[&str] = &[
    "biphasic",
    "chewable",
    "coated",
    "controlled",
    "delayed",
    "disintegrating",
    "dispersible",
    "effervescent",
    "enteric",
    "extended",
    "filled",
    "gelatin",
    "immediate",
    "liposomal",
    "lyophilized",
    "metered",
    "micronized",
    "modified",
    "multilayer",
    "orally",
    "prefilled",
    "release",
    "sustained",
    "timed",
    "uncoated",
];

/// What drug-name resolution established about a typed name's active-ingredient set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum IngredientScope {
    /// No name source answered (for example, a replay without name-source recordings).
    #[default]
    Unknown,
    /// Established as a single active ingredient.
    Single,
    /// Established as a combination of two or more active ingredients (sorted molecule names).
    Combination(Vec<String>),
    /// Active-ingredient set could not be established (multiple products with different
    /// active ingredients, ambiguous structures, or unfound name).
    Unestablished,
}

impl IngredientScope {
    /// Combine two resolved scopes across a multi-name search.
    pub(crate) fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::Unknown, s) | (s, Self::Unknown) => s,
            (Self::Single, Self::Single) => Self::Single,
            (Self::Combination(a), Self::Combination(b)) if a == b => Self::Combination(a),
            _ => Self::Unestablished,
        }
    }

    /// Format a combination's ingredients for a concise disclosure.
    pub(crate) fn combination_label(ingredients: &[String]) -> String {
        if ingredients.is_empty() {
            "combination product".into()
        } else {
            format!("combination of {}", listed(ingredients))
        }
    }
}

/// What MyChem's phrase page establishes about the active-ingredient set of a typed name.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PageIngredients {
    /// Established as a single active ingredient.
    Single,
    /// Established as a combination of two or more active ingredients, with all product names
    /// stated on the page for that exact ingredient set.
    Combination {
        ingredients: Vec<String>,
        names: Vec<Text>,
    },
    /// Products sold under this name list different active-ingredient sets (e.g. Robitussin).
    MultipleSets,
    /// Product rows did not establish an ingredient set; normal single-structure lookup decides.
    Unstated,
}

/// Classify a typed name's active-ingredient set from MyChem's phrase page before opening any
/// single-ingredient drug record.
pub(super) fn classify(
    page: &NamePage,
    input: &Text,
    problems: &mut Vec<Problem>,
) -> PageIngredients {
    let typed = input.as_str();
    if page.named() && named_parts(split(typed)).is_none() {
        return PageIngredients::Single;
    }
    let short_abbrs = abbreviations(page.products());
    let records = page.record_names();
    let parsed: Vec<(&str, &str, Vec<String>)> = page
        .products()
        .iter()
        .filter_map(|(brand, generic)| {
            let set = ingredient_set(generic, records, &short_abbrs);
            (!set.is_empty()).then_some((brand.as_str(), generic.as_str(), set))
        })
        .collect();

    if let Some(found) = by_brand(&parsed, page, input, problems) {
        return found;
    }
    if let Some(typed_set) = named_parts(split(typed)) {
        let typed_set = as_records_name(typed_set, records, &short_abbrs);
        let matching: Vec<_> = parsed
            .iter()
            .filter(|(_, _, set)| *set == typed_set)
            .collect();
        let names = product_names(input, &matching, problems);
        return PageIngredients::Combination {
            ingredients: typed_set,
            names,
        };
    }
    if let Some(found) = by_component_of(page.component_of(), input) {
        return found;
    }
    PageIngredients::Unstated
}

/// Classify a fallback openFDA label card as single-ingredient or combination.
pub(super) fn card_scope(card: &DrugCard) -> IngredientScope {
    let multi = card
        .header
        .name
        .iter()
        .chain(card.alternate_names.iter())
        .find_map(|name| named_parts(split(name.as_str())));
    match multi {
        Some(ingredients) => IngredientScope::Combination(ingredients),
        None => IngredientScope::Single,
    }
}

fn by_brand(
    parsed: &[(&str, &str, Vec<String>)],
    page: &NamePage,
    input: &Text,
    problems: &mut Vec<Problem>,
) -> Option<PageIngredients> {
    let typed = input.as_str();
    let exact: Vec<_> = parsed
        .iter()
        .filter(|(brand, _, _)| DrugNameMatch::same_identity(brand, typed))
        .collect();
    let matched: Vec<_> = if !exact.is_empty() {
        exact
    } else {
        let prefix = format!("{} ", typed.trim().to_lowercase());
        parsed
            .iter()
            .filter(|(brand, _, set)| {
                brand
                    .to_lowercase()
                    .strip_prefix(&prefix)
                    .is_some_and(|added| !adds_ingredient(added, set))
            })
            .collect()
    };
    if matched.is_empty() {
        return None;
    }
    let mut sets: Vec<Vec<String>> = Vec::new();
    for (_, _, set) in &matched {
        if !sets.contains(set) {
            sets.push(set.clone());
        }
    }
    if sets.len() == 1 {
        let only = sets.into_iter().next()?;
        return Some(if only.len() == 1 {
            PageIngredients::Single
        } else {
            PageIngredients::Combination {
                ingredients: only,
                names: product_names(input, &matched, problems),
            }
        });
    }
    // When one single-ingredient molecule is sold under the typed brand alongside sibling
    // combination products (for example, Tylenol alongside Tylenol cold/sinus products), expand
    // to that ingredient's names — never when single-ingredient products have different molecules
    // (Dramamine) or when no drug record on the page matches that molecule (Neosporin, Theraflu).
    let singles: Vec<&str> = sets
        .iter()
        .filter_map(|set| {
            (set.len() == 1)
                .then(|| set.first().map(String::as_str))
                .flatten()
        })
        .collect();
    if let [only] = singles.as_slice()
        && matches_drug_records(page, only)
    {
        return Some(PageIngredients::Single);
    }
    Some(PageIngredients::MultipleSets)
}

fn matches_drug_records(page: &NamePage, molecule: &str) -> bool {
    page.records
        .iter()
        .filter(|row| row.structure().is_some())
        .any(|row| {
            row.preferred()
                .iter()
                .map(String::as_str)
                .chain(row.names().iter().map(|name| name.as_str()))
                .any(|name| {
                    let clean = unbracketed(name).trim().to_lowercase();
                    let base = crate::drug::search_names::salt_base(&clean).unwrap_or(&clean);
                    DrugNameMatch::same_identity(base, molecule)
                })
        })
}

pub(super) fn by_component_of(
    entries: &[(String, String, String)],
    input: &Text,
) -> Option<PageIngredients> {
    let typed = input.as_str();
    let exact: Vec<_> = entries
        .iter()
        .filter(|(_, _, brand)| DrugNameMatch::same_identity(brand, typed))
        .collect();
    let matched: Vec<_> = if !exact.is_empty() {
        exact
    } else {
        let prefix = format!("{} ", typed.trim().to_lowercase());
        entries
            .iter()
            .filter(|(_, _, brand)| {
                brand
                    .to_lowercase()
                    .strip_prefix(&prefix)
                    .is_some_and(|added| !adds_ingredient(added, &[]))
            })
            .collect()
    };
    let structures: BTreeSet<&str> = matched.iter().map(|(key, _, _)| key.as_str()).collect();
    if structures.len() < 2 {
        return None;
    }
    let ingredients = molecules(matched.iter().map(|(_, main, _)| main.clone()));
    Some(PageIngredients::Combination {
        ingredients,
        names: vec![input.clone()],
    })
}

fn ingredient_set(generic: &str, records: &[String], short_abbrs: &[String]) -> Vec<String> {
    let own = molecules(records.iter().cloned());
    let strip_short_salt = |name: String| {
        name.strip_suffix(" hbr")
            .or_else(|| name.strip_suffix(" hcl"))
            .map_or_else(|| name.clone(), str::to_owned)
    };
    let written = split(generic)
        .into_iter()
        .map(|part| strip_route_and_form(&part, &own))
        .filter(|part| !part.is_empty())
        .map(strip_short_salt)
        .collect();
    let set = molecules(unjoined(written, records));
    as_records_name(set, records, short_abbrs)
}

fn is_route_word(word: &str) -> bool {
    ROUTE_WORDS.contains(&word)
}

fn is_form_or_route_token(word: &str) -> bool {
    ROUTE_WORDS.contains(&word) || FORM_WORDS.contains(&word) || FORM_MODIFIERS.contains(&word)
}

fn is_trailing_qualifier(word: &str) -> bool {
    is_form_or_route_token(word)
        || word == "sugar-coated"
        || (word.contains('-')
            && word
                .split('-')
                .all(|part| !part.is_empty() && is_form_or_route_token(part)))
}

/// Strip leading route words and trailing dosage-form/route qualifiers from one split generic-name
/// segment so route or form differences (such as "oral semaglutide" vs "semaglutide", or
/// "Ibuprofen Tablets, coated" vs "Ibuprofen") do not look like different ingredients.
fn strip_route_and_form(part: &str, own: &[String]) -> String {
    let clean = unbracketed(part).trim().to_lowercase();
    if clean.is_empty() {
        return clean;
    }
    let is_own = |words: &[&str]| {
        let joined = words.join(" ");
        own.iter()
            .any(|name| DrugNameMatch::same_identity(name, &joined))
    };
    let words: Vec<&str> = clean.split_whitespace().collect();
    if is_own(&words) {
        return words.join(" ");
    }
    let mut start = 0;
    while let Some(&first) = words.get(start) {
        if !is_route_word(first) {
            break;
        }
        start += 1;
        if let Some(rest) = words.get(start..)
            && is_own(rest)
        {
            break;
        }
    }
    let mut words: Vec<&str> = words.get(start..).unwrap_or_default().to_vec();
    let mut stripped_any = false;
    let mut last_popped = "";
    while let Some(&last) = words.last() {
        if is_own(&words) {
            break;
        }
        let prev = words
            .len()
            .checked_sub(2)
            .and_then(|idx| words.get(idx))
            .copied();
        let drop = is_trailing_qualifier(last)
            || (stripped_any && last == "for")
            || (last == "use" && prev.is_some_and(is_route_word))
            || (last == "sugar" && last_popped == "coated");
        if !drop {
            break;
        }
        words.pop();
        stripped_any = true;
        last_popped = last;
    }
    words.join(" ")
}

fn abbreviations(products: &[(String, String)]) -> Vec<String> {
    products
        .iter()
        .filter(|(_, text)| text.chars().any(char::is_lowercase))
        .flat_map(|(_, text)| {
            text.split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|word| {
                    (2..=5).contains(&word.len()) && word.chars().all(|c| c.is_ascii_uppercase())
                })
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn product_names(
    input: &Text,
    rows: &[&(&str, &str, Vec<String>)],
    problems: &mut Vec<Problem>,
) -> Vec<Text> {
    let mut names = vec![input.clone()];
    let mut push = |raw: &str| {
        if let Some(text) = crate::next::checked(Text::new(raw.trim()), Source::Mychem, problems)
            && !names
                .iter()
                .any(|seen| biomcp_types::same_spelling(seen.as_str(), text.as_str()))
        {
            names.push(text);
        }
    };
    for (brand, generic, _) in rows {
        push(brand);
        push(generic);
    }
    names
}
