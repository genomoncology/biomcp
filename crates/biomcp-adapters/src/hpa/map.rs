use super::raw;
use crate::{Mapped, Refusal, mapped::Problems, raw::Field};
use biodata::{EnsemblGeneId, Text};
use biomcp_decode::BadReply;

use biomcp_types::{CancerPtpm, GeneExpression, RnaAbundance, Source, TissueNtpm};
use std::collections::BTreeMap;
pub(super) fn expression(raw: raw::Gene, id: &EnsemblGeneId) -> Mapped<GeneExpression> {
    let mut map = Mapper {
        problems: Problems {
            source: Source::Hpa,
            record: crate::mapped::record(id.base()),
            list: Vec::new(),
        },
        refusals: Refusal::None,
    };
    let value = {
        let mut converted = GeneExpression::default();
        converted.rna_tissue_specificity =
            map.code("rna_tissue_specificity", raw.tissue_specificity);
        converted.rna_tissue_distribution =
            map.code("rna_tissue_distribution", raw.tissue_distribution);
        converted.rna_tissue_ntpm = map
            .numbers(raw.ntpm, "rna_tissue_ntpm")
            .into_iter()
            .map(|(tissue, value)| {
                TissueNtpm::new(
                    tissue,
                    biodata::WithUnit {
                        value,
                        unit: Some(biomcp_types::RnaUnit::Ntpm),
                    },
                )
            })
            .collect();
        converted.rna_cancer_specificity =
            map.code("rna_cancer_specificity", raw.cancer_specificity);
        converted.rna_cancer_ptpm = map
            .numbers(raw.ptpm, "rna_cancer_ptpm")
            .into_iter()
            .map(|(tissue, value)| {
                CancerPtpm::new(
                    tissue,
                    biodata::WithUnit {
                        value,
                        unit: Some(biomcp_types::RnaUnit::Ptpm),
                    },
                )
            })
            .collect();
        converted.subcellular_main = map.list(raw.main, "subcellular_main");
        converted.subcellular_additional = map.list(raw.additional, "subcellular_additional");
        converted
    };
    Mapped {
        refusals: map.refusals,
        value,
        problems: map.problems.list,
    }
}
struct Mapper {
    problems: Problems,
    refusals: Refusal,
}
impl Mapper {
    fn code(&mut self, field: &str, raw: Option<Field<String>>) -> Option<Text> {
        let value = self.problems.field(field, raw)?;
        self.problems.checked_text(field, Some(&value))
    }

    /// A present container that cannot be read refuses every member it held.
    fn container<T>(&mut self, field: &str, raw: Option<Field<T>>) -> Option<T> {
        let raw = raw?.value().ok_or(BadReply);
        self.problems.member(field, raw, &mut self.refusals)
    }

    fn list(&mut self, raw: Option<Field<Vec<Field<String>>>>, field: &str) -> Box<[Text]> {
        let Some(values) = self.container(field, raw) else {
            return Box::default();
        };
        values
            .into_iter()
            .enumerate()
            .filter_map(|(index, value)| {
                let value = value
                    .value()
                    .ok_or(BadReply)
                    .and_then(|value| Text::new(&value).map_err(|_| BadReply));
                self.problems
                    .member(&format!("{field}.{index}"), value, &mut self.refusals)
            })
            .collect()
    }

    fn numbers(
        &mut self,
        raw: Option<Field<BTreeMap<String, Field<String>>>>,
        field: &str,
    ) -> Vec<(Text, RnaAbundance)> {
        let Some(values) = self.container(field, raw) else {
            return Vec::new();
        };
        values
            .into_iter()
            .filter_map(|(name, value)| {
                self.problems.member(
                    &format!("{field}.{name}"),
                    abundance(&name, value),
                    &mut self.refusals,
                )
            })
            .collect()
    }
}

fn abundance(name: &str, raw: Field<String>) -> Result<(Text, RnaAbundance), BadReply> {
    let tissue = crate::native_text::admit(name).map_err(|_| BadReply)?;
    let value = raw.value().ok_or(BadReply)?;
    let number = value.parse::<f64>().map_err(|_| BadReply)?;
    let ntpm = RnaAbundance::try_from(number).map_err(|_| BadReply)?;
    Ok((tissue, ntpm))
}
