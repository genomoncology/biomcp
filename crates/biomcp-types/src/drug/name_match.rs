//! Native fields establishing complete label-name equality.
biodata::canonical_enum! {
    /// Complete native name fields matching the requested label name.
    DrugNameMatch, SourceUnknown {
        /// The complete brand name matches.
        Brand => "brand",
        /// The complete generic name matches.
        Generic => "generic",
        /// Both complete name fields match.
        Both => "both",
    }
}

impl DrugNameMatch {
    /// Whether a source-stated name is the same drug name as the input, ignoring case, spaces and
    /// hyphens. Use only on candidates the source returned: this confirms identity, never finds it.
    pub fn same_identity(value: &str, input: &str) -> bool {
        Self::identity_key(value) == Self::identity_key(input)
    }
    /// The form `same_identity` compares: lower case, without spaces or hyphens. Two names are
    /// the same identity exactly when their keys are equal, so a caller comparing one name with
    /// many can key each once (1428).
    pub fn identity_key(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .flat_map(char::to_lowercase)
            .collect()
    }
    /// Retain the source fields establishing equality.
    pub fn from_fields(brand: bool, generic: bool) -> Option<Self> {
        match (brand, generic) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Brand),
            (false, true) => Some(Self::Generic),
            _ => None,
        }
    }
}

impl DrugNameMatch {
    /// The one list of trailing salt, ester and hydrate words (1420): a generic input matches a
    /// source name with one of them after it, and a search widens a salt form's name to its
    /// molecule by stripping them. This list does not imply chemical equivalence.
    pub const SALT_OR_ESTER_WORDS: [&'static str; 72] = [
        "acetate",
        "adipate",
        "anhydrous",
        "arginine",
        "aspartate",
        "benzathine",
        "besilate",
        "besylate",
        "bisulfate",
        "bitartrate",
        "bromide",
        "calcium",
        "camsylate",
        "carbonate",
        "chloride",
        "citrate",
        "dihydrate",
        "dihydrochloride",
        "dimaleate",
        "dimeglumine",
        "dimesylate",
        "diolamine",
        "dipotassium",
        "disodium",
        "ditosylate",
        "edisylate",
        "epolamine",
        "erbumine",
        "esylate",
        "fumarate",
        "gluconate",
        "hemifumarate",
        "hemihydrate",
        "hippurate",
        "hyclate",
        "hydrobromide",
        "hydrochloride",
        "iodide",
        "isethionate",
        "lactate",
        "lactobionate",
        "lysine",
        "magnesium",
        "malate",
        "maleate",
        "meglumine",
        "mesilate",
        "mesylate",
        "methylsulfate",
        "monohydrate",
        "napsylate",
        "nitrate",
        "olamine",
        "oxalate",
        "pamoate",
        "phosphate",
        "potassium",
        "s-malate",
        "saccharate",
        "sesquihydrate",
        "sodium",
        "succinate",
        "sulfate",
        "tannate",
        "tartrate",
        "tetrahydrate",
        "tosylate",
        "trifenatate",
        "trihydrate",
        "trisodium",
        "tromethamine",
        "xinafoate",
    ];
    /// Primary USAN nomenclature guidance for a single modifying salt or ester term.
    pub const NAMING_GUIDANCE: &'static str = "https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines";
    /// Exact generic name or the input followed by one approved term, with no recursive stripping.
    pub fn generic_name(value: &str, input: &str) -> bool {
        Self::same_identity(value, input)
            || Self::salt_form_base(value).is_some_and(|base| Self::same_identity(base, input))
    }
    /// Each name's `identity_key`, so one name can be checked against many at once: a MyChem
    /// record such as acetaminophen's holds thousands of product rows and hundreds of names,
    /// and comparing every pair afresh took seconds (1428).
    pub fn identity_keys(
        names: impl IntoIterator<Item = String>,
    ) -> std::collections::HashSet<String> {
        names
            .into_iter()
            .map(|name| Self::identity_key(&name))
            .collect()
    }
    /// `generic_name` against every name keyed by `identity_keys`.
    pub fn generic_in(value: &str, keys: &std::collections::HashSet<String>) -> bool {
        keys.contains(&Self::identity_key(value))
            || Self::salt_form_base(value)
                .is_some_and(|base| keys.contains(&Self::identity_key(base)))
    }
    /// The name before one approved trailing term, as `generic_name` reads it.
    pub fn salt_form_base(value: &str) -> Option<&str> {
        let (base, suffix) = value.rsplit_once(' ')?;
        Self::SALT_OR_ESTER_WORDS
            .iter()
            .any(|word| Self::same_identity(suffix, word))
            .then_some(base)
    }
}

/// Strip a trailing FDA 4-letter lowercase biologic suffix (`-[a-z]{4}`), e.g.
/// `sacituzumab govitecan-hziy` -> `sacituzumab govitecan`.
pub fn biologic_suffix_base(name: &str) -> Option<&str> {
    let (base, suffix) = name.trim().rsplit_once('-')?;
    let valid_suffix = suffix.len() == 4 && suffix.bytes().all(|b| b.is_ascii_lowercase());
    let base = base.trim_end();
    (valid_suffix && base.len() >= 5 && !base.ends_with('-')).then_some(base)
}
