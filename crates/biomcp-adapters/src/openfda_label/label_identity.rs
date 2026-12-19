//! The identity a label read shows, and the brand-prefix match a label lookup falls back to.
use biomcp_fetch::RequestError;
use biomcp_types::DrugHeader;
impl super::Record {
    /// The identity a label read shows: the header plus the routes openFDA states, so labels
    /// sharing one name (an oral tablet, a topical solution) can be told apart. openFDA label
    /// records carry no structured dosage form.
    pub fn label_header(&self) -> Result<DrugHeader, RequestError> {
        let mut header = self
            .0
            .header()
            .map_err(super::map::unreadable_from(self.0.source))?;
        header.route = self
            .0
            .openfda
            .route
            .iter()
            .flatten()
            .cloned()
            .map(Into::into)
            .collect();
        Ok(header)
    }
    /// Whether a brand name begins with every word of the name and goes on, as WELLBUTRIN XL
    /// begins with Wellbutrin; only for a name no label carries whole. A label whose generic
    /// name also begins with the name is not a brand match: sacubitril is an ingredient of
    /// SACUBITRIL AND VALSARTAN, not a brand of it.
    pub fn brand_prefix(&self, name: &biodata::Text) -> bool {
        let asked: Vec<&str> = name.as_str().split_whitespace().collect();
        let begins = |value: &str, longer: bool| {
            let words: Vec<&str> = value.split_whitespace().collect();
            (!longer || words.len() > asked.len())
                && words.len() >= asked.len()
                && asked
                    .iter()
                    .zip(&words)
                    .all(|(a, w)| biomcp_types::DrugNameMatch::same_identity(w, a))
        };
        let names = &self.0.openfda;
        !names
            .generic_name
            .iter()
            .flatten()
            .any(|generic| begins(generic.as_str(), false))
            && names
                .brand_name
                .iter()
                .flatten()
                .any(|brand| begins(brand.as_str(), true))
    }
}
