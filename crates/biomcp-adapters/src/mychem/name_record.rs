//! A MyChem row stating a typed name, read by the drug-name lookup only through its methods.

/// One source row stating a name, with the structure that row describes. The drug-name lookup
/// reads it only through these methods, to decide which record a typed name means.
#[derive(Debug)]
pub struct NameRecord(pub(super) NameRow);
/// The row's fields, private to this adapter.
#[derive(Debug)]
pub(crate) struct NameRow {
    /// Native row identifier.
    pub(crate) id: String,
    /// Structure identity; product rows have none and never count as another drug.
    pub(crate) structure: Option<String>,
    /// The drug's names, one per value; product names only for a row with no others.
    pub(crate) names: Vec<biodata::Text>,
    /// The main name each of the row's sources gives it, not its synonyms or products.
    pub(crate) preferred: Vec<String>,
    /// The synonyms the source types as official, which a name cap always keeps.
    pub(crate) official: Vec<String>,
}
impl NameRecord {
    /// Native row identifier.
    pub fn id(&self) -> &str {
        &self.0.id
    }
    /// Structure identity; product rows have none and never count as another drug.
    pub fn structure(&self) -> Option<&str> {
        self.0.structure.as_deref()
    }
    /// The drug's names, one per value; product names only for a row with no others.
    pub fn names(&self) -> &[biodata::Text] {
        &self.0.names
    }
    /// The main name each of the row's sources gives it, not its synonyms or products.
    pub fn preferred(&self) -> &[String] {
        &self.0.preferred
    }
    /// The synonyms the source types as official, which a name cap always keeps.
    pub fn official(&self) -> &[String] {
        &self.0.official
    }
}

/// Product-row and component evidence carried on one MyChem phrase page, private to this adapter.
#[derive(Debug, Default)]
pub(super) struct NamePageEvidence {
    pub(super) named: bool,
    pub(super) products: Vec<(String, String)>,
    pub(super) record_names: Vec<String>,
    pub(super) component_of: Vec<(String, String, String)>,
}

impl super::NamePage {
    pub(super) fn new(
        total: u64,
        received: u32,
        (records, evidence): (Vec<NameRecord>, NamePageEvidence),
    ) -> Self {
        Self {
            total,
            received,
            records,
            evidence,
        }
    }
    /// Whether any drug record on the page carries the queried name as its own main name.
    pub fn named(&self) -> bool {
        self.evidence.named
    }
    /// Product rows `(brand, generic)` collected across the page before drug-row filtering.
    pub fn products(&self) -> &[(String, String)] {
        &self.evidence.products
    }
    /// Own main names of the drug records read on the page.
    pub fn record_names(&self) -> &[String] {
        &self.evidence.record_names
    }
    /// `(structure_key, main_name, product_name)` from ChEMBL `"component of"` synonyms on the page.
    pub fn component_of(&self) -> &[(String, String, String)] {
        &self.evidence.component_of
    }
}

/// Retain product-row and component-of evidence from every hit on the phrase page before
/// `speaking()` strips combination product rows from single-ingredient drug records.
pub(super) fn collect_page_evidence(
    id: &str,
    rows: &[(&str, super::raw::Component)],
    query: &str,
    query_lower: &str,
    evidence: &mut NamePageEvidence,
) {
    if super::names::has_drug_rows(rows) {
        let own = super::names::preferred(rows);
        if own
            .iter()
            .flat_map(|name| super::kinds::split(name))
            .any(|name| biomcp_types::DrugNameMatch::same_identity(name, query))
        {
            evidence.named = true;
        }
        let main = own.first().cloned().unwrap_or_else(|| id.to_owned());
        evidence.record_names.extend(own);
        let key = super::names::structure(id, rows).unwrap_or_else(|| id.to_owned());
        for (component, c) in rows {
            if *component != "chembl" {
                continue;
            }
            for syn in c
                .molecule_synonyms
                .iter()
                .flatten()
                .filter_map(|s| s.molecule_synonym.as_deref())
            {
                let lower = syn.to_ascii_lowercase();
                if let Some(at) = lower.find(" component of ") {
                    let brand = syn
                        .get(at + " component of ".len()..)
                        .unwrap_or_default()
                        .trim();
                    if !brand.is_empty() && super::name_hits::sold_under(brand, query) {
                        evidence
                            .component_of
                            .push((key.clone(), main.clone(), brand.to_owned()));
                    }
                }
            }
        }
    }
    collect_products(rows, query, query_lower, evidence);
}

fn collect_products(
    rows: &[(&str, super::raw::Component)],
    query: &str,
    query_lower: &str,
    evidence: &mut NamePageEvidence,
) {
    let relevant = |brand: &str, generic: &str| {
        super::name_hits::sold_under(brand, query)
            || biomcp_types::DrugNameMatch::same_identity(generic, query)
            || (!query_lower.is_empty() && generic.to_ascii_lowercase().contains(query_lower))
    };
    let mut push_product = |brand: String, generic: String| {
        if relevant(&brand, &generic)
            && !evidence
                .products
                .iter()
                .any(|(b, g)| b == &brand && g == &generic)
        {
            evidence.products.push((brand, generic));
        }
    };
    for (component, c) in rows {
        if !super::names::product(component) {
            continue;
        }
        if let (Some(brand), Some(generic)) = (&c.proprietaryname, &c.nonproprietaryname) {
            push_product(brand.clone(), generic.clone());
        }
        if let (Some(brands), Some(generics)) = (&c.brand_name, &c.generic_name) {
            for brand in super::links::strings(brands) {
                for generic in super::links::strings(generics) {
                    push_product(brand.to_owned(), generic.to_owned());
                }
            }
        }
    }
}
