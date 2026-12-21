use crate::raw::Field;
use biodata::Pmid;
use biomcp_decode::BadReply;
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum Export {
    Documents(Documents),
    Rejected(Rejection),
}
#[derive(Deserialize)]
pub(super) struct Documents {
    #[serde(rename = "PubTator3")]
    documents: Vec<Field<Document>>,
}
#[derive(Deserialize)]
pub(super) struct Rejection {
    detail: Box<str>,
}
impl Export {
    pub(super) fn documents(self) -> Vec<Field<Document>> {
        match self {
            Self::Documents(value) => value.documents,
            Self::Rejected(_) => Vec::new(),
        }
    }

    #[cfg(feature = "fetch")]
    pub(super) fn missing(body: &[u8]) -> bool {
        serde_json::from_slice::<Rejection>(body).is_ok_and(|row| row.missing())
    }
}
impl Rejection {
    fn missing(&self) -> bool {
        self.detail.as_ref() == "Could not retrieve publications"
    }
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
    /// A saved export: its documents, or PubTator's refusal that it holds none of the PMIDs asked.
    pub(super) fn saved(&self) -> Result<(), BadReply> {
        match self {
            Self::Documents(_) => self.checked(),
            Self::Rejected(error) if error.missing() => Ok(()),
            Self::Rejected(_) => Err(BadReply),
        }
    }
    /// A document identity appears once in an export.
    pub(super) fn checked(&self) -> Result<(), BadReply> {
        let Self::Documents(body) = self else {
            return Ok(());
        };
        let mut ids = std::collections::BTreeSet::new();
        if body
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
        match (status, self) {
            (200, Self::Documents(_)) => self.check(),
            (400, Self::Rejected(error)) if error.missing() => Ok(()),
            _ => Err(BadReply),
        }
    }
}
}
