//! Checked native ChEMBL records and their projections.
use biodata::Error;

/// Accepted molecule storage with private provider fields.
#[derive(Debug, serde::Deserialize)]
#[serde(transparent)]
pub struct Molecule(pub(super) super::raw::Molecule);
/// Accepted mechanism storage with private provider fields.
#[derive(Debug)]
pub struct Mechanism(pub(super) super::raw::Mechanism, pub(super) String);
/// Accepted indication storage with private provider fields.
#[derive(Debug)]
pub struct Indication(pub(super) super::raw::Indication, pub(super) String);
impl Molecule {
    pub(super) fn relation_parent(&self) -> Result<&str, biomcp_fetch::RequestError> {
        match &self.0.molecule_hierarchy {
            Some(hierarchy) if super::scope::chembl_id(&hierarchy.parent_chembl_id) => {
                Ok(&hierarchy.parent_chembl_id)
            }
            None if !self
                .problems()
                .iter()
                .any(|p| p.field.as_ref() == "molecule_hierarchy") =>
            {
                // ChEMBL virtual parents have no hierarchy object of their own.
                Ok(&self.0.molecule_chembl_id)
            }
            _ => Err(biomcp_fetch::bad_reply(
                biomcp_types::Source::Chembl,
                Some(200),
            )),
        }
    }

    /// Match complete native preferred or synonym names, retaining native trade-name classification.
    pub fn name_match(&self, name: &str) -> Option<biomcp_types::DrugNameMatch> {
        let exact = |value: &str| biomcp_types::DrugNameMatch::same_identity(value, name);
        let brand = self.0.molecule_synonyms.iter().any(|s| {
            s.molecule_synonym.as_deref().is_some_and(exact)
                && s.syn_type.as_deref() == Some("TRADE_NAME")
                && !self.0.pref_name.as_deref().is_some_and(exact)
        });
        let generic = self
            .0
            .pref_name
            .as_deref()
            .is_some_and(|value| biomcp_types::DrugNameMatch::generic_name(value, name))
            || self.0.molecule_synonyms.iter().any(|s| {
                s.molecule_synonym
                    .as_deref()
                    .is_some_and(|value| biomcp_types::DrugNameMatch::generic_name(value, name))
                    && s.syn_type.as_deref() != Some("TRADE_NAME")
            });
        biomcp_types::DrugNameMatch::from_fields(brand, generic)
    }
    /// A named substance or development code, excluding unclassified synonyms.
    pub fn substance_synonym(&self, input: &str) -> bool {
        self.0.molecule_synonyms.iter().any(|s| {
            let kind = s.syn_type.as_deref();
            (crate::drug_card::official_name(kind) || crate::drug_card::code_name(kind))
                && s.molecule_synonym
                    .as_deref()
                    .is_some_and(|n| biomcp_types::DrugNameMatch::same_identity(n, input))
        })
    }
    /// Actual refused native child identities.
    pub fn refusals(&self) -> crate::Refusal {
        self.0.refusals
    }
    /// Rejected native optional metadata.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.0.problems
    }
}
impl Mechanism {
    /// Rejected native optional metadata.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.0.problems
    }
    pub(super) fn target_identity(&self) -> Result<Option<biodata::Text>, Error> {
        self.0.target_identity()
    }
}
impl Indication {
    /// Rejected native optional metadata.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.0.problems
    }
}
/// Map an admitted molecule identity and optional metadata.
pub fn molecule_header(row: &Molecule) -> Result<crate::Mapped<biomcp_types::DrugHeader>, Error> {
    super::molecule::header(&row.0)
}
/// Map an admitted molecule card and its original retrieval date.
pub fn molecule_card(
    row: Molecule,
    fetched: Option<i64>,
) -> Result<crate::Mapped<biomcp_types::DrugCard>, Error> {
    super::molecule::card(row.0, fetched)
}
