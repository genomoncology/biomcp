use crate::native_text::NativeText;
use crate::raw::{Field, OneOrMany};
use biodata::{Curie, Text};
#[cfg(feature = "fetch")]
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Search {
    pub response: SearchResponse,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct SearchResponse {
    #[serde(rename = "numFound")]
    pub total: u64,
    pub start: u32,
    pub docs: Vec<Hit>,
}
/// The synonyms a search hit gives one scope.
#[cfg(feature = "fetch")]
pub(super) type Synonyms = Option<Field<Vec<Field<NativeText>>>>;
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Hit {
    pub obo_id: Option<Field<Curie>>,
    pub short_form: Option<Field<Text>>,
    pub label: Option<Field<NativeText>>,
    pub ontology_name: String,
    pub iri: Option<Field<Text>>,
    pub is_obsolete: Option<crate::raw::Field<bool>>,
    pub exact_synonyms: Synonyms,
    pub broad_synonyms: Synonyms,
    pub narrow_synonyms: Synonyms,
    pub related_synonyms: Synonyms,
}
#[cfg(feature = "fetch")]
impl Reply for Search {
    fn check(&self) -> Result<(), BadReply> {
        if self.response.docs.len() > 50 || self.response.docs.len() as u64 > self.response.total {
            return Err(BadReply);
        }
        Ok(())
    }
}
#[derive(Deserialize)]
pub(super) struct Exact {
    #[serde(rename = "_embedded")]
    pub embedded: Embedded,
}
#[derive(Deserialize)]
pub(super) struct Embedded {
    pub terms: Vec<Term>,
}
#[derive(Deserialize)]
pub(super) struct Term {
    pub obo_id: Curie,
    pub label: Option<Field<NativeText>>,
    pub ontology_name: String,
    pub iri: Option<Field<Text>>,
    pub description: Option<Field<Vec<Field<NativeText>>>>,
    pub is_obsolete: Option<crate::raw::Field<bool>>,
    pub term_replaced_by: Option<Field<OneOrMany<Field<String>>>>,
    pub annotation: Option<Field<Annotation>>,
    #[cfg(feature = "fetch")]
    pub synonyms: Option<Field<Vec<Field<NativeText>>>>,
    #[cfg(feature = "fetch")]
    pub obo_synonym: Option<Field<Vec<Field<Synonym>>>>,
    #[cfg(feature = "fetch")]
    pub obo_xref: Option<Field<Vec<Field<Xref>>>>,
}
#[derive(Deserialize)]
pub(super) struct Annotation {
    pub consider: Option<Field<Vec<Field<String>>>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Synonym {
    pub name: Field<NativeText>,
    pub scope: Option<Field<String>>,
}
#[cfg(feature = "fetch")]
#[derive(Deserialize)]
pub(super) struct Xref {
    pub database: Field<String>,
    pub id: Field<String>,
    pub description: Option<Field<NativeText>>,
    pub url: Option<Field<Text>>,
}
#[cfg(feature = "fetch")]
impl Reply for Exact {
    fn check(&self) -> Result<(), BadReply> {
        if self.embedded.terms.len() > 1 {
            return Err(BadReply);
        }
        Ok(())
    }
}
