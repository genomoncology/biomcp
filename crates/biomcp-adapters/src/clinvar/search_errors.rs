//! ESearch distinguishes an unindexed phrase from an unsupported search field.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct SearchErrors {
    fieldsnotfound: Vec<String>,
    phrasesnotfound: Vec<String>,
    #[serde(flatten)]
    other: BTreeMap<String, serde::de::IgnoredAny>,
}

impl SearchErrors {
    pub(super) fn allows_result(&self, total: u64, returned: usize) -> bool {
        self.other.is_empty()
            && self.fieldsnotfound.is_empty()
            && (self.phrasesnotfound.is_empty() || (total == 0 && returned == 0))
    }
}
