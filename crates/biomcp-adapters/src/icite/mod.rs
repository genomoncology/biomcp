//! Public iCite metadata; no abstracts or provider-specific scoring blend.
use crate::raw::Field;
use biodata::{ArticleCitationCounts, FiniteNumber, Pmid, Text};
use biomcp_decode::BadReply;
use biomcp_types::{Problem, ProblemCode, Source};
use serde::Deserialize;
use std::collections::BTreeSet;
fetch! {
mod read;
use crate::quotas;
use biomcp_fetch::{Endpoint, Freshness, KeyUse, Reply, SourceSpec};
pub use read::{publications, references};
use std::time::Duration;
/// Conservative application quota; no provider rate is claimed.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NIH public-domain data",
        url: "https://support.icite.nih.gov/hc/en-us/articles/9066501755291-Citations-Module-Overview",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Icite,
    base: "https://icite.od.nih.gov/api",
    key: KeyUse::None,
    quota: &quotas::ICITE,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const PUBS: Endpoint = SPEC.get("/pubs").fresh(Freshness::Days(1));
const FIELDS: &str = "pmid,pubYear,citedByPmidCount,citedByPmids,citedPmids,citedByClinicalArticle,citingClinicalPmids,rcr,rcrIsProvisional";
}
/// Turn a saved iCite `pubs` reply into each paper's BioData citation counts, in reply order,
/// with no network; a row without a readable PMID is left out, as BioMCP's citations section does.
pub fn to_citation_counts(reply: &[u8]) -> Result<Vec<ArticleCitationCounts>, crate::ConvertError> {
    let raw: Raw = crate::convert::json(reply)?;
    raw.checked()?;
    Ok(raw
        .data
        .into_iter()
        .filter_map(Field::value)
        .map(|row| row.map().counts)
        .collect())
}
/// Maximum documented PMID request size.
pub const BATCH_LIMIT: usize = 200;
/// One checked, independently identified iCite record.
#[derive(Debug)]
pub struct Publication {
    /// Native PubMed identity.
    pub pmid: Pmid,
    /// Optional fields rejected independently of the retained paper.
    pub problems: Vec<Problem>,
    /// Counts with absent lists distinguished from confirmed empty lists.
    pub counts: ArticleCitationCounts,
    /// Distinct citing paper IDs when the source supplied the list.
    pub citing: Option<Vec<Pmid>>,
    /// Distinct referenced paper IDs when the source supplied the list.
    pub references: Option<Vec<Pmid>>,
}
#[derive(Deserialize)]
#[serde(try_from = "u32")]
struct Id(Pmid);
impl TryFrom<u32> for Id {
    type Error = biodata::Error;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Pmid::new(value)
            .map(Self)
            .map_err(|_| biodata::Error::ArticleIdInvalid)
    }
}
#[derive(Deserialize)]
struct Raw {
    data: Vec<Field<Row>>,
}
impl Raw {
    /// One row per PMID, and no more rows than a request may ask for.
    fn checked(&self) -> Result<(), BadReply> {
        let ids: BTreeSet<_> = self
            .data
            .iter()
            .filter_map(Field::as_ref)
            .map(|r| r.pmid.0)
            .collect();
        if self.data.len() > BATCH_LIMIT
            || ids.len() != self.data.iter().filter_map(Field::as_ref).count()
        {
            return Err(BadReply);
        }
        Ok(())
    }
}
fetch! {
impl Raw {
    fn selection(&self, references: bool) -> Option<biomcp_fetch::Identities> {
        let [row] = self.data.as_slice() else {
            return None;
        };
        let row = row.as_ref()?;
        let ids = if references {
            row.cited_pmids.as_ref()?.as_ref()?.as_slice()
        } else {
            let CitingList::Supplied { ids } = &row.citing else {
                return None;
            };
            ids.as_ref()?.as_deref().unwrap_or(&[])
        };
        let mut seen = BTreeSet::new();
        biomcp_fetch::Identities::bounded(
            "pmid",
            ids.iter()
                .map(|id| id.0)
                .filter(|id| seen.insert(*id))
                .map(|id| id.to_string())
                .collect(),
        )
    }
}
#[derive(Deserialize)]
#[serde(transparent)]
struct References(Raw);
impl From<References> for Raw {
    fn from(value: References) -> Self {
        value.0
    }
}
impl Reply for References {
    fn discovery(&self) -> Option<biomcp_fetch::Identities> {
        self.0.selection(true)
    }
    fn input_parameter() -> Option<(&'static str, &'static str)> {
        Raw::input_parameter()
    }
    fn check(&self) -> Result<(), BadReply> {
        self.0.check()
    }
}
impl Reply for Raw {
    fn discovery(&self) -> Option<biomcp_fetch::Identities> {
        self.selection(false)
    }
    fn input_parameter() -> Option<(&'static str, &'static str)> {
        Some(("pmid", "pmids"))
    }
    fn check(&self) -> Result<(), BadReply> {
        self.checked()
    }
}
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    pmid: Id,
    cited_by_pmid_count: Option<Field<u64>>,
    #[serde(flatten)]
    citing: CitingList,
    cited_pmids: Option<Field<Vec<Id>>>,
    citing_clinical_pmids: Option<Field<Vec<Id>>>,
    rcr: Option<Field<FiniteNumber>>,
    rcr_is_provisional: Option<Field<bool>>,
}
// iCite sends null for an uncited paper. An omitted field still means unknown.
#[derive(Deserialize)]
#[serde(untagged)]
enum CitingList {
    Supplied {
        #[serde(rename = "citedByPmids")]
        ids: Field<Option<Vec<Id>>>,
    },
    Omitted {},
}
fn distinct(ids: Vec<Id>) -> Vec<Pmid> {
    let mut seen = BTreeSet::new();
    ids.into_iter()
        .map(|id| id.0)
        .filter(|id| seen.insert(*id))
        .collect()
}
impl Row {
    fn map(self) -> Publication {
        let mut problems = Vec::new();
        let id = self.pmid.0;
        let count = field(self.cited_by_pmid_count, id, "cited_by", &mut problems);
        let citing = match self.citing {
            CitingList::Supplied { ids } => field(Some(ids), id, "cited_by", &mut problems)
                .map(|ids| distinct(ids.unwrap_or_default())),
            CitingList::Omitted {} => None,
        };
        let references = field(self.cited_pmids, id, "references", &mut problems).map(distinct);
        let clinical = field(
            self.citing_clinical_pmids,
            id,
            "cited_by_clinical",
            &mut problems,
        )
        .map(distinct);
        let rcr = field(self.rcr, id, "rcr", &mut problems);
        let provisional = field(self.rcr_is_provisional, id, "rcr", &mut problems);
        Publication {
            pmid: id,
            problems,
            counts: {
                let mut record = ArticleCitationCounts::default();
                record.cited_by = citing.as_ref().map(|ids| ids.len() as u64).or(count);
                record.cited_by_clinical = clinical.map(|ids| ids.len() as u64);
                record.references = references.as_ref().map(|ids| ids.len() as u64);
                record.rcr = rcr.filter(|_| provisional == Some(false));
                record
            },
            citing,
            references,
        }
    }
}

fn field<T>(
    value: Option<Field<T>>,
    id: Pmid,
    name: &str,
    problems: &mut Vec<Problem>,
) -> Option<T> {
    match value {
        Some(Field::Value(value)) => Some(value),
        Some(Field::Invalid(_)) => {
            let problem = Problem {
                source: Source::Icite,
                record: Text::new(&id.to_string()).ok(),
                field: name.into(),
                code: ProblemCode::ValueUnknown,
            };
            if !problems.contains(&problem) {
                problems.push(problem);
            }
            None
        }
        None => None,
    }
}

fetch! {
/// Complete source policy and command declaration.
pub(crate) mod decl;
}
