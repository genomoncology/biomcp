//! The records ClinVar files under a gene and a variant name in another form, such as MTHFR
//! C677T, CFTR F508del or DPYD*2A, by ClinVar's own name index and the other names its
//! submitters gave each allele. Nothing is translated: a name ClinVar does not carry finds nothing.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/help/#variant_name>
use super::SPEC;
use super::gene_reply::{Search, VariationSummary, summaries};
use crate::Mapped;
use biodata::{ClinVarVariationId, GeneSymbol, Variant, VariantId};
use biomcp_fetch::{Arg, Endpoint, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{Source, SourceRecord, VariantHeader};

const SEARCH: Endpoint = SPEC.get("/esearch.fcgi").fresh(Freshness::Days(1));
/// Records read per search, the most candidates a variant page offers.
const READ: u64 = 50;

/// How ClinVar matched the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameMatch {
    /// One single-allele record lists the name among its other names, or alone matches it in
    /// ClinVar's name index.
    Named,
    /// Several records, or only ClinVar's whole-record text search, match it.
    Candidates,
}

/// The records found for one gene and name.
#[derive(Debug)]
pub struct Names {
    /// How the name matched; meaningless when `rows` is empty.
    pub matched: NameMatch,
    /// Single-allele records in ClinVar's order, at most the asked limit.
    pub rows: Mapped<Vec<VariantHeader>>,
}

/// Search ClinVar's variant-name index for the gene and name (and the name without a `p.`
/// prefix), then its whole-record text when the index holds none; keep single-allele records.
/// One record is the answer when it alone lists the name among its other names, or, when none
/// does, when the name index matches only it; otherwise the records that list the name, or else
/// every match, are candidates in ClinVar's order. A search that matches more records than it
/// reads settles none.
pub fn names(
    leg: &Leg<'_>,
    gene: &GeneSymbol,
    name: &str,
    limit: usize,
) -> Result<Names, RequestError> {
    let bare = name.strip_prefix("p.").unwrap_or(name);
    if name.contains('"') {
        return Ok(Names {
            matched: NameMatch::Candidates,
            rows: Mapped {
                value: Vec::new(),
                problems: Vec::new(),
                refusals: crate::Refusal::None,
            },
        });
    }
    let mut ids = Vec::new();
    // A search that matches more records than it reads may hide another allele with the name.
    let mut unread = false;
    for form in [name, bare] {
        let (found, more) = search(leg, &format!("{gene}[gene] AND \"{form}\"[VRNM]"))?;
        unread |= more;
        for id in found {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        if form == bare {
            break;
        }
    }
    let indexed = !ids.is_empty();
    if !indexed {
        let more;
        (ids, more) = search(
            leg,
            &format!("{gene}[gene] AND \"{name}\"[ALL] AND \"single gene\"[prop]"),
        )?;
        unread |= more;
    }
    let found = summaries(leg, &ids)?;
    let single: Vec<_> = ids
        .iter()
        .filter_map(|id| found.get(id.as_ref()).map(|row| (id.as_ref(), row)))
        .filter(|(_, row)| row.variation_set.as_ref().is_some_and(|set| set.len() == 1))
        .collect();
    let carries =
        |row: &&(&str, &VariationSummary)| {
            row.1.variation_set.iter().flatten().any(|member| {
                member.aliases.iter().flatten().any(|alias| {
                    alias.eq_ignore_ascii_case(name) || alias.eq_ignore_ascii_case(bare)
                })
            })
        };
    let exact: Vec<_> = single.iter().filter(carries).copied().collect();
    // ClinVar's name index naming one single allele, with no other names to choose by, settles it.
    let matched =
        if !unread && (exact.len() == 1 || (exact.is_empty() && indexed && single.len() == 1)) {
            NameMatch::Named
        } else {
            NameMatch::Candidates
        };
    let chosen = if exact.is_empty() { single } else { exact };
    Ok(Names {
        matched,
        rows: rows(chosen.into_iter().take(limit)),
    })
}

/// The record IDs read, and whether ClinVar matched more than were read.
fn search(leg: &Leg<'_>, term: &str) -> Result<(Vec<Box<str>>, bool), RequestError> {
    let reply = leg.call(
        &SEARCH,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("term", Arg::Text(term)),
            ("retmode", Arg::Text("json")),
            ("retmax", Arg::Num(READ)),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Search>::json(),
    )?;
    let found = &reply.value.esearchresult;
    let bad = |_| biomcp_fetch::bad_reply(Source::ClinVar, Some(200));
    let ids = found.ids().map_err(bad)?;
    let more = found.total().map_err(bad)? > ids.len() as u64;
    Ok((
        ids.into_iter().map(|id| id.to_string().into()).collect(),
        more,
    ))
}

fn rows<'a>(
    chosen: impl Iterator<Item = (&'a str, &'a VariationSummary)>,
) -> Mapped<Vec<VariantHeader>> {
    let mut problems = crate::mapped::Problems {
        source: Source::ClinVar,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut value = Vec::new();
    for (id, summary) in chosen {
        // An ID ClinVar lists that is not a Variation ID is refused, so the page says a row
        // is missing.
        let identity = match format!("clinvar:{id}").parse::<ClinVarVariationId>() {
            Ok(identity) => identity,
            Err(_) => {
                refusals = crate::Refusal::Refused;
                continue;
            }
        };
        let Some(record_id) = problems.optional(
            "accession",
            Some(biodata::Text::new(&summary.accession.to_string())),
        ) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let label = problems.optional("title", Some(crate::mapped::source_text(&summary.title)));
        value.push(VariantHeader {
            identity: {
                let mut record = Variant::default();
                record.ids = vec![
                    VariantId::ClinVarVariation(identity),
                    VariantId::Vcv(summary.accession),
                ]
                .into();

                record
            },
            requested: None,
            label: Box::new({
                let mut record = biodata::ClinvarVariationTitle::default();
                record.label = label;
                record
            }),
            transcripts: Box::default(),
            source: Source::ClinVar,
            record: SourceRecord::unstated(record_id, None),
            myvariant: None,
            sections: None,
            component_terms: Box::default(),
        });
    }
    Mapped {
        refusals,
        value,
        problems: problems.list,
    }
}
