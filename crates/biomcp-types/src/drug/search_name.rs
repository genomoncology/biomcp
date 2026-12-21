//! A drug name the drug resolver stated for a typed name (1420): the only form in which a search
//! sends a drug name to a source, so every name of one drug searches one set.
use biodata::Text;
use serde::{Deserialize, Serialize};

/// A drug name the drug resolver stated. Only the resolver makes one: `SearchName::stated` is a
/// disallowed method in the crates' clippy configuration, allowed only where the resolver states
/// a drug's names, so a command that would send an unchecked name to a source fails lint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SearchName(Text);

impl SearchName {
    /// A name the drug resolver stated for one drug.
    pub fn stated(name: Text) -> Self {
        Self(name)
    }
    /// The name as text.
    pub fn text(&self) -> &Text {
        &self.0
    }
    /// The name as a string.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
    /// The names as text, for a notice that lists what was searched.
    pub fn texts(names: &[Self]) -> Vec<Text> {
        names.iter().map(|name| name.0.clone()).collect()
    }
}

impl std::fmt::Display for SearchName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
