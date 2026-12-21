//! Treatment terms the query layer replaces with source-stated drug names.
use super::TrialSearch;
use crate::Text;

impl TrialSearch {
    /// Whether drug-name expansion is disabled.
    pub fn exact_term(&self) -> bool {
        self.0.exact_term
    }
    /// Substitute only registry discovery text and intervention alternatives, each the drug
    /// resolver's term for one typed name (1420).
    pub fn with_drug_terms(
        &self,
        text: Option<crate::SearchName>,
        interventions: Vec<crate::SearchName>,
        keywords: Vec<crate::SearchName>,
    ) -> crate::ResolvedSearch<Self> {
        let mut next = self.clone();
        next.0.query = text.map(|term| term.text().clone());
        next.0.intervention = interventions
            .iter()
            .map(|term| term.text().clone())
            .collect();
        next.0.keyword = keywords.iter().map(|term| term.text().clone()).collect();
        crate::ResolvedSearch::stated(next)
    }
    /// Substitute the variant and criteria terms the registry is sent.
    pub fn with_variant_terms(&self, variant: Option<Text>, criteria: Option<Text>) -> Self {
        let mut next = self.clone();
        next.0.variant = variant;
        next.0.criteria = criteria;
        next
    }
    /// The same request, with its terms searched as written.
    pub fn exact(&self) -> Self {
        let mut next = self.clone();
        next.0.exact_term = true;
        next
    }
}

impl crate::ResolvedSearch<TrialSearch> {
    /// The same resolved drug terms, with the variant and criteria terms the registry is sent.
    pub fn with_variant_terms(&self, variant: Option<Text>, criteria: Option<Text>) -> Self {
        self.keeping_drugs(|query| query.with_variant_terms(variant, criteria))
    }
}
