//! Checked request identity survives malformed optional annotation content.
#[path = "variant_labels.rs"]
mod labels;
use super::{variant::Annotation, variant_groups as groups};
use crate::{Mapped, mapped::Problems};
use biodata::{CuratedVariant, Text, VariantRef};
use biomcp_types::{PageInfo, Source, VariantOncokb};

/// Map native values without attaching grouped implications to the queried allele.
pub(super) fn records(mut row: Annotation, tumor_type: Text) -> Mapped<VariantOncokb> {
    let mut cx = Problems {
        source: Source::Oncokb,
        record: Some(row.query.hgvs.clone()),
        list: Vec::new(),
    };
    let hugo_symbol = cx.field("query.hugoSymbol", row.query.hugo_symbol.take());
    let alteration = cx.field("query.alteration", row.query.alteration.take());
    let gene = hugo_symbol
        .clone()
        .and_then(|value| cx.optional("query.hugoSymbol", Some(value.try_into())));
    let subject = gene
        .zip(alteration.clone())
        .map(|(gene, alteration)| VariantRef::protein(gene, alteration));
    let release = crate::mapped::optional_text(row.data_version.take(), "dataVersion", &mut cx);
    let mut records = labels::records(
        row.oncogenic.take(),
        row.mutation_effect.take(),
        subject.as_ref(),
        release.as_ref(),
        &mut cx,
    );
    super::narrative::annotation(&mut row, &mut cx, &mut records);
    records.extend(groups::treatments(row.treatments.take(), &mut cx));
    records.extend(groups::implications(
        row.diagnostic_implications.take(),
        "diagnosticImplications",
        &mut cx,
    ));
    records.extend(groups::implications(
        row.prognostic_implications.take(),
        "prognosticImplications",
        &mut cx,
    ));
    let total = records.len() as u64;
    Mapped {
        refusals: crate::Refusal::None,
        value: VariantOncokb {
            hgvsg: row.query.hgvs,
            build: row.query.reference_genome,
            tumor_type,
            variant: {
                let mut record = CuratedVariant::default();
                record.hugo_symbol = hugo_symbol;
                record.alteration = alteration;
                record.data_version = release;
                record.last_update =
                    crate::mapped::optional_text(row.last_update, "lastUpdate", &mut cx);
                record.variant_exist = cx.field("variantExist", row.variant_exist);
                record.gene_exist = cx.field("geneExist", row.gene_exist);
                record.vus = cx.field("vus", row.vus);
                record.hotspot = cx.field("hotspot", row.hotspot);
                record.allele_exist = cx.field("alleleExist", row.allele_exist);
                record
            },
            total,
            records: records.into(),
            page: PageInfo {
                offset: 0,
                returned: total as u32,
                total,
                pool: None,
                truncated: None,
            },
            next: None,
        },
        problems: cx.list,
    }
}

/// Turn a saved OncoKB `annotate/mutations/byHGVSg` reply into the variant entry it states (the
/// resolved gene and alteration, the data release and the curation flags), with no network.
/// BioMCP's variant section builds the same entry from the same reply. A reply that reports
/// validation errors states no entry.
pub fn to_variant(reply: &[u8]) -> Result<CuratedVariant, crate::ConvertError> {
    let row: Annotation = crate::convert::json(reply)?;
    if row.errors.as_ref().is_some_and(|errors| !errors.is_empty()) {
        return Err(crate::ConvertError::Record);
    }
    let tumor_type =
        crate::mapped::text(&row.query.tumor_type).map_err(|_| crate::ConvertError::Record)?;
    Ok(records(row, tumor_type).value.variant)
}
