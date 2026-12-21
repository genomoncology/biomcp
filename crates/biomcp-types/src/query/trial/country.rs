//! Exact published registry country labels, including source whitespace.
// Derived from all LocationCountry topValues; uniqueValuesCount equals list length.
// https://clinicaltrials.gov/api/v2/stats/field/values?fields=LocationCountry
// Retrieved 2026-10-29. Original SHA-256: 3f567bd9d90c544328ef322921c3484fa9cb30d5ab9f7875923f87021acc00db.
const NAMES: &str = include_str!("countries.txt");
// Each line: a listed label, then the other forms that name it, tab-separated: its ISO 3166-1
// alpha-2 and alpha-3 codes and common English names such as USA, UK and Czech Republic (1430).
// Labels whose code is withdrawn or names another place (Kosovo, Netherlands Antilles, Serbia and
// Montenegro, Federal Republic of Yugoslavia, Virgin Islands) take only their label.
const ALIASES: &str = include_str!("country_aliases.tsv");

/// Read each other form of a country as its listed label, in any letter case, then refuse any
/// value that is still not a listed label.
pub(super) fn validate(values: &mut [Box<str>]) -> Result<(), crate::QueryInvalid> {
    for value in values.iter_mut() {
        // A listed label is never read as another label's form.
        if !NAMES.lines().any(|name| name == value.as_ref())
            && let Some(label) = listed(value)
        {
            *value = label.into();
        }
    }
    if values.len() > super::MAX_ALTERNATIVES
        || values
            .iter()
            .any(|value| !NAMES.lines().any(|name| name == value.as_ref()))
    {
        return Err(crate::QueryInvalid::new(&["country"]));
    }
    Ok(())
}

fn listed(value: &str) -> Option<&'static str> {
    let typed = value.trim().to_lowercase();
    ALIASES.lines().find_map(|line| {
        let mut forms = line.split('\t');
        let label = forms.next()?;
        forms
            .any(|form| form.to_lowercase() == typed)
            .then_some(label)
    })
}

// Places that lie inside one listed country but are not listed themselves; a refusal names the
// country (1430). They are not read as it, since a search for England is not one for the UK.
const PARTS: &[(&str, &str)] = &[
    ("england", "United Kingdom"),
    ("scotland", "United Kingdom"),
    ("wales", "United Kingdom"),
    ("northern ireland", "United Kingdom"),
    ("holland", "Netherlands"),
];
// More likely labels than this say too little; the refusal lists every label instead.
const NEAR_MAX: usize = 4;

/// The listed labels a refused country value most likely means, for its refusal to name instead
/// of every label: the country a part such as England or Holland lies in, or the labels one of
/// whose forms holds the value as whole words, such as North Korea and South Korea for Korea.
pub fn near(value: &str) -> Vec<&'static str> {
    let words = |text: &str| {
        let spaced: String = text
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect();
        format!(
            " {} ",
            spaced.split_whitespace().collect::<Vec<_>>().join(" ")
        )
    };
    let typed = words(value);
    if typed.trim().is_empty() || NAMES.lines().any(|name| name == value) {
        return Vec::new();
    }
    let mut labels: Vec<&'static str> = PARTS
        .iter()
        .filter(|(part, _)| words(part) == typed)
        .map(|(_, label)| *label)
        .collect();
    let lines = NAMES.lines().chain(ALIASES.lines());
    for line in lines {
        let label = line.split('\t').next().unwrap_or_default();
        if !labels.contains(&label) && line.split('\t').any(|form| words(form).contains(&typed)) {
            labels.push(label);
        }
    }
    if labels.len() > NEAR_MAX {
        labels.clear();
    }
    labels
}

#[cfg(feature = "schema")]
pub(super) fn schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let values: Vec<_> = NAMES.lines().collect();
    schemars::json_schema!({
        "type": "array",
        "maxItems": super::MAX_ALTERNATIVES,
        "items": {"type": "string", "enum": values}
    })
}
