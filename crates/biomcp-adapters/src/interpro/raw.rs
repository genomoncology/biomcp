use biodata::InterProId;
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;
use std::collections::BTreeMap;
#[derive(Debug, Default, Deserialize)]
pub(super) struct Page {
    pub count: u64,
    pub next: Option<String>,
    pub results: Vec<Entry>,
}
#[derive(Deserialize, serde::Serialize)]
pub(super) struct Count {
    pub count: u64,
}
impl Reply for Count {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.results.len() as u64 > self.count || self.results.len() > 25 {
            return Err(BadReply);
        }
        for row in &self.results {
            if row.metadata.source_database != "interpro" {
                return Err(BadReply);
            }
        }
        Ok(())
    }
}
impl Page {
    pub(super) fn admitted(&self, id: &biodata::UniProtIsoform) -> bool {
        self.matches(id) && !self.outside_scope()
    }

    pub(super) fn matches(&self, id: &biodata::UniProtIsoform) -> bool {
        let accession = id.as_str().to_ascii_lowercase();
        self.results.iter().all(|entry| {
            !entry.proteins.is_empty()
                && entry.proteins.iter().all(|protein| {
                    protein.accession == accession
                        && protein
                            .organism
                            .as_deref()
                            .is_some_and(|taxon| taxon.parse::<u32>().is_ok_and(|taxon| taxon > 0))
                        && matches!(
                            protein.source_database.as_deref(),
                            Some("reviewed" | "unreviewed")
                        )
                })
        })
    }

    pub(super) fn outside_scope(&self) -> bool {
        self.results
            .iter()
            .flat_map(|entry| &entry.proteins)
            .any(|protein| {
                protein.organism.as_deref() != Some("9606")
                    || protein.source_database.as_deref() != Some("reviewed")
            })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Entry {
    pub metadata: Metadata,
    pub proteins: Vec<Protein>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Metadata {
    pub accession: InterProId,
    pub name: Option<crate::raw::Field<String>>,
    pub source_database: String,
    #[serde(rename = "type")]
    pub entry_type: Option<crate::raw::Field<String>>,
    pub member_databases: Option<MemberDatabases>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Protein {
    pub accession: String,
    pub protein_length: Option<crate::raw::Field<u32>>,
    pub organism: Option<String>,
    pub source_database: Option<String>,
    pub entry_protein_locations: Option<crate::raw::Field<Vec<crate::raw::Field<Location>>>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Location {
    pub fragments: Option<crate::raw::Field<Vec<crate::raw::Field<Fragment>>>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Fragment {
    pub start: Option<crate::raw::Field<u32>>,
    pub end: Option<crate::raw::Field<u32>>,
    #[serde(rename = "dc-status")]
    pub dc_status: Option<crate::raw::Field<String>>,
}

pub(super) type MemberDatabases = crate::raw::Field<
    BTreeMap<String, crate::raw::Field<BTreeMap<String, crate::raw::Field<String>>>>,
>;
