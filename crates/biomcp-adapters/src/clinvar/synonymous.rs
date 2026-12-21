//! Verify ESearch candidates against ClinVar's structured protein expressions.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/hgvs_types/>

use super::FETCH;
use crate::xml_element::Element;
use biodata::{ClinVarVariationId, GeneSymbol};
use biomcp_fetch::{Arg, BadReply, Input, Leg, Read, Reply, RequestError, xml::XmlReply};
use biomcp_types::{Problem, ProblemCode, Source, VariantSearch};
use std::collections::{BTreeMap, BTreeSet};

/// How each candidate's structured record answered a synonymous query.
#[derive(Default)]
pub(super) struct Matches {
    /// Candidates whose one named gene carries the asked synonymous change.
    pub(super) confirmed: BTreeSet<String>,
    /// Candidates without one simple allele in one named gene, so no change can be tied to the
    /// asked gene.
    pub(super) unsupported: BTreeSet<String>,
}

impl Matches {
    /// Whether to withhold a candidate; a record no gene check can read is named as a problem.
    pub(super) fn withheld(
        &self,
        id: &ClinVarVariationId,
        record: &biodata::Text,
        problems: &mut Vec<Problem>,
    ) -> bool {
        let key = id.get().to_string();
        if self.confirmed.contains(&key) {
            return false;
        }
        if self.unsupported.contains(&key) {
            problems.push(Problem {
                source: Source::ClinVar,
                record: Some(record.clone()),
                field: "GeneList".into(),
                code: ProblemCode::FilterUnsupported,
            });
        }
        true
    }
}

pub(super) fn matches(
    leg: &Leg<'_>,
    ids: &[Box<str>],
    query: &VariantSearch,
) -> Result<Matches, RequestError> {
    if ids.is_empty() {
        return Ok(Matches::default());
    }
    let reply = leg.call(
        &FETCH,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("id", Arg::Ids(ids)),
            ("rettype", Arg::Text("vcv")),
            ("is_variationid", Arg::Text("true")),
            ("retmode", Arg::Text("xml")),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Archives>::xml().check(&|archives| {
            if archives.0.len() != ids.len()
                || ids.iter().any(|id| !archives.0.contains_key(id.as_ref()))
            {
                return Err(BadReply);
            }
            Ok(())
        }),
    )?;
    let mut matches = Matches::default();
    for (id, allele) in reply.value.0 {
        match allele {
            None => {
                matches.unsupported.insert(id);
            }
            Some(allele)
                if allele
                    .changes
                    .iter()
                    .any(|change| query.matches_synonymous_protein(&allele.gene, change)) =>
            {
                matches.confirmed.insert(id);
            }
            Some(_) => {}
        }
    }
    Ok(matches)
}

#[derive(serde::Deserialize)]
struct Archives(BTreeMap<String, Option<Allele>>);

#[derive(serde::Deserialize)]
struct Allele {
    gene: GeneSymbol,
    changes: Vec<String>,
}

impl Reply for Archives {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

impl XmlReply for Archives {
    fn decode_xml(xml: &str) -> Result<Self, BadReply> {
        let root = Element::root(xml, "ClinVarResult-Set")?;
        if root.child("ERROR")?.is_some() {
            return Err(BadReply);
        }
        let mut records = BTreeMap::new();
        for archive in root.children("VariationArchive")? {
            let id = archive.attr("VariationID")?.ok_or(BadReply)?;
            let allele = archive
                .at(&["ClassifiedRecord", "SimpleAllele"])?
                .or(archive.at(&["IncludedRecord", "SimpleAllele"])?);
            let allele = allele.map(protein_expressions).transpose()?.flatten();
            if records.insert(id, allele).is_some() {
                return Err(BadReply);
            }
        }
        Ok(Self(records))
    }
}

fn protein_expressions(allele: Element<'_>) -> Result<Option<Allele>, BadReply> {
    let Some(genes) = allele.child("GeneList")? else {
        return Ok(None);
    };
    // The expressions are allele-scoped and do not identify a gene individually.
    let genes = genes.children("Gene")?;
    let [gene] = genes.as_slice() else {
        return Ok(None);
    };
    let Some(gene) = gene.attr("Symbol")? else {
        return Ok(None);
    };
    let gene = gene.parse().map_err(|_| BadReply)?;
    let mut changes = Vec::new();
    if let Some(list) = allele.child("HGVSlist")? {
        for hgvs in list.children("HGVS")? {
            if let Some(protein) = hgvs.child("ProteinExpression")?
                && let Some(change) = protein.attr("change")?
            {
                changes.push(change);
            }
        }
    }
    Ok(Some(Allele { gene, changes }))
}
