use crate::mapped::push_problem;
use crate::mapped::record as record_text;
use biodata::{GeneStatus, HgncId, LocusGroup, LocusType, Mane, Text};

use biomcp_types::{Problem, Source};
use std::str::FromStr;

pub(super) struct Fields {
    pub id: Option<HgncId>,
    pub problems: Vec<Problem>,
}
impl Fields {
    pub(super) fn required<T>(&mut self, field: &str, value: Option<T>) -> Option<T> {
        if value.is_none() {
            push_problem(
                &mut self.problems,
                Source::Hgnc,
                self.id.and_then(record_text),
                field,
            );
        }
        value
    }
    pub(super) fn optional<T: FromStr>(&mut self, field: &str, value: &str) -> Option<T> {
        if value.is_empty() {
            return None;
        }
        self.required(field, value.parse().ok())
    }
    /// HGNC's record status: a listed one, or a status outside the list kept as HGNC spells it.
    /// An empty or unreadable status is a problem that refuses the record.
    pub(super) fn status(&mut self, value: &str) -> Option<(Option<GeneStatus>, Option<Text>)> {
        match value {
            "Approved" => Some((Some(GeneStatus::Approved), None)),
            "Entry Withdrawn" => Some((Some(GeneStatus::Withdrawn), None)),
            "" => self.required("status", None),
            other => self
                .optional("status", other)
                .map(|text| (None, Some(text))),
        }
    }
    /// A value on HGNC's published list is typed; any other value is kept as HGNC spells it.
    /// An empty cell is absent, and only text that is not valid text is a problem.
    pub(super) fn listed<T>(
        &mut self,
        field: &str,
        value: &str,
        known: fn(&str) -> Option<T>,
    ) -> (Option<T>, Option<Text>) {
        if value.is_empty() {
            return (None, None);
        }
        match known(value) {
            Some(listed) => (Some(listed), None),
            None => (None, self.optional(field, value)),
        }
    }
    pub(super) fn list<T: FromStr>(&mut self, field: &str, value: &str) -> Box<[T]> {
        super::raw::parts(value)
            .filter_map(|v| self.optional(field, v))
            .collect()
    }
}
pub(super) fn group(value: &str) -> Option<LocusGroup> {
    Some(match value {
        "protein-coding gene" => LocusGroup::ProteinCoding,
        "non-coding RNA" => LocusGroup::NonCodingRna,
        "pseudogene" => LocusGroup::Pseudogene,
        "phenotype" => LocusGroup::Phenotype,
        "other" => LocusGroup::Other,
        _ => return None,
    })
}
pub(super) fn locus(value: &str) -> Option<LocusType> {
    Some(match value {
        "gene with protein product" => LocusType::GeneWithProteinProduct,
        "RNA, cluster" => LocusType::RnaCluster,
        "RNA, long non-coding" => LocusType::LongNonCodingRna,
        "RNA, micro" => LocusType::MicroRna,
        "RNA, misc" => LocusType::MiscRna,
        "RNA, ribosomal" => LocusType::RibosomalRna,
        "RNA, small nuclear" => LocusType::SmallNuclearRna,
        "RNA, small nucleolar" => LocusType::SmallNucleolarRna,
        "RNA, transfer" => LocusType::TransferRna,
        "RNA, vault" => LocusType::VaultRna,
        "RNA, Y" => LocusType::YRna,
        "phenotype only" => LocusType::PhenotypeOnly,
        "pseudogene" => LocusType::Pseudogene,
        "complex locus constituent" => LocusType::ComplexLocusConstituent,
        "endogenous retrovirus" => LocusType::EndogenousRetrovirus,
        "fragile site" => LocusType::FragileSite,
        "immunoglobulin gene" => LocusType::ImmunoglobulinGene,
        "immunoglobulin pseudogene" => LocusType::ImmunoglobulinPseudogene,
        "readthrough" => LocusType::Readthrough,
        "region" => LocusType::Region,
        "T cell receptor gene" => LocusType::TCellReceptorGene,
        "T cell receptor pseudogene" => LocusType::TCellReceptorPseudogene,
        "transposable element" => LocusType::TransposableElement,
        "unknown" => LocusType::Unknown,
        "virus integration site" => LocusType::VirusIntegrationSite,
        _ => return None,
    })
}
pub(super) fn mane(value: &str) -> Option<Mane> {
    let (ensembl, refseq) = value.split_once('|')?;
    Mane::new(
        biodata::ManeStatus::Select,
        refseq.parse().ok()?,
        ensembl.parse().ok()?,
    )
    .ok()
}
