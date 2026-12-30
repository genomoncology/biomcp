use crate::raw::Field;
use biodata::Pmid;
use biomcp_decode::BadReply;
use serde::Deserialize;
#[derive(Deserialize)]
pub(super) struct Export {
    #[serde(rename = "PubTator3")]
    pub documents: Vec<Field<Document>>,
}
#[derive(Deserialize)]
pub(super) struct Document {
    pub id: Pmid,
    pub passages: Option<Field<Vec<Field<Passage>>>>,
}
#[derive(Deserialize)]
pub(super) struct Passage {
    pub annotations: Option<Field<Vec<Field<Annotation>>>>,
}
#[derive(Deserialize)]
pub(super) struct Annotation {
    pub infons: Infons,
    pub text: Option<Field<String>>,
}
#[derive(Deserialize)]
pub(super) struct Infons {
    #[serde(rename = "type")]
    pub kind: String,
    pub identifier: Option<Field<String>>,
    pub name: Option<Field<String>>,
    pub hgvs: Option<Field<String>>,
    pub rsid: Option<Field<String>>,
    pub gene_id: Option<Field<u32>>,
}
impl Export {
    /// A document identity appears once in an export.
    pub(super) fn checked(&self) -> Result<(), BadReply> {
        let mut ids = std::collections::BTreeSet::new();
        if self
            .documents
            .iter()
            .filter_map(Field::as_ref)
            .any(|d| !ids.insert(d.id))
        {
            return Err(BadReply);
        }
        Ok(())
    }
}
fetch! {
use biomcp_fetch::Reply;
impl Reply for Export {
    fn check(&self) -> Result<(), BadReply> {
        self.checked()
    }

    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        if status != 200 {
            return Err(BadReply);
        }
        self.check()
    }
}

/// A failed retrieval says nothing about which PMIDs PubTator indexes.
pub(super) fn check_retrieval(body: &[u8]) -> Result<(), biomcp_types::Reason> {
    type Rejection<'a> = std::collections::BTreeMap<&'a str, &'a str>;
    if serde_json::from_slice::<Rejection<'_>>(body).is_ok_and(|reply| {
        reply.len() == 1 && reply.get("detail") == Some(&"Could not retrieve publications")
    }) {
        return Err(biomcp_types::Reason::Unavailable);
    }
    Ok(())
}
}
