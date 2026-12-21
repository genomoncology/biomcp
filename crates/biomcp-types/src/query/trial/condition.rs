use super::{Text, TrialSearch, TrialSource};

/// Rows of the broad search read for registered spellings: as many as one search page may hold.
const CASE_PROBE_ROWS: u32 = 100;

impl TrialSearch {
    /// Whether the source must search the registered condition phrase without expansion.
    pub fn exact_condition(&self) -> bool {
        self.0.exact_condition
    }

    /// Search registered condition spellings with the other filters retained.
    pub fn exact_condition_search(&self, registered: Box<[Text]>) -> Option<Self> {
        if self.source() != TrialSource::Ctgov
            || self.condition().is_empty()
            || self.exact_condition()
        {
            return None;
        }
        let mut next = self.first_page();
        next.0.condition = registered;
        next.0.exact_condition = true;
        Some(next)
    }

    fn case_probe(&self) -> Option<Self> {
        if self.source() != TrialSource::Ctgov
            || !self.exact_condition()
            || self.condition().is_empty()
            || self.next_page().is_some()
            || self.offset() > 0
        {
            return None;
        }
        let mut probe = self.first_page();
        probe.0.exact_condition = false;
        probe.0.count_only = false;
        probe.0.site_count = false;
        probe.0.limit = CASE_PROBE_ROWS;
        Self::try_from(*probe.0).ok()
    }

    fn respelled(&self, spellings: Box<[Text]>) -> Option<Self> {
        let mut next = self.clone();
        next.0.condition = spellings;
        Self::try_from(*next.0).ok()
    }
}

impl crate::ResolvedSearch<TrialSearch> {
    /// The broad condition search whose rows show how trials spell an exact condition in
    /// letter case, read before every first exact page (1416). Only the condition selectors
    /// and page size change, so the resolved drug terms stay as they are.
    pub fn condition_case_probe(&self) -> Option<Self> {
        let probe = self.case_probe()?;
        Some(self.keeping_drugs(|_| probe))
    }

    /// The same exact search over these spellings of its conditions, with its drug terms.
    pub fn with_exact_spellings(&self, spellings: Box<[Text]>) -> Option<Self> {
        let respelled = self.respelled(spellings)?;
        Some(self.keeping_drugs(|_| respelled))
    }
}
