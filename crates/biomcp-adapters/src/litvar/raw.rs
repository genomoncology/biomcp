//! Admit native candidate and publication identities without discarding optional labels.
use crate::{Mapped, mapped::Problems, raw::Field};
use biodata::Text;
use biomcp_decode::BadReply;
use biomcp_types::{LitVarCandidate, Source};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Candidates(Vec<Field<Candidate>>);
#[derive(Deserialize)]
struct Candidate {
    #[serde(rename = "_id", alias = "id")]
    id: String,
    rsid: Option<Field<Text>>,
    gene: Option<Field<Vec<Field<Text>>>>,
    name: Option<Field<crate::native_text::NativeText>>,
    pmids_count: Option<Field<u64>>,
}
impl Candidates {
    #[cfg(feature = "fetch")]
    pub(super) fn eligible(&self) -> bool {
        self.0.iter().all(|row| {
            row.as_ref()
                .is_some_and(|row| super::checked_id(&row.id).is_ok())
        })
    }
    /// The provider's whole autocomplete reply is bounded.
    pub(super) fn checked(&self) -> Result<(), BadReply> {
        if self.0.len() > 10_000 {
            return Err(BadReply);
        }
        Ok(())
    }
    pub(super) fn mapped(self) -> Mapped<Vec<super::Candidate>> {
        let mut problems = Problems {
            source: Source::LitVar,
            record: None,
            list: Vec::new(),
        };
        let mut value = Vec::new();
        let mut refusals = crate::Refusal::None;
        for row in self.0 {
            problems.record = None;
            let Some(row) = problems.field("identity", Some(row)) else {
                refusals = crate::Refusal::Refused;
                continue;
            };
            problems.record = crate::mapped::record(&row.id);
            let Some(id) = problems.optional("identity", Some(super::candidate_id(&row.id))) else {
                refusals = crate::Refusal::Refused;
                continue;
            };
            value.push(super::Candidate {
                id,
                details: {
                    let mut record = LitVarCandidate::default();
                    record.rsid = problems.field("rsid", row.rsid).and_then(|value| {
                        problems.optional(
                            "rsid",
                            Some(if super::is_rsid(value.as_str()) {
                                Ok(value)
                            } else {
                                Err(BadReply)
                            }),
                        )
                    });
                    record.gene = problems.fields("gene", row.gene);
                    record.name = problems.source_field("name", row.name);
                    record.count = problems.field("pmids_count", row.pmids_count);
                    record
                },
            });
        }
        Mapped {
            refusals,
            value,
            problems: problems.list,
        }
    }
}
fetch! {
use biomcp_fetch::Reply;
impl Reply for Candidates {
    fn check(&self) -> Result<(), BadReply> {
        self.checked()
    }
}
#[derive(Deserialize)]
pub(super) struct Publications {
    pub(super) pmids: Vec<Field<u32>>,
    pub(super) pmids_count: Option<Field<u64>>,
}
impl Publications {
    pub(super) fn eligible(&self) -> bool {
        self.pmids
            .iter()
            .all(|id| id.as_ref().is_some_and(|id| *id > 0))
    }
}
impl Reply for Publications {
    fn discovery(&self) -> Option<biomcp_fetch::Identities> {
        biomcp_fetch::Identities::bounded(
            "pmid",
            self.pmids
                .iter()
                .filter_map(Field::as_ref)
                .map(ToString::to_string)
                .collect(),
        )
    }
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
}
