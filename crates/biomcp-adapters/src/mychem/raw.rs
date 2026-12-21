use crate::raw::OneOrMany;
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::Reply;
use serde::Deserialize;
#[cfg(feature = "fetch")]
#[derive(Debug, Deserialize)]
pub(super) struct Page {
    pub total: u64,
    pub hits: Vec<crate::raw::Field<Hit>>,
}
#[cfg(feature = "fetch")]
impl Page {
    pub(super) fn score_bounds(&self) -> Option<(f64, f64)> {
        let mut scores = self.hits.iter();
        let first = scores.next()?.as_ref()?.score()?;
        let last = scores.try_fold(first, |previous, hit| {
            let score = hit.as_ref()?.score()?;
            (score <= previous).then_some(score)
        })?;
        Some((first, last))
    }

    pub(super) fn identities_admitted(&self) -> bool {
        crate::native_window::page_identities_admitted(&self.hits, |hit| {
            hit.as_ref().is_some_and(|hit| hit.identity().is_ok())
        })
    }
}
#[cfg(feature = "fetch")]
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.hits.len() as u64 > self.total {
            return Err(BadReply);
        }
        Ok(())
    }
}
#[derive(Debug, Deserialize)]
pub(super) struct Hit {
    #[serde(rename = "_id")]
    pub id: String,
    #[cfg(feature = "fetch")]
    #[serde(rename = "_score")]
    score: Option<crate::raw::Field<f64>>,
    #[serde(rename = "_version")]
    pub version: Option<crate::raw::Field<u64>>,
    pub drugbank: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub chembl: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub drugcentral: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub gtopdb: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub unii: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub ndc: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
    pub openfda: Option<crate::raw::Field<OneOrMany<crate::raw::Field<ReceivedComponent>>>>,
}
impl Hit {
    #[cfg(feature = "fetch")]
    pub(super) fn score(&self) -> Option<f64> {
        self.score
            .as_ref()?
            .as_ref()
            .copied()
            .filter(|score| score.is_finite())
    }

    #[cfg(feature = "fetch")]
    /// MyChem serves a record for a ChEMBL molecule ID under the record's structure key, so
    /// the record answers for the ID when its ChEMBL component states it.
    pub(super) fn states_chembl_id(&self, id: &str) -> bool {
        let components: Vec<&crate::raw::Field<ReceivedComponent>> =
            match self.chembl.as_ref().and_then(crate::raw::Field::as_ref) {
                Some(OneOrMany::One(one)) => vec![one],
                Some(OneOrMany::Many(many)) => many.iter().collect(),
                None => Vec::new(),
            };
        components
            .into_iter()
            .filter_map(crate::raw::Field::as_ref)
            .filter_map(|component| component.molecule_chembl_id.as_ref())
            .filter_map(crate::raw::Field::as_ref)
            .any(|stated| stated.eq_ignore_ascii_case(id))
    }

    pub(super) fn identity(&self) -> Result<biodata::DrugId, BadReply> {
        self.id.parse().map_err(|_| BadReply)
    }
}
#[cfg(feature = "fetch")]
impl Reply for Hit {
    fn check(&self) -> Result<(), BadReply> {
        if self.identity().is_err() {
            Err(BadReply)
        } else {
            Ok(())
        }
    }
}
#[derive(Debug, Default)]
pub(super) struct Component {
    pub xrefs: Option<std::collections::BTreeMap<String, OneOrMany<String>>>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub molecule_chembl_id: Option<String>,
    pub pref_name: Option<String>,
    pub molecule_type: Option<String>,
    pub ligand_id: Option<String>,
    pub r#type: Option<String>,
    pub unii: Option<String>,
    pub display_name: Option<String>,
    pub ingredient_type: Option<String>,
    pub product_id: Option<String>,
    pub productndc: Option<String>,
    pub producttypename: Option<String>,
    pub nonproprietaryname: Option<String>,
    pub proprietaryname: Option<String>,
    pub synonyms: Option<OneOrMany<String>>,
    pub molecule_synonyms: Option<Vec<Synonym>>,
    pub molecule_hierarchy: Option<Hierarchy>,
    pub chembl_id: Option<String>,
    pub rxcui: Option<String>,
    pub ncit: Option<String>,
    pub applicationnumber: Option<String>,
    pub generic_name: Option<OneOrMany<String>>,
    pub brand_name: Option<OneOrMany<String>>,
    pub spl_set_id: Option<OneOrMany<String>>,
    pub application_number: Option<OneOrMany<String>>,
    pub atc_classifications: Option<OneOrMany<String>>,
}
#[derive(Debug)]
pub(super) struct Synonym {
    pub molecule_synonym: Option<String>,
    pub syn_type: Option<String>,
}
#[derive(Debug)]
pub(super) struct Hierarchy {
    pub active_chembl_id: Option<String>,
    pub parent_chembl_id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct ReceivedComponent {
    pub xrefs: Option<
        crate::raw::Field<std::collections::BTreeMap<String, OneOrMany<crate::raw::Field<String>>>>,
    >,
    pub id: Option<crate::raw::Field<String>>,
    pub name: Option<crate::raw::Field<String>>,
    pub molecule_chembl_id: Option<crate::raw::Field<String>>,
    pub pref_name: Option<crate::raw::Field<String>>,
    pub molecule_type: Option<crate::raw::Field<String>>,
    pub ligand_id: Option<crate::raw::Field<String>>,
    pub r#type: Option<crate::raw::Field<String>>,
    pub unii: Option<crate::raw::Field<String>>,
    pub display_name: Option<crate::raw::Field<String>>,
    pub ingredient_type: Option<crate::raw::Field<String>>,
    pub product_id: Option<crate::raw::Field<String>>,
    pub productndc: Option<crate::raw::Field<String>>,
    pub producttypename: Option<crate::raw::Field<String>>,
    pub nonproprietaryname: Option<crate::raw::Field<String>>,
    pub proprietaryname: Option<crate::raw::Field<String>>,
    pub synonyms: Option<OneOrMany<crate::raw::Field<String>>>,
    pub molecule_synonyms: Option<crate::raw::Field<Vec<crate::raw::Field<ReceivedSynonym>>>>,
    pub molecule_hierarchy: Option<crate::raw::Field<ReceivedHierarchy>>,
    pub chembl_id: Option<crate::raw::Field<String>>,
    pub rxcui: Option<crate::raw::Field<String>>,
    pub ncit: Option<crate::raw::Field<String>>,
    pub applicationnumber: Option<crate::raw::Field<String>>,
    pub generic_name: Option<OneOrMany<crate::raw::Field<String>>>,
    pub brand_name: Option<OneOrMany<crate::raw::Field<String>>>,
    pub spl_set_id: Option<OneOrMany<crate::raw::Field<String>>>,
    pub application_number: Option<OneOrMany<crate::raw::Field<String>>>,
    pub atc_classifications: Option<OneOrMany<crate::raw::Field<String>>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct ReceivedSynonym {
    pub molecule_synonym: Option<crate::raw::Field<String>>,
    pub syn_type: Option<crate::raw::Field<String>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct ReceivedHierarchy {
    pub active_chembl_id: Option<crate::raw::Field<String>>,
    pub parent_chembl_id: Option<crate::raw::Field<String>>,
}
