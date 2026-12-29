//! The ClinVar records that state an rs number, each with the exact allele ClinVar files it under.
//! ClinVar's search also finds records that only mention the number, so a record counts only when
//! its own dbSNP number is the asked one.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/variation_report/>
use super::gene_reply::{VariationMember, summaries};
use super::names::{rows, search};
use crate::{Mapped, mapped::Problems};
use biodata::{ClinVarVariationId, VariantId};
use biomcp_fetch::{BadReply, Leg, RequestError};
use biomcp_types::{Source, VariantHeader};

/// What ClinVar files under one rs number.
#[derive(Debug)]
pub struct Stated {
    /// The records of one changed allele, in ClinVar's order.
    pub alleles: Mapped<Vec<VariantHeader>>,
    /// Records that state the number for several changes together or for the unchanged bases.
    pub others: Vec<ClinVarVariationId>,
    /// Whether ClinVar's search matched more records than were read.
    pub unread: bool,
}

/// Search ClinVar for an rs number and keep the records that state it.
/// Skip summaries when every hit is already being read as an archive.
pub fn stated(
    leg: &Leg<'_>,
    rs: &VariantId,
    archives: &[ClinVarVariationId],
) -> Result<Stated, RequestError> {
    let (mut ids, unread) = search(leg, &rs.to_string())?;
    if ids
        .iter()
        .all(|id| archives.iter().any(|n| n.get().to_string() == id.as_ref()))
    {
        ids.clear();
    }
    let found = summaries(leg, &ids)?;
    let mut single = Vec::new();
    let mut others = Vec::new();
    for id in &ids {
        let Some(summary) = found.get(id.as_ref()) else {
            continue;
        };
        let members = summary.variation_set.as_deref().unwrap_or_default();
        if !members.iter().any(|member| states(member, rs)) {
            continue;
        }
        match members {
            [member] if !unchanged(member) => single.push((id.as_ref(), summary, member)),
            _ => others.push(
                ClinVarVariationId::new(summary.accession.get())
                    .map_err(|_| biomcp_fetch::bad_reply(Source::ClinVar, Some(200)))?,
            ),
        }
    }
    let mut alleles = rows(single.iter().map(|(id, summary, _)| (*id, *summary)));
    for row in &mut alleles.value {
        let Some((.., member)) = single.iter().find(|(_, summary, _)| {
            row.identity
                .ids
                .contains(&VariantId::Vcv(summary.accession))
        }) else {
            continue;
        };
        let mut problems = Problems {
            source: Source::ClinVar,
            record: Some(row.record.entry.id.clone()),
            list: std::mem::take(&mut alleles.problems),
        };
        let clingen = problems.optional("variation_xrefs", Some(clingen(member)));
        alleles.problems = problems.list;
        let mut ids = vec![rs.clone()];
        ids.extend(std::mem::take(&mut row.identity.ids));
        ids.extend(clingen.flatten());
        row.identity.ids = ids.into();
    }
    Ok(Stated {
        alleles,
        others,
        unread,
    })
}

fn numbers<'a>(member: &'a VariationMember, source: &'a str) -> impl Iterator<Item = &'a str> {
    member
        .variation_xrefs
        .iter()
        .flatten()
        .filter(move |number| number.db_source.as_deref() == Some(source))
        .filter_map(|number| number.db_id.as_deref())
}

fn states(member: &VariationMember, rs: &VariantId) -> bool {
    let rs = rs.to_string();
    numbers(member, "dbSNP").any(|number| rs.strip_prefix("rs") == Some(number))
}

/// The one ClinGen allele number the record states.
fn clingen(member: &VariationMember) -> Result<Option<VariantId>, BadReply> {
    let mut numbers = numbers(member, "ClinGen");
    let (Some(number), None) = (numbers.next(), numbers.next()) else {
        return Ok(None);
    };
    match number.parse().map_err(|_| BadReply)? {
        allele @ VariantId::Ca(_) => Ok(Some(allele)),
        _ => Err(BadReply),
    }
}

/// The sequence, start, deleted bases and inserted bases of the canonical allele. ClinVar leaves
/// it empty for a change too large or uncertain to write out.
pub(super) fn spdi(text: &str) -> Option<[&str; 4]> {
    let mut parts = text.split(':');
    let allele = [parts.next()?, parts.next()?, parts.next()?, parts.next()?];
    parts.next().is_none().then_some(allele)
}

fn unchanged(member: &VariationMember) -> bool {
    member
        .canonical_spdi
        .as_deref()
        .and_then(spdi)
        .is_some_and(|[_, _, reference, alternate]| reference == alternate)
}
