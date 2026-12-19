//! Native identity discovery follows NCBI's ClinVar E-utilities search contract.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/programmatic_access/>
use super::SPEC;
use super::gene_reply::{Summaries, summaries};
use super::search_errors::SearchErrors;
use super::synonymous::Matches;
use crate::{Mapped, mapped::Problems, raw::Field};
use biodata::{ClinVarVariationId, Variant, VariantId};
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, Reply, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::{Source, SourceRecord, VariantHeader, VariantSearch};
use serde::Deserialize;
const SEARCH: Endpoint = SPEC.get("/esearch.fcgi").fresh(Freshness::Days(1));
/// One native ClinVar candidate page, without inferred transcripts or alleles.
#[derive(Debug)]
pub struct SearchPage {
    /// Native total before paging.
    pub total: u64,
    /// Native positions consumed, including refused records.
    pub consumed: u32,
    /// Candidates withheld because their structured record did not confirm the asked change.
    pub excluded: u32,
    /// Source identities in their original order.
    pub rows: Mapped<Vec<VariantHeader>>,
}
#[derive(Deserialize)]
struct Search {
    esearchresult: Page,
}
#[derive(Deserialize)]
struct Page {
    #[serde(deserialize_with = "count")]
    count: u64,
    retstart: String,
    idlist: Vec<Field<Id>>,
    #[serde(rename = "ERROR")]
    error: Option<serde::de::IgnoredAny>,
    errorlist: Option<SearchErrors>,
}
#[derive(Deserialize)]
struct AccessionSearch {
    esearchresult: Page,
}
impl Reply for AccessionSearch {
    fn check(&self) -> Result<(), BadReply> {
        let page = &self.esearchresult;
        if page.error.is_some()
            || page.retstart != "0"
            || page.idlist.iter().any(|id| id.as_ref().is_none())
            || !matches!((page.count, page.idlist.len()), (0, 0) | (1, 1))
            || page.unexpected_errors()
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

pub(super) fn variation_id(
    leg: &Leg<'_>,
    accession: &str,
) -> Result<Option<ClinVarVariationId>, RequestError> {
    let term = format!("{accession}[clv_acc]");
    let reply = leg.call(
        &SEARCH,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("term", Arg::Text(&term)),
            ("retmode", Arg::Text("json")),
            ("retmax", Arg::Num(1)),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<AccessionSearch>::json(),
    )?;
    Ok(reply
        .value
        .esearchresult
        .idlist
        .first()
        .and_then(|id| id.as_ref())
        .map(|id| id.identity))
}
#[derive(Deserialize)]
#[serde(try_from = "String")]
struct Id {
    identity: ClinVarVariationId,
    text: biodata::Text,
}
impl TryFrom<String> for Id {
    type Error = biodata::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let text = format!("clinvar:{value}");
        Ok(Self {
            identity: text
                .parse()
                .map_err(|_| biodata::Error::ClinVarVariationIdInvalid)?,
            text: biodata::Text::new(&text)?,
        })
    }
}
impl Reply for Search {
    fn check(&self) -> Result<(), BadReply> {
        let page = &self.esearchresult;
        let total = page.count;
        let offset = page.retstart.parse::<u32>().map_err(|_| BadReply)?;
        let ids: std::collections::BTreeSet<_> = page
            .idlist
            .iter()
            .filter_map(|id| id.as_ref().map(|id| id.identity.get()))
            .collect();
        if page.error.is_some()
            || page.unexpected_errors()
            || page.idlist.len() > biomcp_types::SEARCH_PAGE_MAX as usize
            || ids.len()
                != page
                    .idlist
                    .iter()
                    .filter(|id| id.as_ref().is_some())
                    .count()
            || page.idlist.len() as u64 > total.saturating_sub(u64::from(offset))
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

impl Page {
    fn unexpected_errors(&self) -> bool {
        self.errorlist
            .as_ref()
            .is_some_and(|errors| !errors.allows_result(self.count, self.idlist.len()))
    }
}
/// Search supplied gene and variant notation without choosing a reference sequence.
pub fn search(leg: &Leg<'_>, query: &VariantSearch) -> Result<SearchPage, RequestError> {
    let term = query.source_query();
    let mut args = vec![
        ("db", Arg::Text("clinvar")),
        ("term", Arg::Text(&term)),
        ("retmode", Arg::Text("json")),
        ("retmax", Arg::Num(u64::from(query.limit()))),
        ("tool", Arg::Text("biomcp")),
    ];
    if query.offset() != 0 {
        args.push(("retstart", Arg::Num(u64::from(query.offset()))));
    }
    let reply = leg
        .call(
            &SEARCH,
            Input::Params(&args),
            Read::<Search>::json()
                .check(&|reply| {
                    let page = &reply.esearchresult;
                    let total = page.count;
                    if page.retstart != query.offset().to_string()
                        || page.idlist.len() as u64
                            != total
                                .saturating_sub(u64::from(query.offset()))
                                .min(u64::from(query.limit()))
                    {
                        return Err(BadReply);
                    }
                    Ok(())
                })
                .cache_if(&|reply| {
                    reply
                        .esearchresult
                        .idlist
                        .iter()
                        .all(|id| id.as_ref().is_some())
                }),
        )?
        .value;
    let page = reply.esearchresult;
    let matched = query
        .uses_synonymous_selector()
        .then(|| super::synonymous::matches(leg, &ids(&page), query))
        .transpose()?;
    let summary_ids = summary_ids(&page, matched.as_ref());
    let summaries = summaries(leg, &summary_ids)?;
    Ok(mapped_page(
        page,
        &summaries,
        matched.as_ref(),
        query.clinvar_gene_listing(),
    ))
}

fn ids(page: &Page) -> Vec<Box<str>> {
    page.idlist
        .iter()
        .filter_map(|id| id.as_ref())
        .map(|id| id.identity.get().to_string().into())
        .collect()
}

fn summary_ids(page: &Page, matched: Option<&Matches>) -> Vec<Box<str>> {
    page.idlist
        .iter()
        .filter_map(|id| id.as_ref())
        .map(|id| id.identity.get().to_string())
        .filter(|id| matched.is_none_or(|m| m.confirmed.contains(id)))
        .map(Into::into)
        .collect()
}

fn mapped_page(
    page: Page,
    summaries: &Summaries,
    matched: Option<&Matches>,
    gene_listing: bool,
) -> SearchPage {
    let consumed = page.idlist.len() as u32;
    let mut problems = Problems {
        source: Source::ClinVar,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut excluded = 0;
    let rows = page
        .idlist
        .into_iter()
        .filter_map(|id| {
            problems.record = None;
            let Some(id) = problems.required("idlist", id.value()) else {
                refusals = crate::Refusal::Refused;
                return None;
            };
            if matched.is_some_and(|m| m.withheld(&id.identity, &id.text, &mut problems.list)) {
                excluded += 1;
                return None;
            }
            let Some(summary) =
                problems.required("uid", summaries.get(&id.identity.get().to_string()))
            else {
                refusals = crate::Refusal::Refused;
                return None;
            };
            let ids = vec![
                VariantId::ClinVarVariation(id.identity),
                VariantId::Vcv(summary.accession),
            ];
            let record_id = if gene_listing {
                let Some(accession) = problems.optional(
                    "accession",
                    Some(biodata::Text::new(&summary.accession.to_string())),
                ) else {
                    refusals = crate::Refusal::Refused;
                    return None;
                };
                accession
            } else {
                id.text
            };
            problems.record = Some(record_id.clone());
            let label = summary.variation_title(&mut problems);
            let record = SourceRecord::unstated(record_id, None);
            Some(VariantHeader {
                identity: {
                    let mut record = Variant::default();
                    record.ids = ids.into();

                    record
                },
                requested: None,
                label: Box::new(label),
                transcripts: Box::default(),
                source: Source::ClinVar,
                record,
                myvariant: None,
                sections: None,
                component_terms: Box::default(),
            })
        })
        .collect();
    SearchPage {
        total: page.count,
        consumed,
        excluded,
        rows: Mapped {
            refusals,
            value: rows,
            problems: problems.list,
        },
    }
}

fn count<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<u64, D::Error> {
    String::deserialize(decoder)?
        .parse()
        .map_err(|_| serde::de::Error::custom("invalid count"))
}
